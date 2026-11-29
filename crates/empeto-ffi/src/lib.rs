//! Fachada UniFFI do núcleo EMPETO (docs/ANALISE_EVOLUCAO.md, seção 4.4).
//!
//! - Tipos planos (records/enums), ids `i64`, datas em milissegundos UTC.
//! - Erros tipados (`CoreError`) com a mensagem já traduzida no idioma escolhido em `set_language`.
//! - Banco atrás de `Mutex<Db>`: o Kotlin chama tudo em `Dispatchers.IO`; as chamadas são serializadas.
//! - Operações longas recebem `Progress`, que informa o andamento e permite cancelar antes da etapa sem volta.
//!
//! M0: abrir o banco, diagnóstico, backup/restauração e tema. M1 (`read.rs`): leitura de fichas, biblioteca,
//! histórico, detalhe da sessão, evolução, relatório mensal, diário e busca. Escrita (editar fichas, registrar
//! séries) entra na M3, sempre chamando os mesmos módulos do núcleo.

use empeto_core::domain::AppError;
use empeto_core::i18n::{self, tr, Lang};
use empeto_core::import_export::backup::{create_backup, validate_backup, BackupManifest};
use empeto_core::persistence::{schema_version, Db, DbCounts};
use empeto_core::application::prefs::Prefs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

uniffi::setup_scaffolding!();

mod appearance;
mod read;
pub use appearance::*;
pub use read::*;

/// Versão do núcleo (a mesma do workspace e do APK).
pub const CORE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// `flat_error`: no Kotlin cada variante vira `CoreException.<Variante>` com `message` = texto traduzido.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Error)]
#[uniffi(flat_error)]
pub enum CoreError {
    /// Dado inválido informado pelo usuário (mensagem pronta para exibir).
    Validation { message: String },
    /// Senha do backup ausente ou incorreta: a interface deve pedir (de novo).
    WrongPassword { message: String },
    NotFound { message: String },
    /// Conflito de estado (ex.: já existe uma sessão em andamento).
    Conflict { message: String },
    /// Banco, disco cheio, versão de schema mais nova.
    Storage { message: String },
    /// Arquivo ilegível ou que não é do EMPETO.
    File { message: String },
    /// A operação foi cancelada pelo usuário antes de alterar qualquer dado.
    Cancelled { message: String },
}

impl std::fmt::Display for CoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (CoreError::Validation { message }
        | CoreError::WrongPassword { message }
        | CoreError::NotFound { message }
        | CoreError::Conflict { message }
        | CoreError::Storage { message }
        | CoreError::File { message }
        | CoreError::Cancelled { message }) = self;
        f.write_str(message)
    }
}

impl std::error::Error for CoreError {}

impl From<AppError> for CoreError {
    fn from(e: AppError) -> Self {
        match e {
            AppError::Validation(message)
                if message == tr("Senha do backup incorreta.") || message == tr("Este backup é protegido por senha. Informe a senha.") =>
            {
                CoreError::WrongPassword { message }
            }
            AppError::Validation(message) => CoreError::Validation { message },
            AppError::NotFound(message) => CoreError::NotFound { message },
            AppError::Conflict(message) => CoreError::Conflict { message },
            AppError::Storage(message) => CoreError::Storage { message },
            AppError::File(message) => CoreError::File { message },
        }
    }
}

/// Andamento de operações longas. `cancelled()` é consultado entre as etapas.
#[uniffi::export(callback_interface)]
pub trait Progress: Send + Sync {
    fn on_progress(&self, done: u32, total: u32);
    fn cancelled(&self) -> bool;
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Counts {
    pub plans: i64,
    pub exercises: i64,
    pub sessions: i64,
    pub sets: i64,
}

impl From<DbCounts> for Counts {
    fn from(c: DbCounts) -> Self {
        Counts { plans: c.plans, exercises: c.exercises, sessions: c.sessions, sets: c.sets }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct CoreInfo {
    pub core_version: String,
    pub schema_version: i64,
    pub language: String,
    pub integrity_ok: bool,
    pub counts: Counts,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BackupInfo {
    pub app_version: String,
    pub schema_version: i64,
    pub created_at_ms: i64,
    pub encrypted: bool,
    pub counts: Counts,
}

impl From<BackupManifest> for BackupInfo {
    fn from(m: BackupManifest) -> Self {
        BackupInfo {
            app_version: m.app_version,
            schema_version: m.schema_version,
            created_at_ms: m.created_at,
            encrypted: m.encrypted,
            counts: m.counts.into(),
        }
    }
}

#[derive(uniffi::Object)]
pub struct EmpetoCore {
    db: Mutex<Db>,
    /// Pasta de trabalho para extrair/montar backups (o `cacheDir` do Android).
    work_dir: PathBuf,
    /// Idioma do aparelho ("pt-BR"…), usado quando a preferência é "seguir o sistema".
    system_locale: Mutex<String>,
}

fn cancelled() -> CoreError {
    CoreError::Cancelled { message: tr("Operação cancelada. Nenhum dado foi alterado.").to_string() }
}

#[uniffi::export]
impl EmpetoCore {
    /// Abre (ou cria) `data_dir/workout.db` — o mesmo banco da versão Slint — aplicando as migrações pendentes
    /// (com cópia de segurança antes). `lang` é um código do sistema ("pt-BR", "en", "es-AR"…).
    #[uniffi::constructor]
    pub fn open(data_dir: String, work_dir: String, lang: String) -> Result<std::sync::Arc<Self>, CoreError> {
        i18n::set_lang(Lang::from_system(&lang));
        let db = Db::open(&Path::new(&data_dir).join("workout.db"))?;
        let core = EmpetoCore { db: Mutex::new(db), work_dir: PathBuf::from(work_dir), system_locale: Mutex::new(lang) };
        core.apply_language();
        Ok(std::sync::Arc::new(core))
    }

    /// O idioma do aparelho mudou. Vale para as mensagens do núcleo quando a preferência é "seguir o sistema".
    pub fn set_language(&self, lang: String) {
        *self.system_locale.lock().unwrap_or_else(|p| p.into_inner()) = lang;
        self.apply_language();
    }

    pub fn info(&self) -> Result<CoreInfo, CoreError> {
        let db = self.lock();
        Ok(CoreInfo {
            core_version: CORE_VERSION.to_string(),
            schema_version: schema_version(&db.conn)?,
            language: i18n::lang().code().to_string(),
            integrity_ok: db.integrity_ok()?,
            counts: db.counts()?.into(),
        })
    }

    /// Lê e valida um backup sem alterar nada (para mostrar a prévia antes de restaurar).
    pub fn inspect_backup(&self, path: String, password: Option<String>) -> Result<BackupInfo, CoreError> {
        let v = validate_backup(Path::new(&path), &self.work_dir, password.as_deref())?;
        let _ = std::fs::remove_file(&v.db_path);
        Ok(v.manifest.into())
    }

    /// Restaura um backup (da versão Slint ou da Kotlin). Etapas: validar (1/2) e substituir o banco (2/2).
    /// O cancelamento só vale antes da etapa 2; o banco atual é guardado em `workout.pre-restore.db`.
    pub fn restore_backup(&self, path: String, password: Option<String>, progress: Box<dyn Progress>) -> Result<BackupInfo, CoreError> {
        progress.on_progress(0, 2);
        let v = validate_backup(Path::new(&path), &self.work_dir, password.as_deref())?;
        progress.on_progress(1, 2);
        if progress.cancelled() {
            let _ = std::fs::remove_file(&v.db_path);
            return Err(cancelled());
        }
        let info: BackupInfo = v.manifest.clone().into();
        self.lock().restore_from(v)?;
        progress.on_progress(2, 2);
        Ok(info)
    }

    /// Cria um backup completo em `dest_path` (senha opcional, AES-256). Mesmo formato da versão Slint.
    pub fn create_backup(&self, dest_path: String, password: Option<String>, progress: Box<dyn Progress>) -> Result<BackupInfo, CoreError> {
        progress.on_progress(0, 1);
        if progress.cancelled() {
            return Err(cancelled());
        }
        let m = create_backup(&self.lock(), Path::new(&dest_path), &self.work_dir, CORE_VERSION, password.as_deref())?;
        progress.on_progress(1, 1);
        Ok(m.into())
    }
}

impl EmpetoCore {
    /// Idioma efetivo: a preferência `ui.language` ou, com "system", o idioma do aparelho.
    pub(crate) fn apply_language(&self) {
        let pref = Prefs::load(&self.lock()).map(|p| p.language).unwrap_or_default();
        let lang = match pref.as_str() {
            "pt-BR" => Lang::Pt,
            "en" => Lang::En,
            "es" => Lang::Es,
            _ => Lang::from_system(&self.system_locale.lock().unwrap_or_else(|p| p.into_inner())),
        };
        i18n::set_lang(lang);
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, Db> {
        // Um pânico com a trava tomada não corrompe o SQLite (transações); seguimos com o mesmo banco.
        self.db.lock().unwrap_or_else(|p| p.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Arc;

    struct P {
        last: Arc<AtomicU32>,
        cancel: bool,
    }
    impl Progress for P {
        fn on_progress(&self, done: u32, _total: u32) {
            self.last.store(done, Ordering::SeqCst);
        }
        fn cancelled(&self) -> bool {
            self.cancel
        }
    }
    fn progress(cancel: bool) -> (Box<dyn Progress>, Arc<AtomicU32>) {
        let last = Arc::new(AtomicU32::new(99));
        (Box::new(P { last: last.clone(), cancel }), last)
    }

    /// O idioma do núcleo é global: testes que dependem dele não podem rodar ao mesmo tempo.
    static LANG: Mutex<()> = Mutex::new(());

    fn open(dir: &Path) -> Arc<EmpetoCore> {
        let s = |p: &Path| p.to_string_lossy().to_string();
        EmpetoCore::open(s(&dir.join("files")), s(&dir.join("cache")), "pt-BR".into()).unwrap()
    }

    #[test]
    fn opens_the_same_database_as_the_slint_app() {
        let dir = tempfile::tempdir().unwrap();
        let core = open(dir.path());
        let info = core.info().unwrap();
        assert_eq!(info.schema_version, empeto_core::persistence::SCHEMA_VERSION);
        assert!(info.integrity_ok);
        assert_eq!(info.counts.exercises, 56, "biblioteca inicial");
        assert!(dir.path().join("files/workout.db").exists());
    }

    #[test]
    fn backup_round_trip_with_password_progress_and_cancel() {
        let _lang = LANG.lock().unwrap_or_else(|p| p.into_inner());
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("cache")).unwrap();
        let core = open(dir.path());
        let zip = dir.path().join("b.zip").to_string_lossy().to_string();
        let (p, last) = progress(false);
        let made = core.create_backup(zip.clone(), Some("segredo".into()), p).unwrap();
        assert!(made.encrypted);
        assert_eq!(last.load(Ordering::SeqCst), 1);

        assert!(matches!(core.inspect_backup(zip.clone(), Some("errada".into())), Err(CoreError::WrongPassword { .. })));
        assert!(matches!(core.inspect_backup(zip.clone(), None), Err(CoreError::WrongPassword { .. })), "sem senha também pede a senha");
        assert_eq!(core.inspect_backup(zip.clone(), Some("segredo".into())).unwrap().counts, made.counts);

        let (p, _) = progress(true);
        assert!(matches!(core.restore_backup(zip.clone(), Some("segredo".into()), p), Err(CoreError::Cancelled { .. })));
        let (p, last) = progress(false);
        let restored = core.restore_backup(zip, Some("segredo".into()), p).unwrap();
        assert_eq!(restored.counts, made.counts);
        assert_eq!(last.load(Ordering::SeqCst), 2);
        assert!(core.info().unwrap().integrity_ok);
    }

    #[test]
    fn errors_follow_the_chosen_language() {
        let _lang = LANG.lock().unwrap_or_else(|p| p.into_inner());
        let dir = tempfile::tempdir().unwrap();
        let core = open(dir.path());
        core.set_language("en-US".into());
        let err = core.inspect_backup(dir.path().join("nada.zip").to_string_lossy().to_string(), None).unwrap_err();
        assert!(matches!(err, CoreError::File { .. }));
        assert!(err.to_string().is_ascii(), "mensagem em inglês: {err}");
        core.set_language("pt-BR".into());
    }

    #[test]
    fn theme_and_ui_prefs_round_trip_through_the_core() {
        let _lang = LANG.lock().unwrap_or_else(|p| p.into_inner());
        let dir = tempfile::tempdir().unwrap();
        let core = open(dir.path());
        let mut t = core.theme().unwrap();
        assert_eq!((t.base, t.accent_source, t.accent_light.as_str()), (ThemeBase::System, AccentKind::Mono, "#000000"));
        t.base = ThemeBase::Light;
        t.accent_source = AccentKind::Custom;
        t.accent_seed = Some("#ffe066".into());
        t.corner_dp = 99;
        let applied = core.set_theme(t).unwrap();
        assert_eq!(applied.accent_seed.as_deref(), Some("#FFE066"));
        assert_ne!(applied.accent_light, "#FFE066", "amarelo claro é escurecido para ficar legível no fundo branco");
        assert_eq!(applied.corner_dp, 28);
        assert_eq!(core.theme().unwrap(), applied);
        let file = core.export_theme_file().unwrap();
        assert_eq!(core.import_theme_file(file).unwrap(), applied);
        assert_eq!(core.reset_theme().unwrap().accent_source, AccentKind::Mono);
        assert_eq!(core.palettes().len(), 8);

        let mut p = core.ui_prefs().unwrap();
        assert_eq!((p.language.as_str(), p.text_size), ("system", 1));
        p.language = "en".into();
        p.text_size = 3;
        let p = core.set_ui_prefs(p).unwrap();
        assert!((p.text_multiplier - 1.4).abs() < 1e-6);
        assert_eq!(core.palettes()[0].name, "Blue", "nomes seguem o idioma escolhido");
        let mut bad = p.clone();
        bad.language = "fr".into();
        assert!(matches!(core.set_ui_prefs(bad), Err(CoreError::Validation { .. })));
        let mut back = core.ui_prefs().unwrap();
        back.language = "system".into();
        core.set_ui_prefs(back).unwrap();
        assert_eq!(core.palettes()[0].name, "Azul");
    }
}

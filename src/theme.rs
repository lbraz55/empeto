//! Tema do usuário ("o app com a sua cara", docs/ANALISE_EVOLUCAO.md seção 3).
//!
//! Um tema é um documento JSON versionado (`ThemeSpec`). A regra fica aqui, no núcleo: a interface só aplica o
//! que já foi validado. O tema ativo é a preferência `theme.current`; os temas salvos ficam na tabela
//! `user_theme` (migração 0008). Os dois entram no backup porque estão no banco.

use crate::domain::{now_ms, AppError, AppResult};
use crate::i18n::tr;
use crate::persistence::Db;
use rusqlite::params;
use serde::{Deserialize, Serialize};

pub const FORMAT: &str = "empeto-theme";
pub const VERSION: u32 = 1;
pub const PREF_CURRENT: &str = "theme.current";
/// Limite de um arquivo `.empetotheme` (o mesmo da coluna `user_theme.json`).
pub const MAX_JSON_BYTES: usize = 65_536;
pub const MAX_NAME_CHARS: usize = 60;
pub const CORNER_MAX_DP: u32 = 28;
/// Contraste mínimo (WCAG 2.x) da cor de destaque usada como texto sobre o fundo.
pub const MIN_TEXT_CONTRAST: f64 = 4.5;
/// Contraste mínimo no modo "contraste alto" (WCAG AAA).
pub const HIGH_TEXT_CONTRAST: f64 = 7.0;
/// Preferência antiga da versão Slint (claro/escuro/sistema), mantida em sincronia com `base`.
pub const PREF_LEGACY_THEME: &str = "ui.theme";

/// Paletas prontas: (id, nome exibido com `tr()`, cor-semente). A cor exibida é ajustada por `accent_on`.
pub const PALETTES: [(&str, &str, &str); 8] = [
    ("blue", "Azul", "#2563EB"),
    ("green", "Verde", "#16A34A"),
    ("red", "Vermelho", "#DC2626"),
    ("purple", "Roxo", "#7C3AED"),
    ("orange", "Laranja", "#EA580C"),
    ("pink", "Rosa", "#DB2777"),
    ("cyan", "Ciano", "#0891B2"),
    ("amber", "Âmbar", "#D97706"),
];

/// Fundos de referência de cada base, usados para conferir o contraste do destaque.
pub const BG_LIGHT: Rgb = Rgb(0xFF, 0xFF, 0xFF);
pub const BG_DARK: Rgb = Rgb(0x12, 0x12, 0x12);
pub const BG_AMOLED: Rgb = Rgb(0x00, 0x00, 0x00);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Base {
    #[default]
    System,
    Light,
    Dark,
    Amoled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AccentSource {
    /// Identidade monocromática EMPETO (padrão).
    #[default]
    Mono,
    Palette,
    Custom,
    /// Cores do papel de parede (Material You, Android 12+); `color` é a alternativa em versões antigas.
    Wallpaper,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Accent {
    pub source: AccentSource,
    /// `#RRGGBB`; obrigatório para `palette` e `custom`.
    pub color: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Contrast {
    #[default]
    Normal,
    High,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Font {
    #[default]
    System,
    Atkinson,
    Inter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Card {
    #[default]
    Filled,
    Outlined,
    Elevated,
    /// Desfoca só o fundo do próprio app (Android 12+); abaixo disso, cartão translúcido.
    Glass,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum BackgroundKind {
    #[default]
    Plain,
    Gradient,
    /// Foto escolhida pelo usuário, copiada para `files/theme/`; nunca vai no arquivo exportado.
    Photo,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Background {
    pub kind: BackgroundKind,
    pub colors: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum TimerStyle {
    #[default]
    Ring,
    Number,
    Bar,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct HomeLayout {
    pub order: Vec<String>,
    pub hidden: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Icon {
    #[default]
    Default,
    Light,
    Dark,
}

/// Documento de tema. Campos ausentes assumem o padrão EMPETO; campos desconhecidos são ignorados.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeSpec {
    pub format: String,
    pub version: u32,
    pub name: String,
    pub base: Base,
    pub accent: Accent,
    pub contrast: Contrast,
    pub corner_dp: u32,
    pub font: Font,
    pub card: Card,
    pub background: Background,
    pub timer: TimerStyle,
    pub home: HomeLayout,
    pub icon: Icon,
}

impl Default for ThemeSpec {
    fn default() -> Self {
        ThemeSpec {
            format: FORMAT.into(),
            version: VERSION,
            name: "EMPETO".into(),
            base: Base::System,
            accent: Accent::default(),
            contrast: Contrast::Normal,
            corner_dp: 12,
            font: Font::System,
            card: Card::Filled,
            background: Background::default(),
            timer: TimerStyle::Ring,
            home: HomeLayout::default(),
            icon: Icon::Default,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

/// `#RRGGBB` → cor. Outros formatos são recusados.
pub fn parse_hex(s: &str) -> Option<Rgb> {
    let h = s.strip_prefix('#')?;
    if h.len() != 6 || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let v = u32::from_str_radix(h, 16).ok()?;
    Some(Rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

/// Luminância relativa (WCAG 2.x).
fn luminance(c: Rgb) -> f64 {
    let ch = |v: u8| {
        let s = v as f64 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * ch(c.0) + 0.7152 * ch(c.1) + 0.0722 * ch(c.2)
}

/// Razão de contraste WCAG entre duas cores (1.0 a 21.0).
pub fn contrast_ratio(a: Rgb, b: Rgb) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let m = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * t).round() as u8;
    Rgb(m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

/// Ajusta `seed` em direção ao preto (fundo claro) ou ao branco (fundo escuro), em passos de 5%, até ter o
/// contraste mínimo com `bg`. O matiz fica perceptível; uma cor já legível não muda.
pub fn readable_on(seed: Rgb, bg: Rgb, min: f64) -> Rgb {
    let target = if luminance(bg) > 0.5 { Rgb(0, 0, 0) } else { Rgb(255, 255, 255) };
    (0..=20).map(|i| mix(seed, target, i as f64 / 20.0)).find(|c| contrast_ratio(*c, bg) >= min).unwrap_or(target)
}

pub fn to_hex(c: Rgb) -> String {
    format!("#{:02X}{:02X}{:02X}", c.0, c.1, c.2)
}

/// Fundo de referência da base no modo claro (`dark = false`) ou escuro.
pub fn background_of(base: Base, dark: bool) -> Rgb {
    match (base, dark) {
        (Base::Amoled, _) => BG_AMOLED,
        (Base::Light, _) => BG_LIGHT,
        (Base::Dark, _) => BG_DARK,
        (Base::System, d) => if d { BG_DARK } else { BG_LIGHT },
    }
}

/// Cor de destaque que a interface deve usar no modo claro ou escuro: legível sobre o fundo da base
/// (4,5:1, ou 7:1 com contraste alto). Monocromático = preto no claro e branco no escuro.
/// Com `wallpaper`, é a alternativa para Android < 12 (no 12+ a interface usa as cores do sistema).
pub fn accent_on(t: &ThemeSpec, dark: bool) -> Rgb {
    let bg = background_of(t.base, dark);
    let min = if t.contrast == Contrast::High { HIGH_TEXT_CONTRAST } else { MIN_TEXT_CONTRAST };
    match t.accent.color.as_deref().and_then(parse_hex) {
        Some(seed) if t.accent.source != AccentSource::Mono => readable_on(seed, bg, min),
        _ => if luminance(bg) > 0.5 { Rgb(0, 0, 0) } else { Rgb(255, 255, 255) },
    }
}

fn invalid(msg: &str) -> AppError {
    AppError::Validation(msg.to_string())
}

/// Confere e normaliza um tema: formato e versão, nome, cores e limites. O contraste do destaque não
/// recusa a cor: `accent_on` ajusta a cor exibida (com "seguir sistema" nenhuma cor serve ao claro e ao escuro).
/// Erros explicáveis ao usuário viram `AppError::Validation` (traduzida); excessos simples são ajustados
/// (cantos acima do máximo, listas longas, espaços no nome).
pub fn validate(mut t: ThemeSpec) -> AppResult<ThemeSpec> {
    if t.format != FORMAT {
        return Err(invalid(tr("Este arquivo não é um tema do EMPETO.")));
    }
    if t.version == 0 || t.version > VERSION {
        return Err(invalid(tr("Este tema foi criado por uma versão mais nova do EMPETO. Atualize o aplicativo.")));
    }
    t.version = VERSION;
    t.name = t.name.trim().chars().take(MAX_NAME_CHARS).collect();
    if t.name.is_empty() {
        return Err(invalid(tr("Dê um nome ao tema.")));
    }
    t.corner_dp = t.corner_dp.min(CORNER_MAX_DP);
    match t.accent.source {
        AccentSource::Mono => t.accent.color = None,
        AccentSource::Palette | AccentSource::Custom | AccentSource::Wallpaper => {
            let needs = t.accent.source != AccentSource::Wallpaper;
            match t.accent.color.as_deref().map(parse_hex) {
                // A semente é aceita como está; a cor exibida sai de `accent_on`, sempre legível.
                Some(Some(_)) => t.accent.color = Some(t.accent.color.unwrap().to_ascii_uppercase()),
                Some(None) => return Err(invalid(tr("Cor inválida: use o formato #RRGGBB."))),
                None if needs => return Err(invalid(tr("Escolha uma cor de destaque."))),
                None => {}
            }
        }
    }
    t.background.colors.truncate(4);
    for c in t.background.colors.iter_mut() {
        if parse_hex(c).is_none() {
            return Err(invalid(tr("Cor inválida: use o formato #RRGGBB.")));
        }
        *c = c.to_ascii_uppercase();
    }
    if t.background.kind == BackgroundKind::Gradient && t.background.colors.len() < 2 {
        return Err(invalid(tr("O fundo em gradiente precisa de pelo menos duas cores.")));
    }
    for list in [&mut t.home.order, &mut t.home.hidden] {
        list.truncate(32);
        list.retain(|id| !id.is_empty() && id.len() <= 32 && id.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'));
        let mut seen = Vec::new();
        list.retain(|id| if seen.contains(id) { false } else { seen.push(id.clone()); true });
    }
    Ok(t)
}

/// Lê e valida um `.empetotheme` (JSON). Uma foto de fundo não viaja no arquivo: o tema importado volta ao
/// fundo liso até o usuário escolher outra foto.
pub fn import_json(json: &str) -> AppResult<ThemeSpec> {
    let mut t = parse_json(json)?;
    if t.background.kind == BackgroundKind::Photo {
        t.background.kind = BackgroundKind::Plain;
    }
    Ok(t)
}

/// Lê e valida um tema vindo da própria interface (mantém a foto de fundo, que já está em `files/theme/`).
pub fn parse_json(json: &str) -> AppResult<ThemeSpec> {
    if json.len() > MAX_JSON_BYTES {
        return Err(invalid(tr("Arquivo de tema grande demais.")));
    }
    let t: ThemeSpec = serde_json::from_str(json).map_err(|_| invalid(tr("Este arquivo não é um tema do EMPETO.")))?;
    validate(t)
}

/// Gera o `.empetotheme` de um tema já validado.
pub fn export_json(t: &ThemeSpec) -> String {
    serde_json::to_string_pretty(t).unwrap_or_default()
}

/// Tema ativo. Sem tema salvo (ou com valor inválido), parte do padrão EMPETO com a base escolhida na versão
/// Slint (`ui.theme`), para ninguém perder a escolha de claro/escuro ao trocar de interface.
pub fn current(db: &Db) -> AppResult<ThemeSpec> {
    if let Some(t) = db.get_pref(PREF_CURRENT)?.and_then(|j| serde_json::from_str(&j).ok()).and_then(|t| validate(t).ok()) {
        return Ok(t);
    }
    let base = match db.get_pref(PREF_LEGACY_THEME)?.as_deref() {
        Some("light") => Base::Light,
        Some("dark") => Base::Dark,
        _ => Base::System,
    };
    Ok(ThemeSpec { base, ..Default::default() })
}

/// Valida e grava o tema ativo; devolve a versão normalizada que deve ser aplicada. Também atualiza
/// `ui.theme` (AMOLED vira "escuro" na versão Slint).
pub fn set_current(db: &Db, t: ThemeSpec) -> AppResult<ThemeSpec> {
    let t = validate(t)?;
    let legacy = match t.base {
        Base::System => "system",
        Base::Light => "light",
        Base::Dark | Base::Amoled => "dark",
    };
    let tx = db.conn.unchecked_transaction()?;
    db.set_pref(PREF_CURRENT, &serde_json::to_string(&t)?)?;
    db.set_pref(PREF_LEGACY_THEME, legacy)?;
    tx.commit()?;
    Ok(t)
}

/// "Restaurar padrão" geral.
pub fn reset_current(db: &Db) -> AppResult<ThemeSpec> {
    set_current(db, ThemeSpec::default())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedTheme {
    pub id: i64,
    pub name: String,
    pub spec: ThemeSpec,
    pub updated_at: i64,
}

pub fn save(db: &Db, t: ThemeSpec) -> AppResult<i64> {
    let t = validate(t)?;
    let now = now_ms();
    db.conn.execute(
        "INSERT INTO user_theme(name, json, created_at, updated_at) VALUES (?1, ?2, ?3, ?3)",
        params![t.name, serde_json::to_string(&t)?, now],
    )?;
    Ok(db.conn.last_insert_rowid())
}

/// Temas salvos, do mais recente ao mais antigo. Linhas que não validam mais são ignoradas.
pub fn list(db: &Db) -> AppResult<Vec<SavedTheme>> {
    let mut st = db.conn.prepare("SELECT id, json, updated_at FROM user_theme ORDER BY updated_at DESC, id DESC")?;
    let rows = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?)))?;
    let mut out = Vec::new();
    for row in rows {
        let (id, json, updated_at) = row?;
        if let Some(spec) = serde_json::from_str(&json).ok().and_then(|t| validate(t).ok()) {
            out.push(SavedTheme { id, name: spec.name.clone(), spec, updated_at });
        }
    }
    Ok(out)
}

pub fn delete(db: &Db, id: i64) -> AppResult<()> {
    if db.conn.execute("DELETE FROM user_theme WHERE id = ?1", params![id])? == 0 {
        return Err(AppError::NotFound(tr("Tema não encontrado.").to_string()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn custom(base: Base, color: &str) -> ThemeSpec {
        ThemeSpec { base, accent: Accent { source: AccentSource::Custom, color: Some(color.into()) }, ..Default::default() }
    }

    #[test]
    fn contrast_matches_wcag_reference_values() {
        assert!((contrast_ratio(Rgb(0, 0, 0), Rgb(255, 255, 255)) - 21.0).abs() < 0.01);
        assert!((contrast_ratio(Rgb(0x77, 0x77, 0x77), BG_LIGHT) - 4.48).abs() < 0.01);
        assert_eq!(parse_hex("#1a2B3c"), Some(Rgb(0x1A, 0x2B, 0x3C)));
        for bad in ["1A2B3C", "#1A2B3", "#GGGGGG", "#1A2B3C4D"] {
            assert_eq!(parse_hex(bad), None, "{bad}");
        }
    }

    #[test]
    fn default_theme_is_valid_and_monochrome() {
        let t = validate(ThemeSpec::default()).unwrap();
        assert_eq!(t.accent.source, AccentSource::Mono);
        assert_eq!(t, ThemeSpec::default());
    }

    #[test]
    fn displayed_accent_is_always_readable_and_keeps_good_colors() {
        // Azul escuro já é legível no claro: não muda.
        let t = validate(custom(Base::Light, "#1E5AA8")).unwrap();
        assert_eq!(to_hex(accent_on(&t, false)), "#1E5AA8");
        // Amarelo claro no fundo branco é escurecido até 4,5:1; no escuro continua amarelo.
        let t = validate(custom(Base::System, "#FFE066")).unwrap();
        let light = accent_on(&t, false);
        assert!(contrast_ratio(light, BG_LIGHT) >= MIN_TEXT_CONTRAST);
        assert!(light.0 > light.2, "continua puxando para o amarelo: {}", to_hex(light));
        assert_eq!(to_hex(accent_on(&t, true)), "#FFE066");
        // Contraste alto exige 7:1; AMOLED usa o preto como fundo nos dois modos.
        let mut hc = custom(Base::Amoled, "#4D4D4D");
        hc.contrast = Contrast::High;
        assert!(contrast_ratio(accent_on(&validate(hc).unwrap(), false), BG_AMOLED) >= HIGH_TEXT_CONTRAST);
        // Monocromático: preto no claro, branco no escuro.
        assert_eq!(to_hex(accent_on(&ThemeSpec::default(), false)), "#000000");
        assert_eq!(to_hex(accent_on(&ThemeSpec::default(), true)), "#FFFFFF");
        // Todas as paletas prontas ficam legíveis nos três fundos.
        for (_, _, hex) in PALETTES {
            for bg in [BG_LIGHT, BG_DARK, BG_AMOLED] {
                assert!(contrast_ratio(readable_on(parse_hex(hex).unwrap(), bg, MIN_TEXT_CONTRAST), bg) >= MIN_TEXT_CONTRAST);
            }
        }
    }

    #[test]
    fn theme_inherits_and_updates_the_slint_light_dark_choice() {
        let db = Db::open_in_memory().unwrap();
        db.set_pref(PREF_LEGACY_THEME, "dark").unwrap();
        assert_eq!(current(&db).unwrap().base, Base::Dark, "quem escolheu escuro na 0.9.x continua no escuro");
        set_current(&db, ThemeSpec { base: Base::Amoled, ..Default::default() }).unwrap();
        assert_eq!(db.get_pref(PREF_LEGACY_THEME).unwrap().as_deref(), Some("dark"));
        set_current(&db, ThemeSpec { base: Base::Light, ..Default::default() }).unwrap();
        assert_eq!(db.get_pref(PREF_LEGACY_THEME).unwrap().as_deref(), Some("light"));
    }

    #[test]
    fn validation_normalizes_and_rejects() {
        let mut t = custom(Base::Dark, "#ffe066");
        t.name = "  Meu tema  ".into();
        t.corner_dp = 99;
        t.home.order = vec!["today".into(), "today".into(), "Bad Id".into(), "records".into()];
        let t = validate(t).unwrap();
        assert_eq!((t.name.as_str(), t.corner_dp), ("Meu tema", CORNER_MAX_DP));
        assert_eq!(t.accent.color.as_deref(), Some("#FFE066"));
        assert_eq!(t.home.order, vec!["today", "records"]);

        let mut no_name = ThemeSpec::default();
        no_name.name = "   ".into();
        assert!(validate(no_name).is_err());
        let mut newer = ThemeSpec::default();
        newer.version = VERSION + 1;
        assert!(validate(newer).is_err());
        let mut grad = ThemeSpec::default();
        grad.background = Background { kind: BackgroundKind::Gradient, colors: vec!["#000000".into()] };
        assert!(validate(grad).is_err());
        assert!(validate(ThemeSpec { accent: Accent { source: AccentSource::Custom, color: None }, ..Default::default() }).is_err());
    }

    #[test]
    fn export_import_round_trip_drops_photo_and_ignores_unknown_fields() {
        let mut t = custom(Base::Amoled, "#7FD1AE");
        t.card = Card::Glass;
        t.background.kind = BackgroundKind::Photo;
        let t = validate(t).unwrap();
        let mut json: serde_json::Value = serde_json::from_str(&export_json(&t)).unwrap();
        json["campo_futuro"] = serde_json::json!(true);
        let back = import_json(&json.to_string()).unwrap();
        assert_eq!(back.background.kind, BackgroundKind::Plain);
        assert_eq!(ThemeSpec { background: t.background.clone(), ..back.clone() }, t);
        assert!(import_json("{\"format\":\"outro\"}").is_err());
        assert!(import_json("não é json").is_err());
        assert!(import_json(&" ".repeat(MAX_JSON_BYTES + 1)).is_err());
        // Campos ausentes assumem o padrão.
        assert_eq!(import_json("{\"format\":\"empeto-theme\",\"version\":1,\"name\":\"X\"}").unwrap().corner_dp, 12);
    }

    #[test]
    fn current_and_saved_themes_persist_in_the_database() {
        let db = Db::open_in_memory().unwrap();
        assert_eq!(current(&db).unwrap(), ThemeSpec::default());
        let t = set_current(&db, custom(Base::Dark, "#FFE066")).unwrap();
        assert_eq!(current(&db).unwrap(), t);
        assert_eq!(reset_current(&db).unwrap(), ThemeSpec::default());
        // Valor corrompido na preferência volta ao padrão em vez de quebrar a abertura.
        db.set_pref(PREF_CURRENT, "{lixo").unwrap();
        assert_eq!(current(&db).unwrap(), ThemeSpec::default());

        let a = save(&db, ThemeSpec { name: "Claro".into(), ..Default::default() }).unwrap();
        let b = save(&db, t.clone()).unwrap();
        let names: Vec<String> = list(&db).unwrap().into_iter().map(|s| s.name).collect();
        assert_eq!(names.len(), 2);
        assert!(names.contains(&"Claro".to_string()));
        delete(&db, a).unwrap();
        assert_eq!(list(&db).unwrap()[0].id, b);
        assert!(matches!(delete(&db, a), Err(AppError::NotFound(_))));
    }
}

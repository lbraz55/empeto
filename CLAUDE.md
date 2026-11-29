# EMPETO — contexto para o Claude Code

Organizador pessoal de treinos para Android, **offline-first**, código aberto. Slogan: "TREINE. EVOLUA. REPITA."
Versão atual: **0.9.2** publicada (schema 7); **0.9.3** em desenvolvimento (schema 8, etapa M0). Estado e roadmap: **docs/RELATORIO_ESTADO_0.9.1.md** e, mais recente,
**docs/ANALISE_EVOLUCAO.md** (diagnóstico, plano de migração refinado, personalização, licenças, backlog). Leia antes de planejar.

## Stack atual
- Rust (núcleo + controlador) · Slint 1.19 (interface) · SQLite (`rusqlite`, bundled) · Java/JNI (ponte Android em `android/java`).
- APK montado **sem Gradle** por `scripts/build-apk.sh` (cargo-ndk → aapt2 → javac → d8 → zipalign → apksigner).
- **NDK r30 é obrigatório** (o Skia pré-compilado do Slint exige; NDK 29 gera APK que fecha ao abrir).
- CI: `.github/workflows/android.yml` (testes, APK arm64-v8a + x86_64, Release **só em tag** `v<versão do Cargo.toml>` com
  `empeto-update.json`; falha sem a chave fixa). Assinatura pelos Secrets (cadastrados desde a 0.9.2) `KEYSTORE_BASE64`, `KEYSTORE_PASSWORD`, `KEY_ALIAS`, `KEY_PASSWORD`.

## Comandos
```bash
cargo test --workspace                                      # todos os testes (+1 benchmark ignorado); só o núcleo: -p empeto-core -p empeto-ffi
./android-app/gradlew -p android-app testDebugUnitTest assembleDebug   # beta Kotlin (APK com núcleo: -Pempeto.rust=true)
python3 scripts/i18n.py check                               # falha se alguma frase estiver sem tradução
WORKOUT_LANG=pt_BR cargo run --bin workout-desktop          # versão desktop (dados em ./workout-data ou WORKOUT_DATA_DIR)
cargo run --example seed_demo -- workout-data/workout.db    # dados de exemplo
ANDROID_HOME=$HOME/Android/Sdk ./scripts/build-apk.sh       # APK em dist/
cargo test --release --test bench -- --ignored --nocapture  # benchmark 100/1.000/10.000 sessões
```

## Organização (workspace Cargo desde a 0.9.3)
- Raiz = **`empeto-core`** (sem interface): `src/domain` · `src/persistence` + `migrations/` · `src/training` ·
  `src/history` · `src/calendar` · `src/import_export` · `src/application` · `src/exercise_media` · `src/updater` ·
  `src/i18n` · `src/format.rs` · `src/theme.rs` · `tests/`.
- **`crates/empeto-ffi`**: fachada UniFFI para Kotlin. **`crates/empeto-slint`** (pacote `workout`): `ui/` (Slint),
  `src/app` (controlador), `src/platform` (JNI/desktop). **`android-app/`**: Gradle, beta Kotlin + Compose.
- `android/` (manifesto/Java da versão Slint) · `resources/i18n` (en, es) · `assets/` · `docs/`.

## Regras do projeto
- **Dados**: nunca alterar o schema sem nova migração em `migrations/` (não editar as antigas) + teste.
  `tests/fixtures/0.9.1` são dados reais da 0.9.1: nunca editar; textos de tela ficam em `empeto_core::format`.
  Histórico de sessões concluídas é **imutável** (gatilhos SQLite). Nada de apagar/recriar banco para contornar erro.
- **Compatibilidade**: manter `applicationId com.academialuis.workout`, o banco `files/workout.db`, o formato de
  backup e a chave de assinatura — atualizações precisam instalar por cima sem perder dados.
- **Textos**: toda frase visível passa por `@tr("…")` (Slint) ou `tr("…")`/`trf!("…", …)` (Rust); depois
  `python3 scripts/i18n.py update`, traduzir en/es e `check`. Nomes de exercícios/fichas são dados do usuário (não traduzir).
- **Permissões**: só POST_NOTIFICATIONS, VIBRATE, INTERNET (só atualizações) e REQUEST_INSTALL_PACKAGES (só a
  atualização confirmada). O teste `android_manifest_is_minimal` bloqueia permissões novas sem revisão.
- **Offline**: nenhuma função essencial pode depender de internet.
- **Regras de negócio no Rust**, nunca na interface. Sem dependências novas sem justificativa (tamanho, licença, offline).
- **Licenças**: Mochy-Music e outros apps são só inspiração; não copiar código/arte sem verificar licença e documentar origem.
- **Git**: commits pequenos (`feat:`, `fix:`, `docs:`, `test:`), atualizar CHANGELOG/documentação junto. Branch padrão
  `main`; trabalho em branch + PR. **Sempre** fazer push das alterações (o GitHub é a cópia de segurança). Tag/Release
  só com autorização do responsável. Nunca commitar keystore/senhas.

## Decisões já tomadas pelo responsável
- Atualizador completo com internet (verificação manual + semanal desligável; download só com toque; SHA-256 + assinatura).
- E-mail de suporte confirmado: **iempetofaq@gmail.com** (assunto "Suporte EMPETO").
- Uma versão (Release) por fase de trabalho.
- Licença GPL-3.0-only (LICENSE); marca EMPETO fora da licença.
- Desejo: app altamente personalizável ("com a cara do usuário") e migração da interface para **Kotlin + Jetpack Compose**,
  mantendo o núcleo Rust via UniFFI (plano em docs/PLANO_MIGRACAO_KOTLIN.md).

## Pendências conhecidas
- Validar no celular: atualizador, widget, gestos, backup automático, vibração, e-mail, compartilhar, vídeo, WellHub.
- Reinstalação única 0.9.1 → 0.9.2 (chave temporária → chave fixa): backup em arquivo, desinstalar, instalar, restaurar.
- Migração Kotlin: decisões aprovadas em 29/11/2026 (docs/DECISOES.md). M0, M1 e M2 feitas na 0.9.3 (fachada de leitura, fixture real da 0.9.1, tema/navegação/idioma no beta); próxima: M3 (treino: Home, fichas, sessão, cronômetro) — instruções em docs/PROXIMA_ETAPA_M3.md.

# EMPETO — contexto para o Claude Code

Organizador pessoal de treinos para Android, **offline-first**, código aberto. Slogan: "TREINE. EVOLUA. REPITA."
Versão atual: **0.9.1** (banco: schema 7). Estado completo, funcionalidades e roadmap:
**docs/RELATORIO_ESTADO_0.9.1.md** (leia antes de planejar). Próxima grande etapa: **docs/PLANO_MIGRACAO_KOTLIN.md**.

## Stack atual
- Rust (núcleo + controlador) · Slint 1.19 (interface) · SQLite (`rusqlite`, bundled) · Java/JNI (ponte Android em `android/java`).
- APK montado **sem Gradle** por `scripts/build-apk.sh` (cargo-ndk → aapt2 → javac → d8 → zipalign → apksigner).
- **NDK r30 é obrigatório** (o Skia pré-compilado do Slint exige; NDK 29 gera APK que fecha ao abrir).
- CI: `.github/workflows/android.yml` (testes, APK arm64-v8a + x86_64, Release `v<versão do Cargo.toml>` com
  `empeto-update.json`). Assinatura pelos Secrets `KEYSTORE_BASE64`, `KEYSTORE_PASSWORD`, `KEY_ALIAS`, `KEY_PASSWORD`.

## Comandos
```bash
cargo test                                                  # 97 testes (unitários, integração, traduções)
python3 scripts/i18n.py check                               # falha se alguma frase estiver sem tradução
WORKOUT_LANG=pt_BR cargo run --bin workout-desktop          # versão desktop (dados em ./workout-data ou WORKOUT_DATA_DIR)
cargo run --example seed_demo -- workout-data/workout.db    # dados de exemplo
ANDROID_HOME=$HOME/Android/Sdk ./scripts/build-apk.sh       # APK em dist/
cargo test --release --test bench -- --ignored --nocapture  # benchmark 100/1.000/10.000 sessões
```

## Organização
`ui/` (Slint: app.slint, bridge.slint, themes/, components/, screens/) · `src/app` (controlador) · `src/domain` ·
`src/persistence` + `migrations/` · `src/training` · `src/history` · `src/calendar` · `src/import_export` ·
`src/application` · `src/exercise_media` · `src/updater` · `src/i18n` · `src/platform` (JNI/desktop) ·
`resources/i18n` (en, es) · `assets/` (marca e ilustrações SVG) · `docs/`.

## Regras do projeto
- **Dados**: nunca alterar o schema sem nova migração em `migrations/` (não editar as antigas) + teste.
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
- **Git**: commits pequenos (`feat:`, `fix:`, `docs:`, `test:`), atualizar CHANGELOG/documentação junto; não fazer
  push/tag/release sem autorização do responsável.

## Decisões já tomadas pelo responsável
- Atualizador completo com internet (verificação manual + semanal desligável; download só com toque; SHA-256 + assinatura).
- E-mail de suporte confirmado: **iempetofaq@gmail.com** (assunto "Suporte EMPETO").
- Uma versão (Release) por fase de trabalho.
- Desejo: app altamente personalizável ("com a cara do usuário") e migração da interface para **Kotlin + Jetpack Compose**,
  mantendo o núcleo Rust via UniFFI (plano em docs/PLANO_MIGRACAO_KOTLIN.md).

## Pendências conhecidas
- Validar no celular: atualizador, widget, gestos, backup automático, vibração, e-mail, compartilhar, vídeo, WellHub.
- Secrets de assinatura no GitHub (confirmar com o responsável se já foram cadastrados).
- Licença final do projeto (Cargo.toml declara GPL-3.0-only; ainda sem arquivo LICENSE).
- Decisões da migração Kotlin (seção 7.9 do relatório).

# Guia de desenvolvimento e reutilização do código

## Pré-requisitos

| Para | Precisa de |
|---|---|
| Testes do núcleo (`cargo test -p empeto-core -p empeto-ffi`) | Só Rust estável (`rustup`) |
| Testes de tudo e versão desktop Slint | Rust estável, e no Linux `libfontconfig1-dev` e `libxkbcommon-dev` |
| Beta Kotlin (`android-app/`) | JDK 17+, Android SDK (platform 35); para o APK funcional, NDK r30 + `cargo-ndk` |
| APK Android | Android SDK (platform 36, build-tools ≥ 35), **NDK r30+** (o Skia do Slint exige), JDK 17+, alvos Rust Android e `cargo-ndk` |
| Scripts auxiliares | Python 3 |

```bash
rustup target add aarch64-linux-android x86_64-linux-android
```

```bash
cargo install cargo-ndk
```

## Executar

Testes (unitários, integração, catálogos de tradução) de todo o workspace:

```bash
cargo test --workspace
```

Beta Kotlin (testes JVM e APK). Sem `-Pempeto.rust=true` o APK compila mas não leva a biblioteca nativa
(útil sem NDK); as classes Kotlin do núcleo são geradas pelo UniFFI a partir da biblioteca do host:

```bash
./android-app/gradlew -p android-app testDebugUnitTest assembleDebug
./android-app/gradlew -p android-app assembleRelease -Pempeto.rust=true   # com NDK e cargo-ndk
```

Classes Kotlin geradas pelo UniFFI, para consulta:

```bash
cargo build -p empeto-ffi --lib
cargo run -p empeto-ffi --features cli --bin uniffi-bindgen -- generate --library target/debug/libempeto_ffi.so --language kotlin --out-dir /tmp/kt
```

Versão desktop (desenvolvimento da interface). `WORKOUT_DATA_DIR` escolhe a pasta dos dados e `WORKOUT_LANG`
simula o idioma do sistema (`pt_BR`, `en_US`, `es_AR`…):

```bash
cargo run --example seed_demo -- workout-data/workout.db
```

```bash
WORKOUT_LANG=en_US cargo run --bin workout-desktop
```

APK (sem `KEYSTORE`, usa uma chave local de depuração em `build/`):

```bash
ANDROID_HOME=$HOME/Android/Sdk ./scripts/build-apk.sh
```

Benchmark de desempenho (100/1.000/10.000 sessões; resultados em [DESEMPENHO.md](DESEMPENHO.md)):

```bash
cargo test --release --test bench -- --ignored --nocapture
```

## Organização

```
Cargo.toml          workspace + pacote empeto-core (raiz)
src/                empeto-core — regras e persistência, sem interface:
  format.rs         textos de carga/data/duração (iguais nas interfaces Slint e Kotlin)
  theme.rs          tema do usuário (JSON versionado, contraste mínimo, temas salvos)
  domain/           entidades, validações, cronômetro, teclado, calculadoras (anilhas/aquecimento)
  persistence/      SQLite, migrações versionadas (migrations/*.sql), preferências
  training/         biblioteca, fichas, sessões, modelos, progressão, grupos (supersérie/circuito)
  history/          histórico, evolução, recordes, análises (comparação, relatório mensal, diário)
  calendar/         datas locais, grade mês/semana, planejado × realizado
  import_export/    XLSX, backup (.zip + SHA-256), ICS
  application/      preferências, busca, desfazer, gestos, atalhos, armazenamento/backups locais, widget, FAQ
  exercise_media/   ilustrações e links de vídeo
  updater/          verificação de atualizações (decisão; rede/instalação ficam no Java)
  i18n/             tr()/trf!() — mesmos catálogos .po da interface
crates/empeto-ffi/  fachada UniFFI do núcleo para Kotlin (erros tipados, Mutex<Db>, progresso/cancelamento)
crates/empeto-slint/  pacote "workout": interface Slint 0.9.x (sai na 1.0.0)
  ui/               app.slint (casca), bridge.slint (contrato com o Rust), themes/, components/, screens/
  src/app/          controlador: liga a UI aos casos de uso (navegação, diálogos)
  src/platform/     Android (JNI) e desktop
android/            manifesto, recursos e ponte Java da versão Slint (MainActivity, LauncherActivity, receptores, widget)
android-app/        Gradle: beta Kotlin + Compose (com.academialuis.workout.beta)
resources/i18n/     traduções en/es (texto-fonte em português)
assets/             marca e ilustrações (SVG)
migrations/         SQL versionado
scripts/            build-apk.sh, i18n.py, update-metadata.py, licenses.py, gen_exercise_art.py
tests/              integração, i18n, benchmark e compatibilidade com a 0.9.1 (fixtures/0.9.1: não editar)
docs/               arquitetura, decisões, manual, formatos, rastreabilidade, desempenho, licenças
```

A arquitetura e o motivo de cada camada estão em [ARQUITETURA.md](ARQUITETURA.md).

## Regras do projeto (resumo)

- **Offline-first**: nada essencial depende de rede. Dados só no aparelho.
- **Camadas**: regras de negócio em Rust (`empeto-core`); Slint e Kotlin só apresentam; Java/Kotlin só para
  APIs do Android. `empeto-core` não pode depender de Slint, JNI ou UniFFI.
- **Banco**: toda mudança de schema é uma nova migração em `migrations/` (nunca editar as antigas), com teste de
  compatibilidade. O histórico é imutável (gatilhos no SQLite).
- **Textos**: toda frase de interface passa por `@tr("…")` (Slint) ou `tr("…")`/`trf!("…", …)` (Rust).
  Depois de criar frases, rode `python3 scripts/i18n.py update`, traduza em `resources/i18n/{en,es}` e confira com
  `python3 scripts/i18n.py check` (o CI falha se faltar tradução).
- **Permissões**: o teste `android_manifest_is_minimal` impede permissões novas sem revisão.

## Como contribuir

1. Abra uma *issue* descrevendo o problema/ideia.
2. Crie um branch a partir do principal, faça mudanças pequenas e com testes.
3. Rode `cargo test --workspace` e `python3 scripts/i18n.py check`.
4. Atualize a documentação afetada e o `CHANGELOG.md`.
5. Abra um *pull request* explicando o que mudou e como foi testado (desktop e, se possível, aparelho real).

## Licenças

O código é GPL-3.0-only ([LICENSE](../LICENSE)). Veja [LICENCAS.md](LICENCAS.md) antes de reutilizar código ou
dados de terceiros — o Slint tem condições próprias.

# EMPETO — Análise de evolução, personalização, migração para Kotlin e reestruturação

Data: 29/11/2026 · Branch analisado: `claude/happy-feynman-1x67nn` (commit `617ba32`) · Versão: 0.9.1 (schema 7)

> **Status deste documento: proposta.** Nada foi implementado. Cada item marcado como "decisão" precisa da
> aprovação do responsável antes de começar. O código foi tratado como fonte da verdade: tudo o que os documentos
> afirmam foi conferido no código, no GitHub ou na rede, e as divergências estão na seção 1.3.

> **Atualização de 29/11/2026 — o que já foi feito a partir desta análise** (aprovado pelo responsável):
>
> | Item | Situação | Onde |
> |---|---|---|
> | D1 chave fixa | **Implementado**: keystore RSA 4096 + 4 Secrets; reinstalação única explicada no FAQ | 0.9.2 (PR #1) |
> | D3 Release só por tag | **Implementado**: CI publica só em tag igual ao `Cargo.toml`; falha sem chave | 0.9.2 (PR #1) |
> | D4 WellHub | **Implementado**: abre `com.gympass` com `<queries>`, site como alternativa | 0.9.2 (PR #1) |
> | D8, D9, `LICENSE`, `SECURITY.md` | **Implementado** | 0.9.2 (PR #1) |
> | D13 branch `main` | **Implementado** (padrão do GitHub) | — |
> | D5, D6, D7, D12 | **Implementado** na M0: rede confirmada; JNA documentado; beta restaura backup; i18n sem Slint | 0.9.3 (PR #2) |
> | M0 workspace (`empeto-core`, `empeto-ffi`, `crates/empeto-slint`) + `format.rs` no núcleo | **Implementado** | 0.9.3 (PR #2) |
> | Fachada UniFFI (erros tipados, `Mutex<Db>`, `Progress`) — fatia inicial | **Em desenvolvimento** (backup, diagnóstico e tema prontos; fichas/sessão/histórico na M1) | 0.9.3 |
> | Beta Kotlin restaurando backup | **Implementado** (antecipado da M1 para a M0) | 0.9.3 |
> | Tema JSON versionado + contraste + migração 0008 | **Implementado no núcleo** (telas na M2/M6) | 0.9.3 |
> | M1: fachada de leitura (fichas, biblioteca, histórico, sessão, evolução, relatório, diário, busca) | **Implementado** | 0.9.3 (beta alpha01) |
> | M1: fixture real da 0.9.1 + testes em Rust, na fachada e no Kotlin | **Implementado** | 0.9.3 |
> | M1: textos de linha e detalhe da sessão no núcleo (`format`), usados pela Slint e pelo Kotlin | **Implementado** | 0.9.3 |
> | M2: tema Compose (base/AMOLED/destaque/papel de parede/contraste/cantos/cartões), navegação, splash, idioma em tempo real, Configurações | **Implementado** | 0.9.3 (beta alpha02) |
> | M2: capturas de referência (Roborazzi) | **Implementado**; aguardando aprovação do responsável | docs/images/beta-m2 |
> | Sem WorkManager / Glance / DI; vidro só no fundo do app; Everkinetic; licenças conflitantes | **Decidido** (docs/DECISOES.md) | — |
>
> Ainda pendentes: validar no celular, reinstalação única 0.9.1 → 0.9.2, M3 em diante. A comparação de sessões
> (`refresh_compare`, ainda no controlador Slint) vai para o núcleo junto com a tela da M4.

Legenda de situação usada em todo o documento:
**Implementado** · **Parcial** · **Em desenvolvimento** · **Planejado** · **Em avaliação** · **Rejeitado** · **Novo**.

---

## 1. Diagnóstico do estado atual

### 1.1 O que foi conferido e como

| Item | Como foi conferido | Resultado |
|---|---|---|
| Versão | `Cargo.toml`, `android/AndroidManifest.xml` | 0.9.1, `versionCode` 901 (fórmula `maior×10000 + menor×100 + correção` em `scripts/build-apk.sh` e no CI) |
| Banco | `migrations/0001`–`0007` | Schema 7, 9 tabelas, 8 gatilhos (imutabilidade do histórico e de `feeling`) |
| Android | Manifesto | `minSdk 26`, `targetSdk 35`, 4 permissões (POST_NOTIFICATIONS, VIBRATE, INTERNET, REQUEST_INSTALL_PACKAGES) |
| Testes | `grep '#[test]'` + execução | 97 funções de teste, das quais 1 é `#[ignore]` (benchmark). Resultado da execução local: seção 1.2 |
| Traduções | `python3 scripts/i18n.py check` | **OK**: `1070 frases; faltando: en=0, es=0` |
| Biblioteca inicial | `migrations/0002_seed_exercises.sql` | 56 exercícios |
| Ilustrações | `assets/exercises/` | 25 desenhos + `generic.svg` |
| FAQ / contato | `src/application/faq.rs` | 10 perguntas; `SUPPORT_EMAIL = "iempetofaq@gmail.com"` |
| Releases | `gh release list` | 10 Releases publicadas (v0.2.0 a v0.9.1); a v0.9.1 é a "Latest" |
| Secrets de assinatura | `gh secret list` + nome do APK | **Nenhum Secret cadastrado**; o APK da v0.9.1 se chama `empeto-0.9.1-release-debugsigned.apk` |
| Tamanho do APK | Release v0.9.1 | 24,2 MB (arm64-v8a + x86_64) |
| Tamanho do código | `wc -l` | Rust 15.463 linhas (núcleo sem `app`/`platform`: 8.122; `src/app`: 5.732; `src/platform`: 688) · Slint 5.768 · Java 947 |
| Acesso ao Google Maven | `curl` neste ambiente | `dl.google.com` e `maven.google.com` respondem **200** |

### 1.2 Resultados reais de `cargo test` e `i18n.py check`

- `python3 scripts/i18n.py check` → `1070 frases; faltando: en=0, es=0` (código de saída 0).
- `cargo test` → **96 aprovados, 0 falhas, 1 ignorado** (benchmark): 68 unitários (`src/lib.rs`), 26 de integração
  (incluindo `android_manifest_is_minimal`), 2 de traduções, 0 doc-tests.
  Observação de ambiente: no notebook sem `libfontconfig1-dev` (e sem sudo), os pacotes `-dev` foram extraídos
  localmente e apontados por `PKG_CONFIG_PATH`; com debuginfo, a pasta `target/` lotou o disco (~5 GB livres).
  Com `CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0` ela fica em 2,1 GB.

### 1.3 Divergências entre documentação e código

| # | Documento | O que diz | O que o código/GitHub mostra | Gravidade |
|---|---|---|---|---|
| D1 | Relatório §6, CLAUDE.md | Secrets "a confirmar com o responsável" | Não há Secrets. Todas as Releases foram assinadas com chave temporária do CI (APK `…-release-debugsigned.apk`). **O atualizador recusa toda atualização** (verificação de assinatura) e a 0.9.1 instalada hoje não poderá ser atualizada por cima por nenhuma versão futura, nem a Kotlin. | **Crítica** |
| D2 | Relatório §6 | "Não consegui confirmar se as Releases 0.3.1 a 0.9.1 foram publicadas" | Estão publicadas (v0.2.0 a v0.9.1). | Baixa |
| D3 | `.github/workflows/android.yml` | Publica a Release `v<versão>` | Todo push em `claude/**` **republica a mesma tag** com um APK novo, assinado com outra chave temporária, e marca como "Latest". Commits só de documentação trocam o APK da v0.9.1 depois de publicada (confirmado: o commit `617ba32` fez a execução 46216051753 substituir o APK e o `empeto-update.json` da v0.9.1 em 29/11/2026 02:41 UTC; a Release original é de 23/11). | Alta |
| D4 | Relatório §3.7, DECISOES.md | WellHub: "pacote oficial não verificado; o Android decide se abre o app" | Pacote confirmado: **`com.gympass`** ("Wellhub (Gympass)" na Play Store; declarado em `https://gympass.com/.well-known/assetlinks.json`). `https://wellhub.com` **não publica** `assetlinks.json`, então não é App Link verificado: no Android 12+ o endereço atual abre o navegador, não o app. | Média |
| D5 | PLANO_MIGRACAO §5 e §8, Relatório §7.6 | `dl.google.com`/`maven.google.com` bloqueados neste ambiente | Acessíveis (HTTP 200). Pré-requisito da M0 atendido. | Baixa |
| D6 | PLANO_MIGRACAO §1, §3 | "Sem JNI" depois da migração | O código Kotlin gerado pelo UniFFI usa **JNA** (biblioteca `net.java.dev.jna`). Some o JNI escrito à mão, não a ponte nativa. JNA soma ~1–1,5 MB ao APK (bibliotecas nativas por ABI). | Média |
| D7 | PLANO_MIGRACAO §6 | App beta paralelo "sem risco para os dados" | Correto quanto ao risco, mas o beta (`…workout.beta`) **não enxerga** o banco do app principal (sandbox do Android). Para testar com dados reais, o beta precisa restaurar um backup desde cedo (hoje previsto só na M5). | Média |
| D8 | `AndroidManifest.xml` | Comentário: LauncherActivity "mostra o relatório se a última abertura falhou" | Desde a 0.9.1 ela só abre a MainActivity (comentário desatualizado). | Baixa |
| D9 | `Cargo.toml`, `src/lib.rs` | "WORKOUT — organizador pessoal de treinos" | O produto é EMPETO desde a 0.2.0. | Baixa |
| D10 | Relatório §2 | "≈14.600 linhas de Rust" | 15.463 (inclui testes e exemplos). Núcleo (~8.100), Slint (~5.800) e Java (~950) conferem. | Baixa |
| D11 | Relatório §2, CLAUDE.md | "97 testes" | 97 funções `#[test]`, mas 1 é o benchmark `#[ignore]`: `cargo test` executa 96. | Baixa |
| D12 | PLANO_MIGRACAO §3 | "O que fica no Rust: todos os módulos de regra" | `src/i18n` depende do Slint (`slint_code()`, `impl FmtArg for slint::SharedString`). Precisa de ajuste na M0 para o núcleo compilar sem Slint. | Média |
| D13 | — | (não documentado) | O repositório não tem branch `main`: o branch padrão do GitHub é `claude/happy-feynman-1x67nn`. | Média |

### 1.4 Problemas técnicos e oportunidades

1. **Assinatura (D1)** é o maior risco do projeto. Ele bloqueia o atualizador, a migração "por cima" e uma
   futura publicação. Detalhes e plano na seção 4.9 (etapa 0.9.2).
2. **`src/app/mod.rs` (5.732 linhas)**: um único `Controller` com ~179 funções, 313 ligações de callbacks do Slint,
   estado global em `thread_local` (`Rc<RefCell<Controller>>`) e enums de diálogo (`ConfirmAction`, `ChoiceCtx`,
   `TextCtx`, `InfoCtx`, `FileOp`). Ele mistura navegação, estado de tela, formatação e chamadas de regra.
   **Não vale refatorar na versão Slint**: o arquivo sai inteiro na migração. O que se aproveita é
   `src/app/format.rs` (87 linhas, formatação de cargas/datas), que deve ir para o núcleo para que os números da
   versão Kotlin sejam idênticos (critério da M4).
3. **Pontes JNI** (`src/platform/android.rs`, 338 linhas; `MainActivity.java`, 752 linhas): comunicação por
   *polling* (`pollUpdateCheck`, `poll_file_result`, …) com campos `volatile` e `new Thread`. Funciona, mas não tem
   cancelamento nem ciclo de vida. Na versão Kotlin isso vira corrotinas e APIs nativas (seção 4).
4. **Atualizador**: a lógica é boa (URL oficial, tamanho, SHA-256, pacote, versão maior, mesma assinatura, instalação
   com confirmação). Pontos a corrigir na versão Kotlin: (a) a verificação de URL oficial só vale para o endereço
   inicial; os redirecionamentos do GitHub são seguidos sem checar o domínio final (o SHA-256 vindo do JSON oficial
   protege o conteúdo, mas convém limitar a `github.com` e `objects.githubusercontent.com`); (b) a comparação de
   assinatura não aceita rotação de chave (`getApkContentsSigners` em vez de `hasSigningCertificate`); (c) o
   `empeto-update.json` não é assinado, então a confiança é a conta do GitHub (documentar em `SECURITY.md`).
5. **`crash.txt`**: o tratador de sinais (`src/platform/crumbs.rs`) abre o arquivo a cada abertura. A 0.9.1 tirou a
   tela falsa, mas o arquivo vazio continua sendo criado. Inofensivo; some na migração.
6. **Ambiente local**: `cargo test` exige `libfontconfig1-dev` e `libxkbcommon-dev` (documentado em
   DESENVOLVIMENTO.md) só por causa do Slint desktop. Depois da M0, o núcleo testa sem dependências de sistema.
7. **Preferências**: ficam na tabela `app_preference` (dentro do banco) e entram no backup. Bom para a migração:
   a versão Kotlin herda tudo sem conversão. Há chaves legadas (`ui.large_text`, `ui.text_size` → `ui.font_size`)
   tratadas em `application/prefs.rs`, que precisam continuar no núcleo.

### 1.5 Documentação desatualizada

| Arquivo | O que atualizar |
|---|---|
| RELATORIO_ESTADO_0.9.1.md | D1, D2, D4, D5, D10, D11 |
| PLANO_MIGRACAO_KOTLIN.md | Substituir pela versão refinada (seção 4 deste documento): D5, D6, D7, D12, assinatura |
| DECISOES.md | WellHub (D4); nova decisão sobre a chave de assinatura; decisões da migração quando aprovadas |
| CLAUDE.md | Pendências (Secrets confirmados como ausentes, rede liberada); 96 testes executados + 1 benchmark |
| AndroidManifest.xml / Cargo.toml / lib.rs | Comentário da LauncherActivity (D8) e nome "WORKOUT" (D9) |
| LICENCAS.md | Bases de exercícios avaliadas (seção 5.2) |

---

## 2. Funcionalidades da seção 3 do pedido

Formato de cada item: **situação no código → o que falta → validação em aparelho → versão Kotlin**, seguido da ficha
(objetivo, benefício, complexidade, dependências, impacto, permissões, riscos, critérios de aceite, prioridade).

### 2.1 Integração com WellHub — **Parcial**

- **No código**: atalho `wellhub` em `application/shortcuts.rs`; `WELLHUB_URL = "https://wellhub.com"` em
  `src/app/mod.rs`; abre com `ACTION_VIEW` e mostra aviso se falhar.
- **Verificado agora**: pacote `com.gympass` (Play Store "Wellhub (Gympass)"; `assetlinks.json` de `gympass.com`).
  `wellhub.com` não tem `assetlinks.json` → o link atual quase certamente abre o navegador.
  **Não há** deep link de check-in documentado publicamente; não será inventado.
- **Proposta**: tentar `PackageManager.getLaunchIntentForPackage("com.gympass")`; se não houver o app, abrir
  `https://wellhub.com`. No Android 11+ isso exige declarar `<queries><package android:name="com.gympass"/></queries>`
  no manifesto (visibilidade de pacotes; **não é permissão** e não aparece para o usuário). O teste
  `android_manifest_is_minimal` precisa aceitar esse `<queries>` com revisão explícita.
- **Aparelho**: com o app WellHub instalado e sem ele.

| Campo | Valor |
|---|---|
| Objetivo / benefício | Abrir o app WellHub com um toque para fazer o check-in |
| Complexidade | Baixa (≈20 linhas Java hoje; ≈15 Kotlin depois) |
| Dependências | Nenhuma |
| Impacto técnico | Manifesto (`<queries>`), teste do manifesto, ponte `open_app_or_url` |
| Permissões | Nenhuma nova |
| Riscos | Pacote mudar no futuro → o fallback para o site continua funcionando |
| Critérios de aceite | Com o app instalado, abre o app; sem ele, abre o site; nenhum dado enviado |
| Prioridade | **Alta** (0.9.2; corrige comportamento que hoje não cumpre o que promete) |

### 2.2 Animações leves — **Implementado**

- **No código**: `ui.anim_mode` (sistema/ligado/reduzido/desligado), `ui.anim_speed`, `module.decorative_anim`;
  `Controller` lê `system_animations_enabled()` (escala de animação do Android) e reduz durações em 40% no modo
  reduzido.
- **Falta**: nada funcional. Melhorias para o Compose: transições de navegação com elemento compartilhado (cartão da
  ficha → editor), `animateContentSize` em listas e efeito de "mola" na confirmação de série.
- **Compose**: um `MotionSpec` no `CompositionLocal` do tema (durações × velocidade; `snap()` quando desligado).
  Respeitar `Settings.Global.ANIMATOR_DURATION_SCALE == 0` no modo "seguir o sistema".
- **Aparelho**: modo "Remover animações" do Android e aparelho modesto (rolagem a 60 fps).

| Campo | Valor |
|---|---|
| Complexidade | Média (no Compose, faz parte da M2) |
| Permissões | Nenhuma |
| Riscos | Animações pesadas em aparelho fraco → medir com Macrobenchmark na M7 |
| Critérios de aceite | Modo desligado não anima nada; reduzido encurta; decorativas desligáveis à parte |
| Prioridade | Média (paridade M2/M3) |

### 2.3 Atualização automática — **Implementado, não validado; bloqueado pela assinatura (D1)**

- **No código**: `src/updater` (versão, ABI, URL oficial, intervalo de 7 dias, preferências `update.*`) +
  `MainActivity` (rede, SHA-256, verificação, `PackageInstaller`) + `UpdateInstallReceiver`; CI gera
  `empeto-update.json` (`scripts/update-metadata.py`).
- **Falta**: (1) chave fixa (seção 4.9) — sem ela nenhuma atualização é aceita; (2) validar no aparelho;
  (3) CI não republicar tags (D3); (4) melhorias de segurança da seção 1.4 item 4.
- **Kotlin**: decisão continua no Rust (`updater::evaluate`, `pick_apk`, `is_official_url`); rede com
  `HttpURLConnection` em corrotina (sem biblioteca nova); `PackageInstaller` igual. Verificação semanal:
  **manter "ao abrir o app, no máximo 1×/semana"**. WorkManager não é necessário: soma dependência e acordaria o
  aparelho só para algo que o usuário vê ao abrir o app.

| Campo | Valor |
|---|---|
| Complexidade | Baixa para validar; média para portar (M5) |
| Dependências | Chave fixa + Secrets; Release estável por tag |
| Permissões | INTERNET, REQUEST_INSTALL_PACKAGES (já existentes) |
| Riscos | Chave perdida = usuários presos na versão; mitigação: cópia offline da keystore em 2 lugares |
| Critérios de aceite | 0.9.2 → 0.9.3 instala pelo atualizador no celular; APK adulterado é recusado (hash) |
| Prioridade | **Crítica** (0.9.2) |

### 2.4 Vídeos demonstrativos — **Parcial (link do usuário)**

- **No código**: `exercise_media` valida `https://`; `open_url` abre fora do app.
- **Comparação**:

| Critério | A — bibliotecas externas | B — arquivos locais / pacotes opcionais |
|---|---|---|
| Origem | YouTube/sites de terceiros; bases abertas (wger: vídeos em CC BY-SA, cobertura pequena) | Conteúdo próprio ou com licença aberta, empacotado pelo projeto |
| Licença | Vídeos do YouTube não podem ser redistribuídos; incorporar exige a API do YouTube e seus termos | Controlada pelo projeto; CC BY-SA aceitável com atribuição |
| Internet | Obrigatória a cada visualização | Só no download do pacote (ou nenhuma, se embutido) |
| Tamanho | Zero no APK | 200–500 KB por vídeo curto → 56 exercícios ≈ 15–30 MB |
| Manutenção | Links quebram | Produzir/obter o conteúdo é o gargalo |

- **Recomendação**: manter o link do usuário (A) e **não** criar pacotes de vídeo enquanto não houver fonte de
  conteúdo com licença clara. Em vez de vídeo, usar **animação de duas poses** (relaxamento → contração) a partir dos
  desenhos do Everkinetic (CC BY-SA 4.0, seção 5.2): pesa poucos KB, funciona offline e combina com o visual
  monocromático. Situação: **Em avaliação** (depende da decisão de licença das ilustrações).
- **Compose**: alternância entre dois `ImageVector` com `Crossfade`/`AnimatedContent`, respeitando o modo de
  animação; "abrir vídeo" continua com `ACTION_VIEW`.

| Campo | Valor |
|---|---|
| Complexidade | Baixa (link) · Média (duas poses, script de conversão + revisão manual) |
| Permissões | Nenhuma nova |
| Riscos | Licença das imagens; estilo diferente do atual → passar pelo mesmo traço/espessura |
| Critérios de aceite | Funciona offline; atribuição em Sobre e LICENCAS.md; segue o tema |
| Prioridade | Baixa (depois da paridade) |

### 2.5 Ilustrações — **Implementado**

- **No código**: 25 SVGs + genérica gerados por `scripts/gen_exercise_art.py`; `exercise_media::resolve()`
  (escolhida → sugerida por padrão de movimento → genérica); `colorize: Theme.text` no Slint.
- **Cobertura**: os 56 exercícios iniciais recebem ilustração por padrão de movimento; variações (halter × barra ×
  máquina) dividem o mesmo desenho, o que é aceitável.
- **Ampliação**: Everkinetic (CC BY-SA 4.0) tem desenhos de ~100+ exercícios com duas poses. GymMane e Ischys usam
  essa base (com atribuição). Recomendação: importar **da fonte original**, com script próprio de conversão e um
  arquivo de procedência por desenho (seção 5.2). Manter os desenhos próprios como padrão quando existirem.
- **Compose**: estender `gen_exercise_art.py` para emitir também **VectorDrawable** (`res/drawable/ex_*.xml`), sem
  rasterizar; desenhar com `Icon(painterResource(...), tint = MaterialTheme.colorScheme.onSurface)`. Ids estáveis
  continuam no Rust.

| Campo | Valor |
|---|---|
| Complexidade | Baixa (conversão) · Média (nova base) |
| Riscos | Mistura de estilos; obrigação de compartilhar pela mesma licença (ShareAlike) só nos desenhos importados |
| Critérios de aceite | Mesmos ids e mesma escolha automática da 0.9.1; tint segue claro/escuro/AMOLED/contraste alto |
| Prioridade | Média (paridade M3; ampliação depois) |

### 2.6 Boas-vindas — **Implementado**

- **No código**: `ui/screens/onboarding.slint`, 4 etapas, "Pular", refazer em Sobre (`onboarding.done`).
  O texto já menciona o funcionamento sem internet ("Tudo fica no seu aparelho: sem conta, sem anúncios…").
- **Falta**: explicar a **navegação** (barra inferior: Calendário, Treinos, Home, Histórico; engrenagem de
  Configurações) e os **backups fora do aparelho** antes de o usuário precisar deles. Na versão Kotlin, incluir a
  etapa "Deixe com a sua cara" (tema, destaque, cantos) com prévia ao vivo.
- **Compose**: `HorizontalPager` com indicador; estado salvo no núcleo (mesma preferência).

| Prioridade | Média (M5) · Complexidade baixa · Sem permissões |
|---|---|

### 2.7 Configurações básicas — **Implementado**

- **Idioma**: pt-BR (texto-fonte), en, es + "seguir o sistema" (`ui.language`); catálogos `.po`, 1.070 frases.
  - **Kotlin**: script `scripts/i18n.py export-android` gera `res/values/strings.xml` (pt-BR),
    `values-en`, `values-es` a partir dos mesmos `.po` (fonte única da verdade). Chaves estáveis geradas do
    texto-fonte (hash curto + prefixo da tela), para não depender de editar cada frase à mão.
  - Mensagens do núcleo (erros, avisos de importação) continuam traduzidas no Rust: a fachada recebe o idioma em
    `set_language()`.
  - Troca de idioma em tempo real: `AppCompatDelegate.setApplicationLocales` + `locales_config.xml` (no Android 13+
    o idioma também aparece em Configurações do sistema › Idioma do app). Dependência `androidx.appcompat`
    (Apache-2.0) justificada por isso.
- **Fonte**: Pequena/Média/Grande/Extragrande (`ui.font_size`) × escala do Android → no Compose, um fator aplicado à
  `Typography` (o `sp` já inclui a escala do sistema).
- **Tema**: claro/escuro/sistema → base do sistema de tema da seção 3.

| Prioridade | Alta (M2) · Complexidade média · Sem permissões |
|---|---|

### 2.8 Tela de abertura — **Implementado (refeita na 0.9.1)**

- **No código**: `windowBackground` com logo (8–11), `windowSplashScreen*` (12+, `values-v31/styles.xml`) e
  sobreposição no app (~2 s).
- **Kotlin**: `androidx.core:core-splashscreen` (mesma API de 8 a 15) com `setKeepOnScreenCondition` só enquanto o
  núcleo abre o banco. **Remover a sobreposição de ~2 s** (ou reduzir a ~300 ms de esmaecimento): a abertura do banco
  leva <1 ms nos testes, e segurar o logo de propósito atrasa todo uso do app. Decisão do responsável (seção 9).

| Prioridade | Alta (M2) · Complexidade baixa · Critério: abertura a frio ≤ 0.9.1 (Macrobenchmark) |
|---|---|

### 2.9 FAQ e contato — **Implementado**

- **No código**: 10 perguntas em `application/faq.rs`; `compose_email` com `ACTION_SENDTO`
  (`iempetofaq@gmail.com`, assunto "Suporte EMPETO") — endereço definitivo.
- **Cobertura**: já trata offline e privacidade. Faltam perguntas sobre **instalar por cima / chave de assinatura**
  (consequência de D1), **planilhas XLSX** (formato e modelo) e **o que o app envia pela internet** (só a consulta do
  `empeto-update.json`).
- **Kotlin**: FAQ vem do núcleo (traduzido); e-mail igual.

| Prioridade | Média (0.9.2 para as perguntas novas; M5 para a tela) |
|---|---|

---

## 3. Proposta de personalização ("o app com a cara do usuário") — 3.10

### 3.1 Princípios

1. O padrão continua sendo a identidade monocromática EMPETO; nada muda sem o usuário pedir.
2. Todo ajuste tem prévia ao vivo e "Restaurar padrão" (por grupo e geral).
3. A regra fica no Rust: validação, limites, contraste mínimo, formato de arquivo. A interface só aplica.
4. Nenhuma permissão nova. Foto de fundo pelo seletor do sistema (Photo Picker / `ACTION_OPEN_DOCUMENT`).
5. Desempenho primeiro: efeitos caros (vidro, fundo com foto) desligam sozinhos no modo "economia" e quando as
   animações do sistema estão desligadas, se o usuário quiser.

### 3.2 Modelo de dados

Um **tema** é um documento JSON versionado, validado no núcleo (`core::theme`):

```json
{
  "format": "empeto-theme", "version": 1, "name": "Meu tema",
  "base": "system|light|dark|amoled",
  "accent": { "source": "mono|palette|custom|wallpaper", "color": "#RRGGBB" },
  "contrast": "normal|high|system",
  "corner_dp": 12,
  "font": "system|atkinson|inter",
  "card": "filled|outlined|elevated|glass",
  "background": { "kind": "plain|gradient|photo", "colors": ["#..", "#.."] },
  "timer": "ring|number|bar",
  "home": { "order": ["session", "today", "next", "..."], "hidden": ["records"] },
  "icon": "default|light|dark"
}
```

- **Tema ativo**: preferência `theme.current` (JSON) em `app_preference` → entra no backup sem mudar o formato.
- **Temas salvos**: nova tabela `user_theme(id, name, json, created_at, updated_at)` na **migração 0008**
  (com teste de migração a partir do schema 7). Alternativa sem migração: lista JSON em `theme.saved`; a tabela é
  preferível por permitir renomear/excluir sem reescrever tudo.
- **Foto de fundo**: copiada e reduzida (≤ 1440 px, JPEG ~80%) para `files/theme/background.jpg`.
  **Não** entra no `.empetotheme` exportado (privacidade e tamanho). No backup: **Em avaliação** (exige
  `format_version` 2 com entrada opcional, e conferir se a 0.9.x ignora entradas desconhecidas ao restaurar).
- **Exportar/importar**: arquivo `.empetotheme` (JSON acima) via SAF. Importação valida campos, limita tamanho
  (64 KB), ignora chaves desconhecidas e nunca executa nada (diferente dos "módulos" em zip do Mochy-Music, que
  carregam código e exigem *sandbox*).
- **Layout da Home** (ordem/ocultar cartões): regra no núcleo, pode até ser feita na versão Slint, mas a
  recomendação é fazer só no Compose para não duplicar trabalho.

### 3.3 Ajustes, viabilidade e custo

| Ajuste | Viabilidade no Compose | API mínima | Impacto / custo | Fallback | Prioridade |
|---|---|---|---|---|---|
| Base claro/escuro/sistema | `MaterialTheme(colorScheme)` | 26 | Nenhum | — | M2 |
| **AMOLED** | `darkColorScheme` com `background/surface = #000` | 26 | Nenhum | — | M2 |
| Destaque monocromático/paletas | `ColorScheme` gerado por tom (biblioteca `material-color-utilities`, Apache-2.0, ou cálculo HCT próprio no Rust) | 26 | +~100 KB se usar a biblioteca | — | M2 |
| Destaque livre | Seletor HSV próprio; núcleo recusa cor com contraste < 4,5:1 para texto | 26 | Médio | Ajusta luminância automaticamente | M6 |
| **Cores do papel de parede** | `dynamicLightColorScheme/dynamicDarkColorScheme` | **31** | Nenhum | Opção some abaixo do 12 | M2 |
| Contraste normal/alto | Esquema com `onX` reforçado; "sistema" lê `UiModeManager.getContrast()` | 26 (sistema: 34) | Baixo | — | M2 |
| Cantos 0–28 dp | `Shapes` do Material 3 | 26 | Nenhum | — | M2 |
| Fontes embutidas | `FontFamily(Font(R.font.x))` | 26 | **+150–400 KB por família** (pesos 400/600/700) | Sistema | M6 |
| Cartão preenchido/contorno/elevado | `Card`/`OutlinedCard`/`ElevatedCard` | 26 | Nenhum | — | M2 |
| **Cartão vidro** | Desfoque do **fundo do próprio app** sob o cartão (`Modifier.blur`/`RenderEffect`; ou biblioteca Haze, Apache-2.0). `RenderEffect` desfoca o conteúdo da própria camada, não o que está atrás: por isso o vidro só faz sentido com fundo gradiente/foto do app | **31** | GPU; limitar a poucos cartões e desligar em listas longas | Cartão translúcido sem desfoque | M6 |
| Fundo liso/gradiente | `Brush.linearGradient` | 26 | Nenhum | — | M6 |
| Fundo com foto | Photo Picker (`PickVisualMedia`, AndroidX Activity; sem permissão) | 26 (backport) | Memória: decodificar reduzido | Liso | M6 |
| Cronômetro anel/número/barra | `Canvas` + `drawArc` / `LinearProgressIndicator` | 26 | Baixo | — | M3/M6 |
| Home reordenar/ocultar | Lista com arrastar (mesmo componente do editor de fichas) | 26 | Médio | — | M6 |
| **Ícone alternativo** | `activity-alias` + `setComponentEnabledSetting` | 26 | Alguns launchers fecham o app ou removem atalhos ao trocar | — | M6, **Em avaliação** |
| Ícone monocromático | `<monochrome>` no ícone adaptativo (ícones temáticos do Android 13+) | 33 | **Zero custo**, sem alias | Ícone normal | M2 (recomendado no lugar da opção "monocromático" do alias) |
| Temas salvos + exportar/importar | Núcleo + SAF | 26 | Migração 0008 | — | M6 |

**Fontes candidatas** (todas SIL OFL 1.1, compatível com GPL-3.0, exige manter o texto da licença):
Atkinson Hyperlegible (legibilidade, boa para números da sessão) e Inter. Medir o APK antes de aceitar a terceira.

### 3.4 Critérios de aceite da personalização

- Cada ajuste persiste após fechar o app, aparece no backup e tem "restaurar padrão".
- Tema monocromático padrão idêntico ao da 0.9.1 (captura de tela de referência).
- Contraste: textos ≥ 4,5:1 e componentes ≥ 3:1 em todas as combinações aceitas pelo núcleo (teste Rust).
- `.empetotheme` exportado em um aparelho e importado em outro gera o mesmo visual (teste Kotlin de ida e volta).
- Vidro e foto não derrubam a rolagem abaixo de 60 fps em aparelho de referência (Macrobenchmark, M7).

---

## 4. Plano de migração para Kotlin + Compose — revisado (3.11)

Mudanças em relação ao `PLANO_MIGRACAO_KOTLIN.md`, em resumo: **etapa 0.9.2 antes da M0** (chave fixa, CI),
**restaurar backup no beta já na M1**, **workspace com três crates**, **JNA explicitado**, **widget sem Glance na
paridade**, **sem WorkManager**, **fachada com erros/threads/progresso definidos** e **desktop Slint como decisão**.

### 4.1 Validação da arquitetura

| Escolha do plano | Avaliação | Ajuste |
|---|---|---|
| Núcleo Rust via UniFFI | **Aprovada.** Reaproveita ~8.100 linhas e os testes; UniFFI (MPL-2.0) é mantido pela Mozilla e usado em produção (Firefox Android) | Explicitar JNA (D6) |
| Compose + Material 3 | Aprovada | — |
| ViewModels + StateFlow | Aprovada | Um `ViewModel` por tela; estado imutável (`data class`); eventos únicos por `Channel` |
| Notificações/alarmes nativos | Aprovada | Manter `setAndAllowWhileIdle` (sem `SCHEDULE_EXACT_ALARM`) e **sem serviço em primeiro plano**: no Android 14 o FGS exige tipo e permissão própria, fora da matriz de permissões |
| SAF | Aprovada | `ActivityResultContracts.OpenDocument/CreateDocument` |
| PackageInstaller | Aprovada | Igual ao Java atual, com as melhorias da seção 1.4 |
| **Glance** para widget | **Rever** | Glance soma dependência e ~300 KB. Para paridade, portar o widget atual (RemoteViews, 1 layout) para Kotlin. Glance fica **Em avaliação** para um widget novo, interativo |
| SplashScreen | Aprovada | `core-splashscreen` |
| WorkManager (verificação semanal) | **Rejeitado** | Ver 2.3 |
| Injeção de dependência (Hilt/Koin) | Não prevista no plano | **Não usar**: um `object AppGraph` com o `EmpetoCore` e as fábricas dos ViewModels basta para ~25 telas |

### 4.2 O que sai e o que fica

| Sai (na M7) | Fica |
|---|---|
| `ui/` (Slint, 5.768 linhas) | `domain`, `persistence` + `migrations/`, `training`, `history`, `calendar`, `import_export`, `application`, `exercise_media`, `updater`, `i18n` (sem a parte Slint) |
| `src/app/mod.rs` (controlador) | `src/app/format.rs` → vai para o núcleo (`core::format`) |
| `src/platform/` (JNI, `crumbs.rs`) | `resources/i18n` (fonte única das traduções) |
| `android/java/*.java` (reescritos em Kotlin) | `assets/` (marca e ilustrações), `scripts/i18n.py`, `scripts/update-metadata.py`, `scripts/licenses.py` |
| `scripts/build-apk.sh`, dependências `slint`, `slint-build`, `jni`, `android_logger` | Testes Rust (os 96 + benchmark) |

### 4.3 Workspace Cargo

```
Cargo.toml                 # [workspace] members
crates/empeto-core/        # regras + persistência; sem Slint, sem JNI; todos os testes atuais
crates/empeto-ffi/         # fachada UniFFI (cdylib "empeto_ffi"); só tradução de tipos e erros
crates/empeto-slint/       # app atual (ui/, src/app, src/platform) até a M7; depende de empeto-core
android-app/               # projeto Gradle (Kotlin/Compose)
```

- M0 move arquivos com `git mv` (histórico preservado) e não muda comportamento.
- `i18n`: `slint_code()` e `impl FmtArg for SharedString` vão para `empeto-slint` (D12).
- O nome da biblioteca do app Slint continua `workout` (o manifesto da 0.9.x aponta `android.app.lib_name`).

### 4.4 API da fachada (`empeto-ffi`)

**Princípios**: tipos planos (`uniffi::Record`/`uniffi::Enum`), ids `i64`, cargas em **gramas inteiros** (como no
banco), datas em milissegundos UTC + funções de formatação do núcleo para exibição. Nada de SQL no Kotlin.

```rust
#[derive(uniffi::Object)]
pub struct EmpetoCore { db: Mutex<Db>, lang: RwLock<Lang> }

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum CoreError {
    #[error("{message}")] Validation { message: String },       // já traduzida
    #[error("{message}")] NotFound { message: String },
    #[error("{message}")] Conflict { message: String },         // ex.: já há sessão em andamento
    #[error("{message}")] Backup { kind: BackupErrorKind, message: String }, // senha, hash, schema mais novo…
    #[error("{message}")] Import { message: String },
    #[error("{message}")] Storage { message: String },          // disco cheio, E/S
    #[error("{message}")] Internal { message: String },         // bug: registrado no diagnóstico
}

#[uniffi::export(callback_interface)]
pub trait Progress: Send + Sync { fn on_progress(&self, done: u64, total: u64); fn cancelled(&self) -> bool; }

#[uniffi::export]
impl EmpetoCore {
    #[uniffi::constructor] fn open(data_dir: String, lang: String) -> Result<Arc<Self>, CoreError>;
    fn set_language(&self, lang: String);
    fn diagnostics(&self) -> Diagnostics;
    // Home, fichas, biblioteca
    fn home(&self, today_ms: i64) -> HomeView;
    fn plans(&self) -> Vec<PlanSummary>;  fn plan(&self, id: i64) -> Result<PlanDetail, CoreError>;
    fn save_plan(&self, edit: PlanEdit) -> Result<i64, CoreError>;  /* duplicar, excluir, ativar, mover, ligar grupo… */
    fn exercises(&self, filter: ExerciseFilter, offset: u32, limit: u32) -> ExercisePage;
    // Sessão
    fn start_session(&self, day_id: i64) -> Result<SessionView, CoreError>;
    fn active_session(&self) -> Option<SessionView>;
    fn record_set(&self, input: SetInput) -> Result<RecordOutcome, CoreError>; // recorde, próximo passo do grupo
    fn undo(&self, token: i64) -> Result<(), CoreError>;
    fn timer(&self, cmd: TimerCommand, now: TimerClock) -> TimerState;    // regra do cronômetro continua no Rust
    // Histórico e análise
    fn history(&self, offset: u32, limit: u32) -> Vec<SessionSummary>;
    fn evolution(&self, exercise_key: String, period: Period) -> Evolution;
    fn compare(&self, a: i64, b: i64) -> Result<Comparison, CoreError>;
    fn month_report(&self, year: i32, month: u32) -> MonthReport;
    fn calendar(&self, range: DateRange) -> CalendarView;  fn search(&self, query: String) -> SearchResults;
    // Dados (operações longas)
    fn create_backup(&self, dest_fd: i32, password: Option<String>, p: Box<dyn Progress>) -> Result<BackupInfo, CoreError>;
    fn inspect_backup(&self, src_fd: i32, password: Option<String>) -> Result<BackupInfo, CoreError>;
    fn restore_backup(&self, src_fd: i32, password: Option<String>, p: Box<dyn Progress>) -> Result<(), CoreError>;
    fn import_preview(&self, src_fd: i32) -> Result<ImportPreview, CoreError>;  /* aplicar, exportar XLSX/ICS */
    // Preferências, tema, atualizador, widget
    fn prefs(&self) -> Prefs;  fn set_prefs(&self, p: Prefs) -> Result<(), CoreError>;
    fn theme(&self) -> ThemeSpec;  fn set_theme(&self, t: ThemeSpec) -> Result<ThemeSpec, CoreError>; // validado/corrigido
    fn evaluate_update(&self, metadata_json: String, installed_code: i64, abis: Vec<String>) -> UpdateDecision;
    fn widget_summary(&self, today_ms: i64) -> WidgetSummary;
}
```

- **Arquivos**: o Kotlin abre o `Uri` do SAF e passa o **descritor** (`ParcelFileDescriptor.detachFd()`); o núcleo lê
  e grava direto, sem cópia temporária. (Alternativa mais simples, aceitável: copiar para `cacheDir` e passar caminho.)
- **Threads**: todas as funções são síncronas e chamadas em `Dispatchers.IO`. O `Mutex<Db>` serializa o acesso
  (o app tem um usuário e um banco; contenção desprezível). Operações longas recebem `Progress`, que permite cancelar.
- **Erros**: `CoreError` vira exceção Kotlin tipada; o ViewModel mostra `message` (já traduzida).
- **Pânico**: `panic = "unwind"` continua; UniFFI converte pânico em exceção, registrada no diagnóstico.
- **Testes da fachada**: em Rust (chamando os métodos da fachada direto) + Kotlin (JVM com a biblioteca do host).

### 4.5 Continuidade dos dados

| Garantia | Como |
|---|---|
| Mesmo `applicationId` | `com.academialuis.workout` no `build.gradle.kts` (`namespace` pode ser outro) |
| Mesmo banco | `filesDir/workout.db`, aberto pelo mesmo `persistence::Db::open` (migrações e cópia antes de migrar) |
| Mesmo backup | Mesmo `import_export::backup` e `BACKUP_FORMAT_VERSION`; backups da 0.9.x restauram na 1.0 e vice-versa enquanto o schema não mudar |
| Mesma chave | **Só depois da 0.9.2** (seção 4.9). A 0.9.1 instalada hoje tem chave temporária e não aceita nada por cima |
| `versionCode` | Mesma fórmula: 1.0.0 → 10000 (> 901). Betas usam outro `applicationId`, então numeração livre |
| Teste automático | Fixture `tests/fixtures/empeto-0.9.1.db` + `backup-0.9.1.zip` gerados por `examples/seed_demo` na 0.9.1; teste Rust (migra e confere contagens) e teste instrumentado Kotlin (abre pela fachada e confere Home/histórico) |

### 4.6 Build, CI e tamanho

- **Gradle** (AGP + Kotlin + Compose BOM) em `android-app/`, com *version catalog*. Wrapper versionado.
- **Rust no Gradle**: tarefa `Exec` que chama `cargo ndk -t arm64-v8a -t x86_64 -P 26 -o src/main/jniLibs build -p empeto-ffi --release`
  e depois `uniffi-bindgen generate --library … --language kotlin`. Sem plugin de terceiros: `cargo-ndk` já é usado.
- **NDK**: a exigência do r30 vem do Skia do Slint. O `empeto-ffi` não usa Skia; manter o r30 por simplicidade
  enquanto as duas versões coexistirem.
- **ABIs**: sem Skia, `armeabi-v7a` passa a ser viável (aparelhos antigos de 32 bits). **Decisão** (seção 9).
- **Minificação**: R8 ligado, com regras para JNA/UniFFI (`-keep class com.sun.jna.** { *; }` e classes geradas).
- **Tamanho estimado**: núcleo Rust sem Slint ~3–4 MB/ABI + JNA ~0,5 MB/ABI + Compose após R8 ~3–5 MB →
  **~10–14 MB** com arm64+x86_64 (hoje 24,2 MB). Considerar *App Bundle*/split por ABI só se for para a Play Store.
- **CI** (`.github/workflows/android.yml`):
  1. `test`: `i18n.py check` + `cargo test -p empeto-core -p empeto-ffi` (sem dependências de sistema).
  2. `slint-apk`: como hoje, até a M7.
  3. `kotlin`: `./gradlew testDebugUnitTest lintDebug assembleRelease` + Roborazzi (capturas).
  4. `instrumented` (a partir da M3): emulador com KVM no runner (`reactivecircus/android-emulator-runner`).
  5. `release`: **só em tag `v*` criada pelo responsável** (corrige D3); assinatura pelos Secrets; falha se faltar a chave.
- **Ambiente local**: Google Maven acessível; JDK 21 presente; `~/Android/Sdk` sem NDK (instalar `ndk;30.x` e
  `cargo-ndk`). Este notebook não roda emulador (sem VT-x/KVM): testes instrumentados no celular por `adb` ou no CI.

### 4.7 Estratégia de testes

| Nível | Ferramenta | O que cobre |
|---|---|---|
| Núcleo | `cargo test` | Os 96 atuais + fachada + tema + fixture 0.9.1 |
| ViewModels | JUnit + `kotlinx-coroutines-test`; *fake* com a interface `EmpetoCoreInterface` gerada pelo UniFFI | Estados, erros, desfazer, navegação |
| UI | Compose UI Test em **Robolectric** (JVM, rápido) | Fluxos: criar ficha → treinar → finalizar; idiomas; escala de fonte 2,0; temas |
| Capturas | **Roborazzi** (Apache-2.0) | Claro/escuro/AMOLED/contraste alto × pt/en/es nas telas principais |
| Instrumentado | AndroidX Test no emulador do CI | Abrir fixture real, SAF, notificação do cronômetro |
| Desempenho | Macrobenchmark + Baseline Profile (M7) | Abertura a frio ≤ 0.9.1; rolagem do histórico com 10.000 sessões |
| Aparelho | Roteiro manual (Xiaomi do responsável) | Instalação por cima, cronômetro com tela bloqueada, widget, atualizador, e-mail, WellHub |

Lição do projeto `computador_build` (mesmo autor): em Robolectric, `LazyColumn` exige `performScrollToNode` antes de
tocar em itens fora da tela, e `ExposedDropdownMenuBox` dentro de `AlertDialog` travou testes — evitar esse padrão.

### 4.8 Etapas refinadas (cada uma com versão e APK testável)

| Etapa | Versão / APK | Entrega | Critério de aceite |
|---|---|---|---|
| **0.9.2 — Pré-requisitos** | `0.9.2` (Slint, app principal) | Chave fixa + Secrets; CI só publica em tag; WellHub por pacote; FAQ novas; comentários D8/D9; `LICENSE`, `SECURITY.md` | APK assinado com a chave fixa; instalação limpa guiada (seção 4.9); `cargo test` e `i18n check` verdes |
| **M0 — Preparação** | `0.9.3` (Slint, comportamento igual) + `beta 1.0.0-alpha00` | Workspace em 3 crates; esqueleto Gradle; CI construindo as duas versões | APK Slint funcionalmente igual; beta abre e mostra a versão do núcleo e o schema |
| **M1 — Fachada** | `beta alpha01` | Fachada completa de leitura + **restaurar backup** + diagnóstico; fixture 0.9.1 | Beta restaura um backup real da 0.9.2 e mostra fichas/histórico (telas simples) com os mesmos números |
| **M2 — Base** | `beta alpha02` | Tema (seção 3, estrutura + base/AMOLED/destaque/papel de parede/contraste/cantos/cartões simples), navegação, splash, strings pt/en/es, componentes, Configurações básicas | Troca de tema/idioma/fonte em tempo real; capturas de referência aprovadas |
| **M3 — Treino** | `beta alpha03` | Home, fichas/editor, biblioteca/detalhe, sessão, modo foco + teclado, cronômetro (alarmes, notificação, vibração, sons), calculadoras, recuperação de sessão | Fluxo completo no celular; cronômetro certo com tela bloqueada |
| **M4 — Histórico** | `beta alpha04` | Histórico, detalhe, evolução (gráfico em `Canvas` próprio), comparação, relatório, diário, calendário/heatmap, busca | Números idênticos à 0.9.x no mesmo banco (teste automatizado com a fixture) |
| **M5 — Dados e sistema** | `beta 1.0.0-beta01` | XLSX, backups (todos), armazenamento, atualizador, widget, boas-vindas, FAQ/e-mail, WellHub | Backup ida e volta 0.9.x ↔ beta; atualizador baixa e verifica |
| **M6 — Personalização** | `beta 1.0.0-beta02` | Restante da seção 3 (fontes, vidro, fundo, cronômetro, Home, ícone, temas salvos, migração 0008) | Critérios da seção 3.4 |
| **M7 — Lançamento** | **`1.0.0`** (app principal, por cima da 0.9.x) | Checklist 4.10, desempenho, acessibilidade (TalkBack), remoção de Slint/JNI | Checklist 100%; 0.9.x → 1.0.0 instala por cima sem perder dados no celular real |

**Gráficos**: desenhar em `Canvas` (como hoje no Slint) evita dependência (Vico, Apache-2.0, é a alternativa se o
custo crescer).

### 4.9 Chave de assinatura: plano de transição (bloqueante)

1. O responsável gera **uma** keystore de release (`keytool -genkeypair -alias empeto -keyalg RSA -keysize 4096
   -validity 10000`), guarda duas cópias offline e cadastra `KEYSTORE_BASE64`, `KEYSTORE_PASSWORD`, `KEY_ALIAS`,
   `KEY_PASSWORD`. Ninguém além dele precisa ver as senhas.
2. A 0.9.2 é a primeira assinada com essa chave. Como a 0.9.1 instalada tem chave temporária, **a passagem exige uma
   única reinstalação**: fazer backup em arquivo na 0.9.1 → desinstalar → instalar a 0.9.2 → restaurar. O FAQ e a
   Release explicam o passo a passo.
3. Daí em diante, todas as versões (0.9.x e a 1.0.0 Kotlin) instalam por cima e o atualizador funciona.
4. O CI passa a **falhar** em tag sem Secrets, em vez de publicar APK com chave temporária.

### 4.10 Checklist de paridade (0.9.x → 1.0.0)

Mantém a lista do plano atual e acrescenta o que faltava:

- [ ] Fichas: CRUD, dias da semana/sequência A/B/C, modelos com prévia, favoritos, descrição, arrastar + setas, tipos de série, superséries/circuitos, sugestão de progressão
- [ ] Biblioteca: 56 iniciais + personalizados, filtros (grupo, tipo, equipamento, padrão, favoritos, arquivados), paginação, ilustrações (mesma escolha automática), detalhe, vídeo, alternativas, arquivar
- [ ] Sessão: registro, repetir anterior/planejado, valores da sessão anterior, RPE/RIR, substituição (sessão/ficha), desfazer 5 s, recordes, progresso, avaliação, observações, recuperação após queda
- [ ] Modo foco + teclado próprio + gestos (com botões equivalentes)
- [ ] Cronômetro: descanso, ±, rápidas, automático, flutuante, pré-alerta, preparação, segundo plano, sons, vibração, tela ligada
- [ ] Calculadoras de anilhas (estoque, barra) e aquecimento (percentuais)
- [ ] Calendário mês/semana, início da semana, heatmap, ICS, "Adicionar à agenda" sem permissão
- [ ] Histórico paginado, detalhe, evolução (períodos/métricas), comparação, relatório mensal + compartilhar, diário
- [ ] Busca global sem acentos
- [ ] Dados: XLSX importar (prévia, mapeamento, avisos, "Conferi os avisos") / exportar / modelo; backup com senha; backups locais; automático semanal (4 mais recentes); lembrete; armazenamento
- [ ] Atualizador (manual + semanal desligável); widget; diagnóstico técnico
- [ ] Boas-vindas; FAQ/e-mail; WellHub; Sobre (créditos e licenças)
- [ ] Preferências: idioma, tema, texto, densidade, animações/velocidade, recursos opcionais, atalhos da Home, unidade kg/lb, passo de carga — **incluindo chaves legadas**
- [ ] Acessibilidade: rótulos de leitor de tela, alvos ≥ 48 dp, escala de fonte 200%, contraste
- [ ] Permissões: exatamente as 4 atuais (+ `<queries>` do WellHub), `allowBackup=false`, `usesCleartextTraffic=false`

### 4.11 Riscos da migração

| Risco | Prob. | Impacto | Mitigação |
|---|---|---|---|
| Chave de assinatura (D1) | Certa | Crítico | Etapa 0.9.2 + reinstalação única guiada |
| Diferença de números entre versões | Média | Alto | `format.rs` no núcleo; teste com fixture |
| Regressão no cronômetro em segundo plano | Média | Alto | Mesma estratégia de alarme; teste no Xiaomi (MIUI mata processos) |
| Tamanho/tempo de build no notebook | Alta | Médio | Build completo no CI; local só `assembleDebug` de uma ABI; disco do notebook com ~5 GB livres (a compilação desta análise lotou o disco) |
| Escopo cresce (personalização antes da paridade) | Média | Médio | M6 só depois da M5; capturas de referência |
| UniFFI/JNA em release com R8 | Média | Médio | Regras de keep + teste instrumentado com o APK de release |
| Licenças de terceiros | Baixa | Alto | Seção 5; procedência por arquivo |

---

## 5. Projetos open source de referência

### 5.1 Comparação (dados do GitHub em 28–29/11/2026)

| Projeto | Licença | Tecnologias | Funcionalidades interessantes | Boas práticas | Possibilidades para o EMPETO (só o que ainda não existe) |
|---|---|---|---|---|---|
| **openGym** (DuarteSantos8) | AGPL-3.0 (+ CLA); mídia dos exercícios **proprietária** (© Gym visual) | Web (JS) + **Capacitor** para Android/iOS, Swift (Watch), API própria, Docker | Regras de progressão (linear, dupla progressão…), mapa muscular, exercício reserva para máquina ocupada, módulos liga/desliga ("só treino" → "tudo"), importar Strong/Hevy/FitNotes | CHANGELOG, ROADMAP, SECURITY, CONTRIBUTING, CLA, Renovate | **Importar CSV do Strong/Hevy/FitNotes** (formato público); **exercício reserva** na ficha; mapa muscular (desenho próprio). Os "módulos" já existem no EMPETO (recursos opcionais) |
| **Ischys** | MIT | **React Native/Expo** + SQLite local; Kotlin/Swift só para Wear OS/Watch/widgets | 736 exercícios de free-exercise-db (fotos **descartadas** de propósito); ilustração só quando corresponde ao movimento exato; mesclar exercícios duplicados sem perder histórico | TESTING.md, SECURITY.md, `.gitleaks.toml`, NOTICE com atribuições | **Mesclar exercícios duplicados**; política "ilustração só se exata" (o EMPETO usa genérica, equivalente); gitleaks no CI |
| **GymMane** | GPL-3.0-only + termo adicional de atribuição ("Based on GymMane by InlitX") | **Flutter/Dart** | Mapa corporal para montar sessão, semanas de *deload*, "lugares" (equipamento disponível por academia), recorte mensal compartilhável, sem permissão de internet, 22 idiomas | CREDITS.md exemplar (procedência por desenho), TRANSLATING.md, ADDITIONAL_TERMS | **Deload planejado**; **equipamento por academia** (filtra alternativas); CREDITS.md como modelo para o LICENCAS.md |
| **LibreFit** | GPL-3.0-or-later + termos adicionais (atribuição, marca); imagens geradas por IA declaradas "sem direitos autorais" | **Kotlin + Compose** (Material 3 Expressive), Room, DataStore, Koin, Vico, kotlinx-serialization | 800+ exercícios em `res/raw/exercises.json` com validação por JSON Schema no CI; builds reproduzíveis | REPRODUCIBLE.md, schemas do Room versionados, Weblate, política de marca | **Validação por JSON Schema** de dados embutidos; **build reproduzível** (para F-Droid); referência de tema Compose (`ui/theme/Theme.kt`, `ThemeAnimation.kt`) — só inspiração |
| **iTrack** | **Conflito**: GitHub indica MIT, README diz Apache-2.0 | React 18 + TypeScript + Vite + Zustand + **Capacitor**; Supabase opcional | Player de sessão com vídeo grande, calendário editável, mapa muscular (MuscleMap, MIT) | AGENTS.md, fastlane | Pouco a acrescentar; edição de data/duração de sessão concluída **conflita** com o histórico imutável do EMPETO (rejeitado) |
| **Mochy-Music** | GPL-3.0 | **Kotlin + Compose**, Hilt, C++ (áudio) | Personalização extrema: vidro/desfoque progressivo, fontes, cores da capa, "módulos" em zip; **teste de capacidade de desfoque no onboarding** (`BlurCapability.kt`) | Roadmap público, AGENTS/CLAUDE.md, lint | **Testar a capacidade de desfoque do aparelho** antes de oferecer o vidro; cor de destaque extraída da **foto de fundo** (Palette); temas como pacote — no EMPETO só JSON, sem código |

Conclusão: dos seis, **LibreFit** e **Mochy-Music** são as referências de Compose; nenhum combina núcleo Rust +
Compose. A arquitetura proposta (seção 4) segue sendo a mais adequada ao EMPETO, porque preserva o núcleo testado.

### 5.2 Reutilização de código e dados — análise de licenças

Licença declarada do EMPETO: **GPL-3.0-only** (decisão final pendente, seção 9). Regras aplicadas: inspiração ≠ cópia;
sem licença clara, não incorporar; toda incorporação entra em `docs/LICENCAS.md` com origem, versão/commit e licença.

| Fonte | Licença verificada | Compatível com GPL-3.0-only? | Recomendação |
|---|---|---|---|
| Código do **openGym** | AGPL-3.0 | Combinável (GPLv3 §13), mas a parte copiada continuaria AGPL | **Não copiar**; só ideias |
| Mídia do **openGym** | Proprietária (Gym visual) | **Não** | **Proibido** |
| Código do **Ischys** | MIT | Sim (exige manter o aviso) | Só ideias; nada específico vale a cópia |
| Código do **GymMane** | GPL-3.0-only + atribuição §7(b) | Sim, mas obriga exibir "Based on GymMane by InlitX" | **Não copiar**; usar as **fontes originais** dos desenhos |
| Código do **LibreFit** | GPL-3.0-or-later + termos §7 | Sim (pode-se adotar a v3) com atribuição na tela Sobre | Só ideias |
| Imagens do **LibreFit** | Declaradas sem direitos (geradas por IA) | Situação jurídica incerta; qualidade "sem garantia" | **Não incorporar** |
| **iTrack** | Conflito MIT × Apache-2.0 | Ambas compatíveis, mas a ambiguidade precisa ser resolvida | Só ideias |
| Código do **Mochy-Music** | GPL-3.0 | Sim | **Só inspiração** (regra do CLAUDE.md) |
| **Everkinetic** (desenhos de exercícios, duas poses) | CC BY-SA 4.0 | Sim, em sentido único (a Creative Commons declarou a BY-SA 4.0 compatível com a GPLv3). Os desenhos ficam sob CC BY-SA, com atribuição | **Recomendada** para ampliar ilustrações e "duas poses" (2.4/2.5), com script próprio de conversão e procedência por arquivo |
| **Workout Guide** (bryllim) | GitHub: MIT; a arte deriva do Everkinetic (CC BY-SA) | Ambíguo | Usar o **Everkinetic direto** |
| **Open Exercise Art** | GitHub: GPL-3.0; GymMane cita CC BY-SA 4.0 | Ambíguo | Esclarecer com o autor antes de usar |
| **free-exercise-db** (textos) | Unlicense (domínio público) | Sim | **Em avaliação**: nomes/instruções em inglês; serviria só para sugerir exercícios novos. Origem das **fotos** (derivadas de `wrkout/exercises.json`) não documentada → **não usar fotos** |
| **wger** (dados) | Código AGPL-3.0; dados com licenças por item | Verificar item a item | Não recomendado agora |
| UniFFI | MPL-2.0 | Sim (arquivo a arquivo) | Usar (gera código; biblioteca de runtime) |
| JNA | LGPL-2.1 **ou** Apache-2.0 | Sim (escolher Apache-2.0) | Usar (exigido pelo UniFFI) |
| AndroidX / Compose / Material / Roborazzi / Haze / material-color-utilities | Apache-2.0 | Sim | Usar conforme necessidade |
| Fontes Atkinson Hyperlegible / Inter | SIL OFL 1.1 | Sim (licença da fonte acompanha o arquivo) | Avaliar tamanho (3.3) |

**Algoritmos** (não têm direito autoral, só a implementação): fórmula de 1RM, dupla progressão, *deload* — podem ser
implementados do zero no Rust, citando a fonte da fórmula na documentação.

---

## 6. Organização do GitHub (só o que falta)

| Item | Situação | Proposta |
|---|---|---|
| Branch `main` (D13) | Não existe | Criar `main` a partir do commit da 0.9.2, torná-lo padrão e proteger (sem push direto) |
| Publicação de Releases (D3) | A cada push | Só em tag criada pelo responsável |
| `LICENSE` | Falta | Adicionar após a decisão (texto integral da GPL-3.0); deixar a **marca EMPETO** fora da licença em `TRADEMARK.md` curto ou seção do README |
| `SECURITY.md` | Falta | **Recomendado**: atualizador e backups com senha. Como relatar (e-mail iempetofaq@gmail.com), o que é escopo (atualizador, backup, importação de planilhas e de temas), modelo de confiança do `empeto-update.json` |
| `CONTRIBUTING.md` | Falta | Curto, apontando para DESENVOLVIMENTO.md (regras de commits, testes, i18n, licença das contribuições) |
| Templates de issue/PR | Faltam | 2 templates de issue (bug com versão/aparelho/passos; ideia) + 1 de PR (checklist: testes, i18n, CHANGELOG, docs) |
| `docs/images` | Existe | Subpastas `slint-0.9/` e `kotlin-1.0/`; capturas novas geradas pelo Roborazzi (pt/en/es) |
| README e guias | Existem | Na M7: tecnologias (Kotlin/Compose + Rust/UniFFI), build com Gradle, capturas novas; o detalhe técnico continua fora do README |
| Gitleaks / Dependabot | Faltam | Gitleaks no CI (evita vazar a keystore); Dependabot para Gradle e Cargo (opcional) |

---

## 7. Atualização planejada da documentação

| Documento | Mudança | Quando |
|---|---|---|
| `docs/REQUISITOS.md` (novo, consolidando RASTREABILIDADE) | Requisitos funcionais e não funcionais com status (Implementado · Em desenvolvimento · Planejado · Em avaliação · Rejeitado) e critérios de aceite | M0 |
| `docs/PLANO_MIGRACAO_KOTLIN.md` | Substituído pela seção 4 deste documento | Após aprovação |
| `docs/ARQUITETURA.md` | Workspace em 3 crates, fachada UniFFI, diagrama novo; manter o diagrama Slint como histórico até a M7 | M0, M7 |
| `docs/DECISOES.md` | Novas entradas datadas: chave de assinatura, WellHub por pacote, sem WorkManager, sem Glance na paridade, sem DI, decisões da seção 9. **Não apagar** as antigas: marcar como "substituída por …" | A cada decisão |
| `docs/FORMATO_ARQUIVOS.md` | Formato `.empetotheme`; backup `format_version` 2 se a foto entrar | M6 |
| `docs/PERMISSOES.md` (ou seção na ARQUITETURA) | Matriz de permissões + `<queries>` | 0.9.2 |
| `docs/NAVEGACAO.md` | Fluxos de navegação da versão Compose (grafo de rotas) | M2 |
| `docs/TESTES.md` | Pirâmide de testes da seção 4.7, como rodar cada nível | M0 |
| `docs/OPERACOES.md` | Build, CI, assinatura (guarda da chave), como lançar uma versão | 0.9.2 |
| `docs/LICENCAS.md` | Bases avaliadas (5.2); atribuições de tudo o que entrar | A cada incorporação |
| `docs/MANUAL_USUARIO.md`, `docs/FAQ.md` | Personalização; reinstalação única da 0.9.2 | 0.9.2, M6 |
| `CHANGELOG.md`, `CLAUDE.md` | Toda versão | Sempre |

---

## 8. Backlog priorizado

Complexidade: P (≤ 1 dia) · M (2–5 dias) · G (> 1 semana). Prioridade: Crítica · Alta · Média · Baixa.

### 8.1 Correções e validações da 0.9.x

| # | Item | Situação | Compl. | Depende de | Prioridade |
|---|---|---|---|---|---|
| A1 | Keystore + Secrets + reinstalação guiada | Novo | P (mais o tempo do responsável) | Responsável | **Crítica** |
| A2 | CI: publicar só em tag; falhar sem chave | Novo | P | — | **Crítica** |
| A3 | WellHub: abrir `com.gympass` + `<queries>` + teste do manifesto | Parcial → completo | P | — | Alta |
| A4 | FAQ: reinstalação, XLSX, o que vai para a internet | Novo | P | A1 | Alta |
| A5 | Comentários/nomes desatualizados (D8, D9) | Novo | P | — | Baixa |
| A6 | `LICENSE`, `SECURITY.md`, `CONTRIBUTING.md`, templates, branch `main` | Novo | P | Decisão da licença | Alta |
| A7 | Roteiro de validação no celular (relatório §5) | A validar | P | A1 | Alta |
| A8 | Atualizador: checar domínio após redirecionamento | Novo | P | — | Média |

### 8.2 Migração

| # | Item | Compl. | Depende de | Prioridade |
|---|---|---|---|---|
| B1 | M0 workspace + esqueleto Gradle + CI duplo | M | A1, A2 | Alta |
| B2 | M1 fachada + fixture 0.9.1 + restaurar backup no beta | G | B1 | Alta |
| B3 | M2 tema base + navegação + strings | G | B2 | Alta |
| B4 | M3 treino | G | B3 | Alta |
| B5 | M4 histórico | G | B3 | Alta |
| B6 | M5 dados e sistema | G | B4, B5 | Alta |
| B7 | M7 paridade e lançamento 1.0.0 | M | B6 | Alta |

### 8.3 Novidades (depois da paridade, salvo a M6)

| # | Item | Situação | Compl. | Prioridade |
|---|---|---|---|---|
| C1 | M6 personalização completa | Planejado | G | Alta |
| C2 | Ilustrações do Everkinetic + "duas poses" | Em avaliação | M | Média |
| C3 | Importar CSV do Strong/Hevy/FitNotes | Novo | M | Média |
| C4 | Mesclar exercícios duplicados (preservando histórico) | Novo | M | Média |
| C5 | Exercício reserva na ficha | Novo | P | Baixa |
| C6 | *Deload* planejado | Novo | M | Baixa |
| C7 | Equipamento por academia | Novo | M | Baixa |
| C8 | Cache de melhores marcas (relatório §8) | Planejado | M | Baixa |
| C9 | Widget interativo (Glance) | Em avaliação | M | Baixa |
| C10 | `armeabi-v7a` | Em avaliação | P | Baixa |
| C11 | Pacotes de vídeo | Rejeitado por ora (sem fonte de conteúdo licenciado) | G | — |
| C12 | Editar sessão concluída (visto no iTrack/openGym) | **Rejeitado** (contraria o histórico imutável) | — | — |

---

## 9. Cronograma sugerido

Estimativa para uma pessoa com ajuda do Claude, em semanas de trabalho efetivo; cada linha termina com Release
própria e APK testável no celular.

| Ordem | Versão | Conteúdo | Duração estimada |
|---|---|---|---|
| 1 | 0.9.2 | Bloco A (A1–A8) | 1 semana |
| 2 | 0.9.3 + beta alpha00 | M0 | 1 semana |
| 3 | beta alpha01 | M1 | 2 semanas |
| 4 | beta alpha02 | M2 | 2 semanas |
| 5 | beta alpha03 | M3 | 3 semanas |
| 6 | beta alpha04 | M4 | 2 semanas |
| 7 | beta 1.0.0-beta01 | M5 | 2–3 semanas |
| 8 | beta 1.0.0-beta02 | M6 | 2–3 semanas |
| 9 | 1.0.0 | M7 | 1–2 semanas |

Total: **~16–19 semanas**. As betas (`com.academialuis.workout.beta`, ícone diferente, nome "EMPETO β") convivem com
o app principal. Correções urgentes continuam saindo como 0.9.x até a 1.0.0.

---

## 10. Riscos e decisões que precisam de aprovação

### 10.1 Decisões (com recomendação)

| # | Decisão | Recomendação |
|---|---|---|
| 1 | Gerar a keystore definitiva e cadastrar os Secrets (exige uma reinstalação única: backup → desinstalar → instalar 0.9.2 → restaurar) | **Sim, antes de tudo** |
| 2 | Núcleo Rust + interface Kotlin, ou tudo em Kotlin | Núcleo Rust + Kotlin |
| 3 | Android mínimo | Manter 8.0 (API 26); Material You e vidro no 12+ com alternativa |
| 4 | App beta paralelo | Sim, desde a M0, com restaurar backup na M1 |
| 5 | Numeração | 0.9.x para Slint; 1.0.0-alphaNN/betaNN no beta; 1.0.0 para a primeira Kotlin com paridade |
| 6 | Licença | GPL-3.0-only (já declarada; compatível com tudo o que se recomenda usar); marca EMPETO fora da licença |
| 7 | Rede liberada neste ambiente | Já liberada (D5); nada a fazer |
| 8 | Versão desktop após a M7 | Remover junto com o Slint (capturas e testes passam ao Roborazzi). Alternativa: manter o crate Slint como ferramenta de desenvolvimento, com custo de manutenção |
| 9 | Tela de abertura | Manter o logo só enquanto o núcleo abre o banco (sem os ~2 s fixos) |
| 10 | Widget | Portar o atual (RemoteViews) na paridade; Glance depois, se houver widget novo |
| 11 | Ilustrações do Everkinetic (CC BY-SA 4.0) | Aprovar para a fase de novidades, com atribuição em Sobre e LICENCAS.md |
| 12 | `armeabi-v7a` | Incluir só se houver aparelho de 32 bits para atender (custo: +~4 MB) |
| 13 | Ícone alternativo por `activity-alias` | Adiar; usar o ícone temático (`<monochrome>`) do Android 13+ |
| 14 | Branch `main` + publicação só por tag | Sim |

### 10.2 Riscos principais

1. **Assinatura** (crítico, certo): resolvido pela decisão 1; sem ela, nada mais vale a pena.
2. **Paridade incompleta** na 1.0.0: mitigado pelo checklist 4.10 e pela convivência com as betas.
3. **Cronômetro em segundo plano no MIUI**: testar desde a M3 no aparelho do responsável.
4. **Disco do notebook** (~5 GB livres): compilações Rust + Gradle ocupam 5–10 GB; usar o CI para builds completos.
5. **Licenças**: usar só as fontes da tabela 5.2 marcadas como recomendadas; registrar procedência.

---

**Próximo passo**: aguardar a aprovação do responsável. Se aprovado, a sequência começa pela **0.9.2** (chave de
assinatura e CI), que é pré-requisito real da etapa M0.

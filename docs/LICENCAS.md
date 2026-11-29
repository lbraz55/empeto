# Licenças

> **Decidido em 29/11/2026:** o código do EMPETO é **GPL-3.0-only** (arquivo [LICENSE](../LICENSE)). O nome e o
> logotipo EMPETO não fazem parte da licença do código.

## Situação atual do projeto

- O `Cargo.toml` declara `license = "GPL-3.0-only"` e o texto integral está em `LICENSE` (cópia de
  https://www.gnu.org/licenses/gpl-3.0.txt).
- Código, ilustrações (`assets/exercises`) e marca (`assets/branding`) foram feitos para o projeto.
  A marca EMPETO (nome e logotipo) normalmente fica fora da licença do código — vale deixar isso explícito.

## Slint (interface)

O Slint é oferecido sob três licenças, à escolha de quem distribui:

| Opção | O que significa para o EMPETO |
|---|---|
| **GPL-3.0** | Compatível com a licença declarada hoje. Quem distribuir o APK precisa oferecer o código-fonte sob GPL-3.0. |
| **Slint Royalty-free 2.0** | Permite apps de desktop/mobile sem custo, inclusive com código fechado, **exigindo atribuição** ao Slint (ex.: menção "Feito com Slint" na tela Sobre e no site/loja). |
| **Slint Software (comercial)** | Licença paga, para casos fora das anteriores. |

O app já mostra "Feito com Rust, Slint e SQLite" em Configurações › Sobre. Antes de distribuir publicamente (por
exemplo, na Play Store), confirme as condições atuais no site oficial do Slint.

## Dependências Rust

O inventário completo, gerado do `Cargo.lock`, está em [LICENCAS-TERCEIROS.md](LICENCAS-TERCEIROS.md)
(`scripts/licenses.py`). Resumo: a grande maioria é MIT e/ou Apache-2.0; há também Unicode-3.0, BSD, Zlib, ISC,
BSL-1.0 e CC0 — todas permissivas e compatíveis com GPL-3.0. Pacotes com opção LGPL (`r-efi`) também oferecem
MIT/Apache. O único componente com GPL é o Slint (com as alternativas acima).

## Outros componentes

- **UniFFI** (Mozilla, MPL-2.0): gera a fachada Kotlin do núcleo (`crates/empeto-ffi`). Compatível com GPL-3.0.
- **JNA** (`net.java.dev.jna:jna`, beta Kotlin): oferecido sob Apache-2.0 ou LGPL-2.1; o EMPETO usa a Apache-2.0.
- **AndroidX / Jetpack Compose / Material 3 / Navigation / AppCompat / SplashScreen** (beta Kotlin): Apache-2.0.
- **Robolectric** (MIT) e **Roborazzi** (Apache-2.0): só nos testes do beta, não vão para o APK.
- **SQLite**: domínio público (embutido via `rusqlite`/`libsqlite3-sys`).
- **Fontes do sistema**: o app usa as fontes do Android; nenhuma fonte é distribuída no APK.
- **Ícones e ilustrações**: desenhos próprios (traços SVG no código e em `assets/`).
- **Mochy-Music**: usado apenas como inspiração de conceitos (documento EMPETO v1.0); nenhum código ou arte copiado.

## Bases e projetos de terceiros avaliados (29/11/2026)

Nada abaixo foi incorporado ainda. Qualquer incorporação futura entra aqui com origem, commit e licença.
Análise completa: [ANALISE_EVOLUCAO.md](ANALISE_EVOLUCAO.md), seção 5.

| Fonte | Licença verificada | Situação para o EMPETO |
|---|---|---|
| Everkinetic (`everkinetic/data`), desenhos de exercícios | CC BY-SA 4.0 | **Pode ser usada** para ampliar as ilustrações, importada da fonte original, com atribuição; os desenhos continuam sob CC BY-SA 4.0 |
| openGym — mídia dos exercícios | Proprietária (© Gym visual, uso só no openGym) | **Não usar** |
| openGym — código | AGPL-3.0 | Só inspiração |
| LibreFit — imagens | Declaradas sem direitos autorais (geradas por IA) | **Não usar** (situação jurídica incerta) |
| LibreFit — código | GPL-3.0-or-later + termos adicionais | Só inspiração |
| GymMane — código | GPL-3.0-only + atribuição obrigatória | Só inspiração; usar as fontes originais dos desenhos |
| Ischys | MIT | Só inspiração |
| iTrack | **Conflito**: GitHub indica MIT, README diz Apache-2.0 | Não usar até esclarecer |
| Workout Guide (bryllim) | **Conflito**: GitHub indica MIT; arte derivada do Everkinetic (CC BY-SA) | Usar o Everkinetic direto |
| Open Exercise Art | **Conflito**: GitHub indica GPL-3.0; terceiros citam CC BY-SA 4.0 | Não usar até esclarecer |
| free-exercise-db | Unlicense (textos); origem das fotos não documentada | Textos em avaliação; **fotos não** |
| Mochy-Music | GPL-3.0 | Só inspiração de ideias de personalização |

# Próxima etapa: M3 — Treino (instruções para retomar)

Escrito em 29/11/2026, ao fim da M2. Leia junto com `CLAUDE.md` e `docs/ANALISE_EVOLUCAO.md` (seções 4.8 e 4.10).

## Onde paramos

| Etapa | Situação |
|---|---|
| 0.9.2 (chave fixa, CI só por tag, WellHub) | Release publicada |
| M0 (workspace, fachada UniFFI, beta) | Mesclada (PR #3) |
| M1 (leitura + fixture real da 0.9.1) | Mesclada (PR #4) |
| M2 (tema, navegação, abertura, idioma, Configurações) | **PR #5 aberto**, CI verde; capturas em `docs/images/beta-m2` aguardando aprovação |

Pendências do responsável: aprovar as capturas da M2 e mesclar o PR #5; reinstalação única 0.9.1 → 0.9.2 no celular;
validar o beta no celular (APK no artefato `empeto-beta-apk` do CI).

## Antes de começar: espaço em disco

O notebook ficou com ~1,4 GB livres ao fim da M2; a M3 compila Rust + Gradle + Robolectric e precisa de folga.

- Em 29/11 foram movidos para o pen drive (`/media/luis/7018-B759/espaco-notebook-2026-11-29/`), em `.tar`
  verificados com `tar --compare` antes de apagar do disco:
  - `android-system-images.tar` (imagens do emulador, `~/Android/Sdk/system-images`);
  - `android-emulator-e-avd.tar` (`~/Android/Sdk/emulator` e `~/.android/avd`) — o emulador não roda neste
    notebook (VT-x desligado na BIOS);
  - `lixeira.tar` (conteúdo da Lixeira).
  Para devolver: `tar -xf /media/luis/7018-B759/espaco-notebook-2026-11-29/<arquivo>.tar -C ~`.
- **Pedir ao responsável**, se ainda faltar espaço:
  1. o segundo disco (`sdb`, 465 GB) tem partições ext4 não montadas (`sdb5` 117 GB, `sdb6` 106 GB). Usar uma
     delas para `~/Projetos` ou para `CARGO_TARGET_DIR`/`GRADLE_USER_HOME` resolveria de vez — **só com
     autorização**: não sabemos o que há nelas;
  2. limpar o cache do Firefox (~1,3 GB, com o navegador fechado).
- Sempre compilar com `CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0` e apagar `android-app/app/build` ao terminar.

## Escopo da M3 (critério: criar ficha → treinar → finalizar no celular; cronômetro certo com a tela bloqueada)

1. **Fachada de escrita** (`crates/empeto-ffi`, novo `write.rs`), sempre chamando os módulos do núcleo:
   - fichas: criar/editar/duplicar/excluir/ativar/favoritar, dias (criar, editar, mover), exercícios da ficha
     (adicionar, editar alvo/descanso/notas/tipos de série, mover, ligar grupo), modelos prontos com prévia;
   - biblioteca: criar/editar/arquivar exercício, favoritos, alternativas;
   - sessão: iniciar, registrar série (`record_set` + recordes + próximo passo do grupo), repetir anterior/planejado,
     valores da sessão anterior, séries extras, RPE/RIR, substituir exercício (sessão/ficha), observações,
     avaliação, finalizar, descartar, recuperar sessão interrompida, **desfazer 5 s** (`application::undo`);
   - cronômetro: a regra continua em `domain::timer` (relógio de boot); a fachada expõe comandos e estado.
2. **Mover para o núcleo** o que ainda está no controlador Slint e é regra/apresentação da Home e da sessão
   (cartões da Home, próximo treino, textos da sessão), como foi feito com `format` na M1 — a Slint passa a chamar o
   núcleo, sem mudar comportamento.
3. **Telas Compose**: Home (cartões + atalhos), Treinos/editor (arrastar + setas), biblioteca e detalhe do
   exercício (ilustrações: gerar VectorDrawable a partir de `scripts/gen_exercise_art.py`), sessão, **modo foco +
   teclado numérico**, cronômetro (anel/número/barra conforme o tema), calculadoras de anilhas e aquecimento.
4. **Android nativo do cronômetro**: `AlarmManager.setAndAllowWhileIdle` (sem `SCHEDULE_EXACT_ALARM`), notificação
   com contagem regressiva, vibração/sons, tela ligada — mesma estratégia da 0.9.x (`docs/DECISOES.md`), **sem
   serviço em primeiro plano**. Permissão POST_NOTIFICATIONS pedida só quando o usuário ativa o alerta.
5. **Testes**: Rust (fachada de escrita sobre a fixture 0.9.1 e banco novo; desfazer; recuperação), ViewModels com
   núcleo falso, fluxo Compose em Robolectric (criar ficha → iniciar → registrar → finalizar), capturas da sessão e
   do modo foco; teste instrumentado do cronômetro fica para o celular (sem emulador aqui).
6. **Versões**: beta `1.0.0-alpha03` (versionCode 4); app principal continua 0.9.3 (não publicado).
7. **Documentação**: README (seção da nova interface), CHANGELOG, `ANALISE_EVOLUCAO.md` (tabela de status),
   `DECISOES.md`, `CLAUDE.md`; capturas novas em `docs/images/beta-m3`.

## Regras que valem (resumo)

- Regras de negócio só no Rust; textos de tela em `empeto_core::format`; frases novas do Rust em `tr()` +
  `scripts/i18n.py update` + en/es; frases do Kotlin em `strings.xml` nos três idiomas (teste de paridade).
- `tests/fixtures/0.9.1` nunca é editado. Schema muda só com migração nova + teste.
- Commits pequenos, push sempre (o GitHub é a cópia de segurança), PR para `main`; tag/Release só com autorização.
- Nunca commitar a keystore (`~/.android-keys/`).

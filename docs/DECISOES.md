# Decisões de produto adotadas

A documentação v0.2 lista decisões pendentes (seção 7.1) com **recomendações provisórias**. Esta
implementação seguiu exatamente essas recomendações; todas podem ser revistas.

| Tema | Recomendação do documento | Implementado |
|---|---|---|
| Calendário | Calendário interno + exportação ICS; integração nativa depois | Calendário interno (mês/semana) + exportação `.ics` pelo seletor de arquivos. **Sem** `READ_CALENDAR`/`WRITE_CALENDAR`. |
| Cronômetro | Manual como base + automático opcional | Manual por padrão. Opção "Iniciar descanso automaticamente" ao registrar a série. Ação opcional ao fim do descanso: contagem de preparação com alerta de início de série. A série nunca é concluída automaticamente (RN-06). |
| Fichas | Suportar dias da semana e sequência A/B/C | Tipo de agenda por ficha. Dias da semana: cada dia pode ter vários dias da semana. Sequência: o próximo dia é calculado pela última sessão concluída. |
| Navegação | Engrenagem global + 4 destinos | Barra inferior: Calendário, Treinos, Home, Histórico. Engrenagem no cabeçalho de todas as telas. |
| Nome | WORKOUT provisório | Rótulo "Workout"; pacote `com.academialuis.workout`. |
| Unidades | kg, com unidade configurável | Cargas gravadas em **gramas inteiros** (sem ponto flutuante). Exibição em kg (padrão) ou lb. |
| Android mínimo | Definir após protótipo | **API 26 (Android 8.0)**: canais de notificação nativos, `VibrationEffect`, ícone adaptativo. targetSdk 35. |

## Cronômetro em segundo plano

- O tempo é calculado pelo instante de término em `CLOCK_BOOTTIME` (= `SystemClock.elapsedRealtime`),
  que continua contando com o aparelho suspenso e não muda com o relógio do sistema. Após
  reinicialização do aparelho (detectada pelo `boot_id` do kernel), usa o relógio de parede.
- Ao ir para segundo plano, o app agenda `AlarmManager.setAndAllowWhileIdle(ELAPSED_REALTIME_WAKEUP)`
  (não exige `SCHEDULE_EXACT_ALARM`) e mostra uma notificação discreta com contagem regressiva. O
  `TimerAlarmReceiver` vibra (se ativado) e mostra a notificação de alerta.
- Ao voltar, os alarmes são cancelados e o tempo é recalculado; alertas já emitidos não se repetem.
- Se a notificação for negada, o cronômetro segue correto na tela e o app explica a limitação.
- Reinício do aparelho: os alarmes do Android são perdidos (não usamos `RECEIVE_BOOT_COMPLETED`, fora
  da matriz de permissões); ao abrir o app, o estado é restaurado corretamente.

## Outras decisões

- **Uma sessão em andamento por vez** (índice único no banco).
- **Finalizar sessão** remove séries não registradas: o histórico guarda o que foi realizado; o
  snapshot guarda o que foi planejado.
- **Descartar sessão** apaga uma sessão em andamento (nunca uma concluída).
- **Histórico imutável no banco**: gatilhos SQLite impedem alterar/excluir sessões concluídas;
  apenas a desvinculação automática de fichas/exercícios excluídos é permitida.
- **Exercícios** do catálogo são arquivados, não apagados.
- **Importação** nunca sobrescreve sem escolha explícita: padrão cria cópia "(importada)"; substituir
  exige ligar a opção na prévia. Avisos exigem confirmação "Conferi os avisos".
- **Backup em arquivo** pode ter senha (AES-256 no banco dentro do zip); o arquivo fica onde o usuário escolher.
- **Backups locais** ficam na área privada do app, sem senha (só o app acessa), e são apagados se o app
  for desinstalado — por isso o lembrete de cópia externa. O backup automático roda ao abrir o app (não
  há tarefa em segundo plano, que exigiria `RECEIVE_BOOT_COMPLETED`/agendamentos).
- **Widget** atualiza quando o app atualiza a Home (`updatePeriodMillis=0`): sem serviço em segundo plano.
- **Gestos** são atalhos: nunca a única forma de fazer algo.
- **Mídia dos exercícios**: começamos pela recomendação do documento — ilustrações locais e vídeos externos.
  As ilustrações são desenhos próprios do projeto (mesma licença do código), sem conteúdo de terceiros.
  Vídeo é só um link que o próprio usuário cadastra; o app não baixa, não armazena e não sugere vídeos de
  terceiros. Pacotes opcionais de vídeo ficam para depois (exigem controle de download, versão e espaço).
- **Atualizador** (evolução 7): metadados próprios (`empeto-update.json`) publicados pelo CI em cada Release,
  em vez da API do GitHub (sem limite de requisições e com SHA-256/ABIs). Rede, hash, assinatura e instalador
  ficam em Java com APIs do Android (HttpURLConnection, MessageDigest, PackageManager, PackageInstaller) — sem
  bibliotecas novas; a decisão (versão, ABI, URL oficial, intervalo) fica em Rust (`src/updater`). Verificação
  automática ligada por padrão, no máximo semanal, desligável; download só com toque do usuário.
- **Assinatura**: a atualização só é aceita se o APK baixado tiver a mesma assinatura do app instalado. Enquanto
  os Secrets de assinatura não estiverem cadastrados no GitHub, cada build tem chave diferente e o app recusa a
  atualização com uma mensagem clara (o usuário pode instalar manualmente, desinstalando antes).
- **WellHub** *(substituída em 29/11/2026, ver abaixo)*: não há API pública de check-in conhecida e não foi possível confirmar daqui o nome do pacote do app;
  por isso o atalho abre o endereço oficial (`https://wellhub.com`) e o Android decide se abre o app ou o navegador.
  A confirmação do comportamento em aparelho real fica pendente (documento, decisão 17.8).
- **Idioma automático** ("Seguir o sistema"): português para aparelhos em português, espanhol para qualquer
  variante de espanhol e inglês para os demais idiomas. Datas continuam no formato dia/mês/ano em todos os idiomas.
- **Dados não são traduzidos**: nomes da biblioteca inicial de exercícios, grupos musculares e equipamentos são
  dados do usuário (podem ser editados) e ficam como estão. Os cabeçalhos das planilhas exportadas continuam em
  português, porque são parte do formato de arquivo documentado (FORMATO_ARQUIVOS.md).
- **Fonte**: além de Pequena/Média/Grande do documento, foi mantida a opção Extragrande para não piorar a
  experiência de quem já usava a maior escala (preferências não são alteradas silenciosamente).
- **Durabilidade**: SQLite em WAL com `synchronous=FULL` — um pouco mais lento na escrita, mas uma série
  registrada não se perde com queda de energia. Sessão aberta ao iniciar o app gera a pergunta
  "continuar ou descartar" (sem concluir sozinha).
- **Assinatura**: releases devem ser assinadas sempre com a mesma chave (Secrets `KEYSTORE_BASE64`,
  `KEYSTORE_PASSWORD`, `KEY_ALIAS`, `KEY_PASSWORD`). A keystore nunca vai para o repositório.
- **Sem backup em nuvem do Android** (`allowBackup=false`, regras de extração vazias).

## ABIs do APK

O APK inclui **arm64-v8a** (praticamente todos os celulares Android atuais) e **x86_64** (emuladores).
`armeabi-v7a` (32 bits) não é incluído por padrão: o backend Android do Slint usa Skia, que não tem
binários pré-compilados para essa arquitetura; é possível compilar com `ABIS="armeabi-v7a"` e
`ANDROID_NDK` definido (compilação longa do Skia).

## Decisões de 29/11/2026 (aprovadas pelo responsável a partir de docs/ANALISE_EVOLUCAO.md)

- **Chave de assinatura fixa** (0.9.2): keystore RSA 4096, alias `empeto`, nos Secrets do GitHub; cópia fora do
  repositório com o responsável. Como a 0.9.1 foi assinada com chave temporária, a passagem para a 0.9.2 exige uma
  **reinstalação única** (backup em arquivo → desinstalar → instalar → restaurar), explicada no FAQ.
- **Releases só por tag** `v<versão>` criada pelo responsável e igual ao `Cargo.toml`; o CI recusa publicar sem a
  chave fixa. Pushes em branches não publicam mais nada (antes, cada push republicava a mesma tag).
- **Branch `main`** passa a ser o padrão; o trabalho entra por PR.
- **WellHub**: abre o app oficial pelo pacote `com.gympass` (conferido na Play Store e no `assetlinks.json` de
  gympass.com) e, sem o app, o site `https://wellhub.com`. O manifesto declara `<queries>` só para esse pacote
  (visibilidade de pacotes do Android 11+, não é permissão). `wellhub.com` não publica `assetlinks.json`, por isso o
  link sozinho abria o navegador. Sem check-in automático e sem credenciais.
- **Licença**: GPL-3.0-only, com arquivo `LICENSE`; a marca EMPETO (nome e logotipo) fica fora da licença do código.
- **Migração para Kotlin + Compose** (detalhes em docs/ANALISE_EVOLUCAO.md, seção 4):
  - núcleo Rust mantido e exposto por **UniFFI** (o Kotlin gerado usa JNA);
  - workspace com três crates: `empeto-core` (regras + persistência, sem Slint), `empeto-ffi` (fachada) e
    `empeto-slint` (app atual, até a 1.0.0);
  - fachada com erros tipados (`CoreError`), banco atrás de `Mutex<Db>` e interface de progresso/cancelamento para
    operações longas;
  - formatação de números/datas (`format.rs`) vai para o núcleo, para os números serem idênticos nas duas versões;
  - o app beta (`com.academialuis.workout.beta`) restaura backup já na M1 (ele não enxerga o banco do app principal);
  - na paridade: **sem WorkManager** (verificação semanal continua ao abrir o app), **sem Glance** (widget atual
    portado) e **sem injeção de dependência**.
- **Personalização**: tema em JSON versionado, validado no núcleo (inclui contraste mínimo de 4,5:1 para texto);
  temas salvos numa tabela nova (`user_theme`, migração 0008). O "vidro" desfoca só o fundo do próprio app
  (Android 12+), com cartão translúcido como alternativa.
- **Bases de terceiros**: desenhos do Everkinetic (CC BY-SA 4.0) podem ampliar as ilustrações, importados da fonte
  original com atribuição. Mídia do openGym (proprietária) e imagens do LibreFit (direito incerto) não são usadas;
  iTrack, Workout Guide e Open Exercise Art têm licenças conflitantes e ficam de fora até esclarecer.

## Decisões da etapa M2 (29/11/2026)

- **Destaque ajustado, não recusado**: com a base "seguir o sistema" nenhuma cor tem 4,5:1 com o fundo claro e com
  o escuro ao mesmo tempo. A cor escolhida vira semente; o núcleo calcula a cor exibida em cada modo (mistura em
  direção ao preto/branco em passos de 5%) até 4,5:1, ou 7:1 com contraste alto. Substitui a regra de recusar.
- **Um só "claro/escuro"**: o tema novo herda `ui.theme` da 0.9.x e o mantém atualizado (AMOLED = escuro na Slint).
- **Idioma**: a preferência continua no banco (`ui.language`, entra no backup); o beta aplica com
  `AppCompatDelegate.setApplicationLocales` (dependência `androidx.appcompat`, Apache-2.0), que no Android 13+ também
  aparece em "Idioma do app". As mensagens do núcleo seguem a mesma preferência.
- **Abertura**: `core-splashscreen`; o logo fica só enquanto o núcleo abre o banco (sem os ~2 s fixos da 0.9.x).
- **Navegação**: `navigation-compose`; barra inferior Treinos · Home · Histórico (o Calendário entra na M4) e
  engrenagem no topo para Configurações, como na 0.9.x.
- **Vidro** na M2 é um cartão translúcido; o desfoque real (Android 12+) fica para a M6.
- **Capturas de referência** com Roborazzi + Robolectric (testes JVM, sem emulador), gravadas em cada build e
  publicadas pelo CI; a comparação automática entra quando o visual for aprovado.

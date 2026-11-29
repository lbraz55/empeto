# EMPETO — Relatório de estado do aplicativo e roadmap (0.9.1)

> Gerado em 29/11/2026 a partir do relatório Word entregue ao responsável pelo projeto.
> Versão do app: 0.9.1 · Banco de dados: schema 7. O código continua sendo a fonte da verdade: confira antes de agir.

## 1. Resumo executivo

O EMPETO é um organizador pessoal de treinos para Android, offline-first: fichas, execução da sessão, cronômetro, histórico, evolução e backups, com os dados guardados somente no aparelho. A versão atual é a **0.9.1** (banco de dados no schema 7).

Desde a primeira versão foram implementados os dois documentos técnicos (EMPETO v1.0 e Evolução v1.1). O app está **completo em funcionalidades** para uso pessoal; o que falta é principalmente **validação em aparelho real** de recursos que só existem no Android, algumas **decisões suas** e a próxima grande etapa: a **migração da interface para Kotlin + Jetpack Compose**, para ganhar estabilidade de plataforma e personalização profunda.

- **Estado:** estável no desktop e nos testes automáticos (97 testes); última falha relatada no celular (tela de falha falsa) corrigida na 0.9.1.
- **Funcionalidades:** cerca de 90 recursos em 7 áreas (seção 3).
- **Validação pendente no celular:** atualizador, widget, gestos, backup automático, e-mail, compartilhar, vídeo e WellHub (seção 5).
- **Ações suas:** cadastrar os Secrets da chave de assinatura, decidir a licença e responder às decisões da migração (seções 6 e 7).
- **Próximo passo recomendado:** etapa M0 da migração para Kotlin (seção 7).

## 2. Visão geral técnica

| Item | Situação atual |
|---|---|
| Versão | 0.9.1 (código Android 901) |
| Plataforma | Android 8.0+ (API 26); APK com arm64-v8a e x86_64 |
| Tecnologias | Rust (núcleo e controlador) · Slint 1.19 (interface) · SQLite · Java/JNI (ponte Android) · GitHub Actions |
| Tamanho do código | ≈14.600 linhas de Rust · ≈5.800 de Slint · ≈950 de Java |
| Banco de dados | SQLite local, 7 migrações versionadas, histórico imutável por gatilhos, cópia antes de migrar |
| Testes | 97 testes automáticos (unitários, integração e traduções) + benchmark com 100/1.000/10.000 sessões |
| Idiomas | Português (Brasil), inglês e espanhol — 1.070 frases, todas traduzidas (o CI falha se faltar) |
| Permissões | Notificações (opcional), vibração, internet (só atualizações) e instalação de apps (só a atualização confirmada) |
| Distribuição | APK pelas Releases do GitHub, gerado pelo GitHub Actions, com arquivo de metadados para o atualizador |
| Licença | Cargo.toml declara GPL-3.0-only; arquivo LICENSE pendente da sua confirmação |
| Documentação | README visual, manual, FAQ, guias de instalação e desenvolvimento, arquitetura, decisões, desempenho, licenças, rastreabilidade e plano de migração |

## 3. Funcionalidades atuais

Legenda: **Funcionando** = implementado e testado (testes automáticos e/ou versão desktop); **A validar no aparelho** = implementado e compilado, mas depende de recursos que só existem no celular e ainda não foi conferido por você.

### 3.1 Início (Home)

| Funcionalidade | Situação | Detalhe |
|---|---|---|
| Cartões informativos | Funcionando | Sessão em andamento, treino de hoje, próximo da sequência, fichas favoritas, próximos treinos, última sessão, recordes recentes, semana, lembrete de backup e aviso de atualização. |
| Atalhos personalizáveis | Funcionando | Até 4 atalhos (próximo treino, cronômetro, exercícios, buscar, evolução, calendário, histórico, nova ficha, modelos, backups, anilhas, WellHub); sem duplicados; restaurar padrão. |
| Busca global | Funcionando | Fichas, exercícios e sessões, ignorando acentos. |
| Widget da tela inicial | A validar no aparelho | Mostra a sessão em andamento ou o treino de hoje; lê um resumo gerado pelo app. |
| Tela de carregamento | Funcionando | Logo aparece, fica um instante e a tela esmaece (0.9.1). |
| Boas-vindas | Funcionando | 4 etapas no primeiro uso (apresentação, tour, personalização, primeiros passos); pode ser refeita. |

### 3.2 Fichas e biblioteca

| Funcionalidade | Situação | Detalhe |
|---|---|---|
| Fichas (criar, editar, duplicar, excluir, ativar) | Funcionando | Por dias da semana ou em sequência A/B/C; favoritos; descrição/objetivo. |
| Modelos prontos | Funcionando | ABC, Full Body e Push/Pull/Legs com prévia antes de criar. |
| Reordenar | Funcionando | Arrastar dias e exercícios (setas continuam disponíveis). |
| Tipos de série | Funcionando | Normal, aquecimento, drop set, até a falha, back-off e técnica especial. |
| Superséries, trisséries e circuitos | Funcionando | Ícone de corrente liga exercícios; na sessão, passa ao próximo sem descanso. |
| Sugestão de progressão | Funcionando | Propõe aumentar a carga com justificativa; nunca altera a ficha sozinha. |
| Biblioteca de exercícios | Funcionando | 56 exercícios iniciais + personalizados; filtros por grupo, tipo, equipamento, padrão, favoritos, arquivados; paginação. |
| Ilustrações próprias | Funcionando | 25 desenhos monocromáticos + genérica, offline, seguindo o tema. |
| Detalhe do exercício | Funcionando | Técnica, observações, último registro, melhores marcas, alternativas, atalho para evolução. |
| Vídeo demonstrativo | A validar no aparelho | Link https cadastrado pelo usuário, aberto no navegador/app de vídeo. |
| Alternativas | Funcionando | Sugestões do mesmo grupo/padrão + alternativas cadastradas por você. |

### 3.3 Execução do treino

| Funcionalidade | Situação | Detalhe |
|---|---|---|
| Sessão | Funcionando | Carga e repetições reais por série, séries extras, observações, finalizar/descartar, snapshot da ficha. |
| Modo foco + teclado próprio | Funcionando | Uma série por vez, teclado numérico grande, navegação por exercício e série. |
| Registrar com um toque | Funcionando | Repetir anterior / planejado; valores da sessão anterior com "Repetir valores". |
| Desfazer (5 s) | Funcionando | Registro, limpeza, remoção de série, exclusão e arquivamento. |
| Substituição de exercício | Funcionando | Só nesta sessão ou também na ficha. |
| Recordes pessoais | Funcionando | Aviso ao bater carga, repetições, volume ou 1RM estimada (aquecimento não conta). |
| RPE/RIR | Funcionando | Opcional por série. |
| Avaliação do treino (diário) | Funcionando | "Como foi o treino?" de muito ruim a excelente. |
| Recuperação de sessão interrompida | Funcionando | Ao reabrir, pergunta se continua ou descarta; séries salvas mesmo com queda de energia. |
| Calculadoras | Funcionando | Anilhas (menor número, respeitando estoque) e aquecimento (percentuais configuráveis). |
| Vibração ao registrar | A validar no aparelho | Feedback tátil curto (desligável). |

### 3.4 Cronômetro

| Funcionalidade | Situação | Detalhe |
|---|---|---|
| Descanso | Funcionando | Iniciar, pausar, retomar, ajustar ±, durações rápidas, automático ao registrar série, indicador flutuante. |
| Pré-alerta e preparação | Funcionando | Aviso antes do fim e contagem de preparação para a próxima série. |
| Segundo plano / tela bloqueada | A validar no aparelho | Tempo correto por relógio do sistema; alerta por notificação quando permitido. (Validado em versões anteriores no Xiaomi.) |

### 3.5 Histórico e análise

| Funcionalidade | Situação | Detalhe |
|---|---|---|
| Histórico | Funcionando | Lista paginada (100 por vez), detalhe com cargas, intervalos, tipos de série, RPE/RIR e substituições. |
| Evolução por exercício | Funcionando | Gráfico interativo com tendência, períodos (30/90 dias, 1 ano, tudo) e métricas; melhores marcas. |
| Comparação de sessões | Funcionando | Lado a lado com diferenças destacadas por seta e cor. |
| Relatório mensal | Funcionando | Treinos, dias, duração, volume, recordes, médias, sessões por semana, séries por grupo muscular. |
| Compartilhar relatório | A validar no aparelho | Envia o resumo como texto pelo seletor do Android. |
| Diário de treinamento | Funcionando | Avaliação + observações da sessão e dos exercícios. |
| Calendário | Funcionando | Mês/semana, planejado × realizado, mapa de intensidade (opcional). |
| Exportar para agenda | Funcionando | Arquivo .ics e "Adicionar à agenda" sem pedir permissão de calendário. |

### 3.6 Dados, backups e atualizações

| Funcionalidade | Situação | Detalhe |
|---|---|---|
| Planilhas XLSX | Funcionando | Importar (prévia, mapeamento de colunas, avisos, todas as abas), exportar fichas/histórico/tudo e baixar modelo. |
| Backup em arquivo | Funcionando | ZIP com SHA-256 e verificação de integridade; senha opcional (AES-256); restauração segura. |
| Backups no aparelho | Funcionando | Lista com data e tamanho; criar, restaurar, excluir, salvar cópia. |
| Backup automático semanal | A validar no aparelho | Ao abrir o app, mantém os 4 mais recentes; lembrete de cópia externa. |
| Painel de armazenamento | Funcionando | Banco, backups, temporários e total; limpar temporários. |
| Atualizador | A validar no aparelho | Verifica a Release oficial (manual ou semanal), baixa só com seu toque, confere SHA-256, pacote, versão e assinatura, instala com confirmação do Android. |

### 3.7 Personalização, idiomas e ajuda

| Funcionalidade | Situação | Detalhe |
|---|---|---|
| Tema | Funcionando | Claro, escuro ou seguir o sistema; identidade monocromática; cores de sucesso/alerta/erro só onde importam. |
| Texto, densidade e animações | Funcionando | Pequena/Média/Grande/Extragrande (+ escala do Android); compacta/padrão/espaçosa; animações e velocidade; decorativas separadas. |
| Recursos opcionais | Funcionando | Recordes, mapa de intensidade, progressão, gestos, animações decorativas e lembrete de backup (desligar não apaga dados). |
| Gestos | A validar no aparelho | Deslizar no modo foco (séries) e no calendário (períodos). |
| Idiomas | Funcionando | Português, inglês e espanhol, ou seguir o sistema. |
| Ajuda e suporte | Funcionando | 10 perguntas frequentes; "Fale conosco" abre o e-mail para iempetofaq@gmail.com (a validar no aparelho). |
| Atalho WellHub | A validar no aparelho | Abre o endereço oficial; o Android decide se abre o app ou o site. |
| Diagnóstico técnico | Funcionando | Versão, banco, integridade, etapas da última abertura e último erro registrado (Sobre). |

## 4. Histórico de versões

| Versão | Conteúdo principal |
|---|---|
| 0.1.x | Primeira versão (fichas, sessão, cronômetro, calendário, histórico, XLSX, backup); correção da abertura (NDK 30). |
| 0.2.0 | Identidade EMPETO, temas, modo foco, teclado, desfazer, biblioteca aprimorada, modelos, recordes, gráficos, busca. |
| 0.3.0 | Atalhos, recursos opcionais, gestos, armazenamento, backups locais/automático, widget. |
| 0.3.1 | Recuperação de sessão interrompida, gravação durável, aviso de chave de assinatura. |
| 0.4.0 | Idiomas pt/en/es, boas-vindas, abertura, tamanho da fonte, cores semânticas, animações. |
| 0.5.0 | Ilustrações próprias, detalhe do exercício, link de vídeo. |
| 0.6.0 | Valores anteriores, tipos de série, superséries/circuitos, calculadoras. |
| 0.7.0 | RPE/RIR, comparação, relatório mensal, diário, otimização de desempenho. |
| 0.8.0 | Atualizador seguro, atalho WellHub, revisão de permissões. |
| 0.9.0 | FAQ e e-mail no app, README visual, guias, licenças, capturas. |
| 0.9.1 | Remoção da tela de falha falsa; nova tela de carregamento com o logo. |

## 5. O que precisa ser validado no celular

Estes recursos estão implementados e compilados, mas dependem do Android real (não dá para testar na versão desktop). Sugestão de roteiro rápido:

1. Instalar a 0.9.1 e abrir/fechar algumas vezes: deve aparecer só a tela do logo, nunca a tela de falha.
2. Cronômetro com a tela bloqueada e com o app em segundo plano (notificação e vibração).
3. Adicionar o widget à tela inicial e conferir se atualiza ao abrir o app.
4. Deslizar no modo foco e no calendário.
5. Configurações › Backups: conferir se o backup automático aparece depois de abrir o app.
6. Configurações › Sobre › Atualizações › Verificar agora (depende da Release e da chave de assinatura).
7. Botão "Fale conosco", "Compartilhar resumo" do relatório, link de vídeo e atalho WellHub.

## 6. Pendências e decisões suas

| Item | Situação | O que falta |
|---|---|---|
| Secrets da chave de assinatura | Pendente | Cadastrar KEYSTORE_BASE64, KEYSTORE_PASSWORD, KEY_ALIAS e KEY_PASSWORD no GitHub. Sem isso, cada versão tem assinatura diferente e não instala por cima (nem pelo atualizador). |
| Releases no GitHub | A validar no aparelho | Não consegui confirmar daqui se as Releases 0.3.1 a 0.9.1 foram publicadas (a conexão com o GitHub falhou nesta sessão). Conferir a página de Releases. |
| Licença do projeto | Decisão pendente | Confirmar GPL-3.0 (declarada) ou outra opção; depois adicionar o arquivo LICENSE. Opções do Slint em docs/LICENCAS.md. |
| WellHub | Parcial | Confirmar no celular se abre o app; pacote oficial não verificado. |
| Decisões da migração | Decisão pendente | Ver seção 7.9. |

## 7. Plano de migração para Kotlin + Jetpack Compose

**Esta é a próxima grande etapa do projeto.** Status: planejamento concluído (docs/PLANO_MIGRACAO_KOTLIN.md); implementação ainda não iniciada, aguardando suas decisões.

### 7.1 Por que migrar

- **Menos bugs de plataforma:** os problemas mais difíceis até aqui vieram do Slint no Android (abertura com NDK, pontes JNI, teclado e rolagem). Compose é a interface nativa e madura do Android.
- **Personalização profunda:** cores do papel de parede (Material You), desfoque real, fontes, transições e widgets vêm prontos ou quase prontos.
- **Ferramentas:** pré-visualização de telas, testes de interface e relatórios de falha mais maduros.
- **Sem perder o que funciona:** o núcleo em Rust (regras, banco, backups, cálculos e 97 testes) é reaproveitado.

### 7.2 Princípios

1. **Nenhum dado perdido:** mesmo identificador do app, mesmo banco, mesmo formato de backup e mesma chave → a versão Kotlin instala por cima e abre os mesmos dados.
2. **Regras só no Rust:** a interface Kotlin não faz SQL nem recalcula regras.
3. **Offline-first e mesmas permissões.**
4. **Paridade antes de novidade:** a 1.0 só substitui a 0.9.x quando tudo da seção 7.7 funcionar.
5. **A versão Slint continua publicável** (só correções) até a paridade.

### 7.3 Arquitetura alvo

- **Sai:** interface Slint (≈5.800 linhas), controlador ligado ao Slint (≈5.700) e pontes JNI.
- **Fica:** todos os módulos de regras e persistência (≈8.000 linhas), migrações e testes.
- **Ponte:** UniFFI gera as classes Kotlin a partir do Rust, com tipos seguros e sem JNI manual.

```
Telas Compose (Material 3 + tema personalizável)
        |
ViewModels Kotlin (estado de tela)
        |            +--> Android nativo: notificações,
        |                 alarmes, arquivos, instalador,
        |                 widget, splash, e-mail
        v
Ponte UniFFI (gerada automaticamente)
        |
Núcleo Rust: regras, fichas, sessões,
histórico, backups, importação, atualizador
        |
SQLite (files/workout.db) - o banco de hoje
```

### 7.4 Personalização prevista ("o app com a sua cara")

| Ajuste | Opções |
|---|---|
| Base | Claro, escuro, seguir sistema e AMOLED (preto total) |
| Cor de destaque | Monocromático (padrão EMPETO), paletas prontas ou seletor livre |
| Cores do papel de parede | Material You (Android 12+), com alternativa automática em versões antigas |
| Contraste | Normal ou alto |
| Cantos | Ajuste de quadrado a bem arredondado |
| Fonte | Do sistema + 2 ou 3 fontes embutidas |
| Cartões | Preenchido, contorno, elevado ou vidro (desfoque real, Android 12+) |
| Fundo | Liso, gradiente ou foto escolhida por você |
| Cronômetro | Anel, número grande ou barra |
| Home | Reordenar e ocultar cartões; atalhos |
| Movimento | Velocidade, animações decorativas, transições |
| Ícone do app | Claro, escuro ou monocromático (sem permissão nova) |
| Temas salvos | Salvar, trocar, exportar e importar (arquivo para compartilhar) |

A identidade monocromática continua sendo o padrão; tudo tem "restaurar padrão". Inspiração em ideias de apps como o Mochy-Music, sem copiar código ou arte (ele é GPL-3.0).

### 7.5 Etapas

| Etapa | Entrega | Critério de aceite |
|---|---|---|
| M0 — Preparação | Separar o núcleo Rust do Slint; estrutura Gradle; CI construindo as duas versões | Testes Rust verdes; APK Slint igual; APK Kotlin mínimo carregando o núcleo |
| M1 — Ponte do núcleo | API UniFFI para fichas, biblioteca, sessão, histórico, análise, dados e preferências | Teste Kotlin abre um banco da 0.9.1 e lê os mesmos dados |
| M2 — Base | Sistema de tema personalizável, navegação, abertura, idiomas, componentes | Troca de tema/idioma/fonte em tempo real |
| M3 — Treino | Home, fichas, biblioteca, sessão, modo foco, cronômetro, calculadoras | Fluxo criar ficha → treinar → finalizar; cronômetro com tela bloqueada |
| M4 — Histórico | Histórico, evolução, comparação, relatório, diário, calendário, busca | Números idênticos aos da 0.9.1 no mesmo banco |
| M5 — Dados e sistema | Configurações, planilhas, backups, atualizador, widget, boas-vindas, ajuda, recuperação | Backup da 0.9.1 restaura na versão Kotlin; atualização instala por cima |
| M6 — Personalização | Todos os itens da seção 7.4 | Cada ajuste persiste e tem "restaurar padrão" |
| M7 — Lançamento | Checklist de paridade, testes de interface, desempenho, beta no seu celular | Lançar 1.0.0 e remover Slint/JNI do repositório |

A partir da M3, um app de teste paralelo (com.academialuis.workout.beta) pode ser instalado ao lado do principal, sem risco para os seus dados.

### 7.6 Riscos e mitigação

| Risco | Mitigação |
|---|---|
| Troca grande de interface | Núcleo reaproveitado; versão Slint segue publicável; app beta paralelo |
| Perda de dados | Mesmo id, banco e chave; teste automático com banco da 0.9.1; backup antes de atualizar |
| Chave de assinatura diferente | Cadastrar os Secrets antes da M5 |
| APK maior | Estimativa 10–15 MB; minificação (R8); fontes opcionais |
| Acesso concorrente ao banco | Núcleo com trava (Mutex); chamadas em segundo plano; progresso em operações longas |
| Rede bloqueada no ambiente de desenvolvimento | Liberar dl.google.com / maven.google.com antes da M0 (no GitHub Actions já funciona) |
| Licenças | Compose/AndroidX são Apache-2.0; nenhuma cópia de código de outros apps |

### 7.7 Checklist de paridade (0.9.1 → 1.0.0)

- Fichas: CRUD, dias da semana/sequência, modelos, favoritos, arrastar, tipos de série, grupos, progressão.
- Biblioteca: filtros, paginação, ilustrações, detalhe, vídeo, alternativas, arquivar.
- Sessão: registro, repetir anterior/planejado, valores anteriores, RPE/RIR, substituição, desfazer, recordes, progresso, avaliação, observações, recuperação.
- Modo foco e teclado; cronômetro completo (pré-alerta, preparação, segundo plano, sons, vibração).
- Calendário (mês/semana, heatmap, ICS, agenda); histórico (lista, detalhe, evolução, comparação, relatório, diário); busca.
- Dados: XLSX, backup com senha, backups locais e automático, armazenamento; atualizador; widget.
- Boas-vindas, FAQ/e-mail, idiomas, tema/texto/densidade/animações/gestos/módulos/atalhos, acessibilidade.

### 7.8 Testes da migração

- Rust: os 97 testes atuais + testes da ponte.
- Kotlin: testes de ViewModels, testes de interface do Compose (navegação, sessão, idiomas, escala de fonte, temas) e capturas de tela automáticas.
- Compatibilidade: banco de exemplo da 0.9.1 como referência.
- Aparelho real: instalação por cima, cronômetro, notificações, widget, atualizador, seletor de arquivos.

### 7.9 Decisões necessárias para começar

| Decisão | Situação | Recomendação |
|---|---|---|
| Núcleo Rust + interface Kotlin, ou tudo em Kotlin | Decisão pendente | Núcleo Rust + Kotlin (reaproveita lógica e testes) |
| Android mínimo | Decisão pendente | Manter 8.0; Material You e desfoque no 12+ com alternativa |
| App beta paralelo | Decisão pendente | Sim, a partir da M3 |
| Numeração | Decisão pendente | 1.0.0 para a primeira versão Kotlin completa |
| Liberar dl.google.com / maven.google.com | Decisão pendente | Liberar para compilar e testar o Compose neste ambiente |
| Secrets da assinatura | Pendente | Cadastrar antes da M5 |

## 8. Outras ideias planejadas ou em estudo

| Funcionalidade | Situação | Detalhe |
|---|---|---|
| Personalização completa (seção 7.4) | Em planejamento | Será feita na M6 da migração; parte dela é possível no Slint se a migração for adiada. |
| Pacotes opcionais de vídeo | Planejado | Conteúdo próprio/licenciado baixado sob demanda, com gerenciamento de espaço. |
| Cache de melhores marcas | Planejado | Deixar recordes e relatórios instantâneos com históricos muito grandes (hoje ≈230 ms com 10.000 sessões). |
| Testes de interface automatizados | Planejado | Entram naturalmente com o Compose (M7). |
| Capturas em inglês/espanhol no README | Planejado | Após a migração, com o visual novo. |
| Publicação na Play Store | Em planejamento | Exige licença definida, política de privacidade e chave de assinatura fixa. |
| Integração WellHub mais profunda | Em planejamento | Só se houver API oficial; hoje apenas abre o destino oficial. |

## 9. Próximos passos sugeridos

1. Testar a 0.9.1 no celular com o roteiro da seção 5 e me enviar o que encontrar.
2. Cadastrar os Secrets da chave de assinatura no GitHub.
3. Responder às decisões da seção 7.9 (e, se possível, a da licença).
4. Com as decisões, eu inicio a M0 da migração e entrego um APK de teste a cada etapa a partir da M3.

//! Perguntas frequentes e contato (documento de evolução v1.1, seção 10).

/// Endereço de suporte confirmado pelo autor do projeto.
pub const SUPPORT_EMAIL: &str = "iempetofaq@gmail.com";
pub const SUPPORT_SUBJECT: &str = "Suporte EMPETO";

/// (pergunta, resposta) — exibidas com `tr()`.
pub const FAQ: [(&str, &str); 11] = [
    (
        "Como criar minha primeira ficha?",
        "Em Treinos, toque em \"Nova ficha\" (ou em \"Modelos\" para começar de um modelo pronto). Dê um nome, escolha se os dias seguem os dias da semana ou uma sequência A/B/C, adicione os dias e, em cada dia, os exercícios com séries, repetições, carga e descanso.",
    ),
    (
        "Como iniciar um treino?",
        "Na Home, toque em \"Iniciar\" no cartão do treino de hoje — ou abra a ficha em Treinos e toque em \"Iniciar\" no dia desejado. Só existe uma sessão em andamento por vez.",
    ),
    (
        "Como registrar carga e repetições?",
        "Na sessão, ajuste carga e repetições de cada série e toque no ✓. \"Repetir anterior\" e \"Planejado\" preenchem os campos com um toque, e o modo foco mostra uma série por vez com teclado numérico grande. Errou? Use \"Desfazer\" no aviso.",
    ),
    (
        "Como funciona o cronômetro?",
        "O descanso pode começar sozinho ao registrar uma série (Configurações › Cronômetro) ou pelo botão Cronômetro. Ele continua correto com a tela bloqueada ou o app em segundo plano; se você permitir notificações, o aviso de fim de descanso aparece mesmo fora do app.",
    ),
    (
        "Como restaurar um backup?",
        "Em Configurações › Backups, toque em \"Restaurar\" em um backup do aparelho ou em \"Restaurar de um arquivo…\" para um backup salvo fora dele. O app valida o arquivo antes e guarda uma cópia dos dados atuais caso algo falhe.",
    ),
    (
        "Onde ficam armazenados meus dados?",
        "Somente neste aparelho, na área privada do app (banco SQLite). Não há conta nem nuvem. Desinstalar o app apaga os dados — por isso salve de vez em quando um backup fora do aparelho.",
    ),
    (
        "O aplicativo funciona sem internet?",
        "Sim. Tudo funciona offline: fichas, sessões, cronômetro, histórico, ilustrações, relatórios e backups. A internet só é usada, se você permitir, para verificar atualizações, e quando você abre um link de vídeo ou o atalho do WellHub.",
    ),
    (
        "Como atualizar o EMPETO?",
        "Em Configurações › Sobre › Atualizações, toque em \"Verificar agora\" (ou deixe a verificação automática semanal ligada). Se houver versão nova, toque em \"Baixar e instalar\" e confirme na tela do Android. Seus dados são mantidos.",
    ),
    (
        "O Android diz \"app não instalado\" ao atualizar. O que fazer?",
        "Até a versão 0.9.1 cada versão era assinada com uma chave diferente, e o Android não instala uma versão por cima da outra nesse caso. A partir da 0.9.2 a chave é sempre a mesma. Para passar uma única vez: na versão instalada, toque em Configurações › Backups › \"Salvar backup em arquivo…\" e guarde o arquivo fora do app, desinstale o EMPETO, instale a versão nova e use \"Restaurar de um arquivo…\". Depois disso as atualizações instalam por cima sem perder dados.",
    ),
    (
        "Como utilizar ilustrações e vídeos?",
        "Cada exercício tem uma ilustração própria, disponível sem internet. Em Exercícios › (exercício) › Editar você pode escolher outra ilustração e colar um link de vídeo (https) — ele abre no navegador ou no app de vídeo do aparelho.",
    ),
    (
        "Como enviar sugestões ou relatar problemas?",
        "Toque em \"Fale conosco por e-mail\" logo abaixo. O app abre seu aplicativo de e-mail com o destinatário e o assunto preenchidos; nada é enviado sem você. Se puder, conte a versão do app (Configurações › Sobre) e o que aconteceu.",
    ),
];

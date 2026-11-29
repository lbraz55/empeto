# Política de segurança

## Versões cobertas

Só a versão mais recente publicada em [Releases](https://github.com/lbraz55/empeto/releases/latest) recebe correções.

## Como relatar uma vulnerabilidade

Envie um e-mail para **iempetofaq@gmail.com** com o assunto `Segurança EMPETO`. Não abra issue pública antes da
correção. Inclua a versão do app (Configurações › Sobre), o aparelho/Android e os passos para reproduzir.
Resposta esperada em até 7 dias.

## O que está no escopo

- **Atualizador** (`src/updater`, `MainActivity.updateCheck/updateDownload/verifyApk`): aceitar um APK que não seja
  da Release oficial, com hash diferente, de outro pacote, de versão menor ou com outra assinatura.
- **Backups** (`src/import_export/backup.rs`): arquivos `.zip` com senha (AES-256) que abrem sem a senha, ou
  arquivos adulterados que passam pela verificação de integridade (SHA-256 + `PRAGMA integrity_check`).
- **Importação de planilhas XLSX** e, futuramente, de temas (`.empetotheme`): arquivos que travam o app, escrevem
  fora da área do app ou alteram o histórico concluído (que é imutável).
- **Permissões e componentes exportados** (`android/AndroidManifest.xml`).

## Modelo de confiança do atualizador

1. O app só consulta `https://github.com/lbraz55/empeto/releases/latest/download/empeto-update.json` (HTTPS, sem
   tráfego em texto claro).
2. O JSON informa URL, tamanho e SHA-256 do APK; a URL precisa começar com o endereço das Releases oficiais.
3. O APK baixado precisa ter o mesmo tamanho e SHA-256, o mesmo pacote (`com.academialuis.workout`), `versionCode`
   maior e **a mesma assinatura** do app instalado.
4. A instalação passa sempre pela confirmação do Android (`PackageInstaller`); nunca é silenciosa.

O `empeto-update.json` não tem assinatura própria: a confiança está na conta do GitHub do projeto e na chave de
assinatura do APK (passo 3). Quem controlar a conta **e** a chave pode publicar uma atualização; por isso a chave
fica só nos Secrets do repositório e em cópias offline do responsável, nunca no repositório.

## Fora do escopo

- Aparelhos com root ou com o app modificado.
- Ataques que exigem acesso físico ao aparelho desbloqueado (os dados ficam na área privada do app, sem
  criptografia própria além da do Android).

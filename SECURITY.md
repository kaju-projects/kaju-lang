# Política de segurança

## Versões com suporte

Só a última versão publicada em Releases recebe correções de segurança.

## Como relatar

Não abra uma issue pública. Use o relato privado do GitHub, na aba
Security do repositório, em "Report a vulnerability":
https://github.com/kaju-projects/kaju-lang/security/advisories/new

Se a página não abrir, abra uma issue pedindo um contato privado, sem descrever
a falha.

Inclua a versão (`kaju --versao`), o sistema, o programa que reproduz o
problema e o impacto que você enxerga.

## Prazos

Respondemos em até 7 dias. Publicamos o aviso depois que houver uma versão
corrigida, com crédito a quem relatou, se a pessoa quiser.

## Escopo

O kaju executa programas com acesso aos arquivos e permissões de quem os roda.
Não existe sandbox: não rode programas em que você não confia. Entram no escopo
falhas do interpretador, dos instaladores, da extensão e dos binários publicados.

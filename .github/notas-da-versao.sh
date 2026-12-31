#!/usr/bin/env sh
# Escreve as notas de uma versão, tiradas do CHANGELOG.md.
#
# Uso: sh .github/notas-da-versao.sh 1.2 > notas.md
#
# O GitHub quebra a linha a cada fim de linha das notas. Por isso as linhas de um
# mesmo item, ou de um mesmo parágrafo, são juntadas numa só.
set -eu

RAIZ=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
NOTAS=$(awk -v v="$1" '
    /^## \[/ { if (achou) exit; achou = index($0, "## [" v "]") == 1; next }
    !achou { next }
    /^$/ || /^#/ || /^- / { printf "\n%s", $0; aberta = /^- /; next }
    { sub(/^ +/, ""); printf "%s%s", (aberta ? " " : "\n"), $0; aberta = 1 }
    END { print "" }
' "$RAIZ/CHANGELOG.md")

if [ -z "$NOTAS" ]; then
    echo "erro: o CHANGELOG.md não tem a versão $1" >&2
    exit 1
fi
printf '%s\n' "$NOTAS" | sed '/./,$!d'

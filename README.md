<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="logo/horizontal/transparente/kaju-horizontal-transparente-colorida-para-fundo-escuro.svg">
  <img src="logo/horizontal/transparente/kaju-horizontal-transparente-colorida.svg" alt="kaju" width="420">
</picture>

**A linguagem de programação brasileira.**<br>
Palavras-chave, biblioteca padrão e mensagens de erro em português. Interpretador escrito em Rust.

[Aprenda com o Livro](docs/livro/src/SUMMARY.md) &nbsp;•&nbsp; [Especificação](ESPECIFICACAO.md) &nbsp;•&nbsp; [Exemplos](exemplos/) &nbsp;•&nbsp; [Baixar](https://github.com/kaju-projects/kaju-lang/releases/latest)

[![CI](https://github.com/kaju-projects/kaju-lang/actions/workflows/ci.yml/badge.svg)](https://github.com/kaju-projects/kaju-lang/actions/workflows/ci.yml)
[![Versão](https://img.shields.io/github/v/release/kaju-projects/kaju-lang?label=vers%C3%A3o&color=F5821F)](https://github.com/kaju-projects/kaju-lang/releases)
[![Downloads](https://img.shields.io/github/downloads/kaju-projects/kaju-lang/total?label=downloads&color=3F9142)](https://github.com/kaju-projects/kaju-lang/releases)
[![Licença](https://img.shields.io/github/license/kaju-projects/kaju-lang?label=licen%C3%A7a&color=7A3E1D)](LICENSE)

</div>

```kaju
registro Fruta(nome, preco)

funcao descreva(fruta) {
    escolha fruta.preco {
        caso p se p < 5 { retorne $"{fruta.nome}: barata, R$ {p}" }
        padrao { retorne $"{fruta.nome}: R$ {fruta.preco}" }
    }
}

para cada fruta em [Fruta("caju", 4), Fruta("manga", 7)] {
    escreva(descreva(fruta))
}
```

```
$ kaju frutas.kaju
caju: barata, R$ 4
manga: R$ 7
```

## O que a linguagem tem

- **Português de ponta a ponta:** palavras-chave (`se`, `enquanto`, `funcao`, `classe`), operadores lógicos (`e`, `ou`, `nao`) e biblioteca padrão.
- **Funções de primeira classe:** closures, parâmetros padrão, argumentos nomeados, variádicos (`...resto`) e encadeamento com `|>`.
- **Orientação a objetos:** classes, herança (`herda`), chamadas à superclasse (`base.metodo()`), membros estáticos, `registro` para dados e `enum`.
- **Padrões no `escolha`:** valores, listas, dicionários e guardas com `se`.
- **Coleções com métodos:** `.mapeie`, `.filtre`, `.reduza` e `.junte` se encadeiam, com fatiamento (`lista[1:3]`) e espalhamento (`[...a, ...b]`).
- **Um tipo `numero`:** inteiros exatos de qualquer tamanho e decimais, sem tipos separados.
- **Nulos sem susto:** `?.` só acessa se não for nulo e `??` dá um valor padrão.
- **Exceções e módulos:** `tente` / `capture` / `finalmente`, `lance` e `importe "arquivo.kaju" como m`.
- **Testes embutidos:** `afirme(...)` e o comando `kaju teste`.

### Erros que mostram onde e por quê

```
$ kaju programa.kaju
erro[K001]: a variável 'idde' não foi definida
 --> programa.kaju:2:9
  |
2 | escreva(idde)
  |         ^^^^ não existe nenhuma variável com este nome
  |
ajuda: você quis dizer 'idade'?

dica: rode 'kaju explique K001' para entender este erro.
```

## Instalação

O `kaju` é um executável nativo autossuficiente: para **usar** o kaju basta o binário no `PATH`, **sem precisar do Rust**. Há duas formas de instalar: baixar um **binário pronto** (mais simples) ou **compilar a partir do código-fonte** (precisa de Rust).

### Binário pronto (recomendado)

A cada versão, binários pré-compilados ficam na [página de Releases](https://github.com/kaju-projects/kaju-lang/releases). Não precisa clonar o repositório.

**Linux x86_64 (inclusive servidor/VPS, via linha de comando):**

```bash
curl -L -o kaju.tar.gz https://github.com/kaju-projects/kaju-lang/releases/latest/download/kaju-linux-x86_64.tar.gz
tar -xzf kaju.tar.gz
sudo install -m 755 kaju /usr/local/bin/kaju    # instala no PATH (com root)
kaju --versao
```

Sem `sudo`? Instale só para o seu usuário: `mkdir -p ~/.local/bin && mv kaju ~/.local/bin/` (garanta que `~/.local/bin` está no `PATH`).

**macOS:** baixe `kaju-macos-arm64.tar.gz` (Apple Silicon) ou `kaju-macos-x86_64.tar.gz` (Intel), extraia e mova o `kaju` para o `PATH` como acima. Como o binário não é assinado, na primeira execução pode ser preciso liberá-lo: `xattr -d com.apple.quarantine kaju`.

**Windows:** baixe `kaju-windows-x86_64.zip`, extraia o `kaju.exe` para uma pasta e adicione essa pasta ao `PATH` (Configurações → variáveis de ambiente).

> Descompactar apenas coloca o binário na pasta atual; o que o torna disponível em qualquer lugar é **movê-lo para um diretório do `PATH`**.

### Compilar a partir do código-fonte (precisa de [Rust](https://www.rust-lang.org/pt-BR))

Comece clonando o repositório:

```bash
git clone https://github.com/kaju-projects/kaju-lang.git
cd kaju-lang
```

**Linux e macOS:** o script de instalação compila e instala o `kaju` em `~/.local/bin`:

```bash
./install.sh          # ou: PREFIX=/usr/local ./install.sh  (para todos os usuários)
```

Alternativa multiplataforma (Linux, macOS e **Windows**), instalando em `~/.cargo/bin`, que o `rustup` já deixa no `PATH`:

```bash
cargo install --path .
```

> No Windows, rode isso no PowerShell dentro da pasta do projeto. O `install.sh` também funciona no Windows via **WSL** ou **Git Bash**.

## Uso

```bash
kaju programa.kaju          # executa um arquivo (.kaju ou .kj)
kaju                        # abre o REPL interativo
kaju explique K016          # explica um código de erro em detalhe
kaju teste testes/          # roda as funções 'teste*' de um arquivo ou pasta
kaju --versao               # mostra a versão instalada
kaju --ajuda                # lista os comandos disponíveis
```

No REPL, digite código e pressione Enter; blocos com `{ }` pedem mais linhas; as setas ↑/↓ navegam no histórico e Ctrl+D sai.

## Documentação

- **[O Livro do kaju](docs/livro/src/SUMMARY.md):** tutorial completo, do zero ao avançado.
- **[Especificação da linguagem](ESPECIFICACAO.md):** referência normativa da sintaxe e da semântica.
- **[Exemplos](exemplos/):** programas prontos para rodar.
- **[Direções futuras](ROADMAP.md):** para onde o kaju pode crescer.

## Estrutura do código

```
src/
├── main.rs         CLI, REPL e comando 'explique'
├── token.rs        tokens e Span (posição no código)
├── lexer.rs        fonte -> tokens
├── ast.rs          árvore sintática (Expr, Cmd)
├── parser.rs       tokens -> AST (descida recursiva)
├── valor.rs        valores em runtime
├── ambiente.rs     escopos aninhados (closures)
├── interpreter.rs  percorre a AST e executa
├── metodos.rs      métodos das coleções (.mapeie, .ordene, ...)
├── embutidos.rs    biblioteca padrão (funções globais)
├── explicacoes.rs  explicações dos erros (kaju explique)
├── fontes.rs       textos-fonte carregados, para o erro mostrar o arquivo certo
├── pilha.rs        pilha de execução e seu limite
├── saida.rs        escrita na saída padrão
└── erros.rs        diagnósticos ricos em português
```

## Suporte a editor

A extensão de VS Code em [`editores/vscode-kaju`](editores/vscode-kaju) traz realce de sintaxe, snippets, ícone de arquivo e configuração da linguagem. Para o Linux, [`editores/linux`](editores/linux) registra o tipo MIME e o ícone dos arquivos no gerenciador de arquivos.

## Marca

A logo, em todas as versões, tamanhos e fundos, está na pasta [`logo/`](logo).

## Contribuindo

Contribuições são bem-vindas. Veja o [guia de contribuição](CONTRIBUTING.md) e o [código de conduta](CODE_OF_CONDUCT.md). O histórico de mudanças fica no [CHANGELOG](CHANGELOG.md).

## Licença

[MIT](LICENSE) © 2026 Julio Barbosa e Kauan Turcato. Uso, modificação e distribuição livres, inclusive comercial, mantendo o aviso de copyright.

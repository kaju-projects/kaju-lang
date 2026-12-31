# Direções futuras do kaju

O kaju 1.1 já é uma linguagem completa: tipos, funções e closures, orientação a objetos, exceções, módulos, coleções com métodos, testes embutidos (`afirme` e `kaju teste`) e diagnósticos ricos em português.

Este documento descreve **para onde o kaju pode crescer**. Não é um cronograma nem uma promessa de datas — é a direção. As ideias estão agrupadas por tema, aproximadamente em ordem de interesse. Contribuições e discussões são bem-vindas (veja o [guia de contribuição](CONTRIBUTING.md)).

## Prioridades

Resultado de uma revisão feita em dezembro de 2026, em que a linguagem foi usada para escrever programas pequenos de verdade: linha de comando, CSV, HTTP, arquivos, jogo e datas. A pergunta era o que ainda impede alguém de resolver um problema real com o kaju.

### 1. Conversar com o sistema

Hoje um programa não recebe argumentos, não lista uma pasta nem chama outro programa. É o que mais limita o uso.

- Argumentos da linha de comando, variáveis de ambiente e encerrar com código de saída.
- Pastas e caminhos: listar, criar, renomear e apagar.
- Fim da entrada em `leia` e `pergunte`: hoje devolvem `""`, o que não se distingue de uma linha vazia e pode prender um laço.

### 2. Erros que acompanham programas maiores

- Mostrar o arquivo certo quando o erro acontece dentro de um módulo importado.
- Pilha de chamadas, para saber como o programa chegou ao erro.
- `kaju verificar`: encontrar nomes inexistentes e número errado de argumentos sem executar.

### 3. Desempenho e memória

- Concatenar texto num laço é quadrático: 200 mil vezes levam 7,6 s, contra 0,02 s no Python.
- `fib(30)` leva cerca de dez vezes o tempo do Python. Resolver as variáveis em posições, antes de executar, é a mudança com maior efeito.
- Funções criadas dentro de funções não liberam a memória ao sair, por causa do ciclo entre o escopo e a função.

### 4. Biblioteca para o dia a dia

Módulos padrão de HTTP, CSV, expressões regulares, datas e processos, importados quando necessários, para não encher o escopo global.

### 5. Chegar a mais gente

- Instalação em um comando, Homebrew e winget.
- Experimentar no navegador, com WebAssembly. O interpretador já compila para esse alvo sem o REPL.
- Extensão publicada no Marketplace e no Open VSX, e o Livro publicado como site.

### Decisões antes de crescer

Ficam mais caras de mudar a cada versão, por isso vêm antes de sintaxe nova:

- Fim de linha encerra a instrução? Hoje uma linha que começa com `(`, `[` ou `-` continua a anterior.
- Palavras curtas como `e`, `de` e `base` podem ser reservadas só onde fazem sentido?
- Métodos como `ordene` mudam a lista e devolvem `nulo`. Continuam assim ou devolvem a lista?
- O que um módulo exporta? Hoje tudo, e quem importa pode alterar.
- O que pode mudar de comportamento dentro da série 1.x?

## Linguagem

- **Sintaxe curta para funções anônimas** — uma forma enxuta de escrever funções passadas a `.mapeie`, `.filtre` e `.reduza`, além da forma completa `funcao(x) { ... }`.
- **Padrões para objetos e registros**: o `escolha` já desestrutura listas e dicionários; falta desestruturar objetos e registros.
- **Contratos entre classes** — uma forma de declarar que classes diferentes compartilham a mesma interface, complementando a herança.
- **Iteração preguiçosa** — sequências que produzem valores sob demanda, para trabalhar com fluxos grandes sem materializar tudo em memória.

## Biblioteca padrão

- Ampliar os módulos de texto, matemática, data/hora e coleções conforme as necessidades reais aparecem.
- Mais utilidades de entrada e saída e de manipulação de arquivos.

## Ferramentas

- **`kaju formatar`** — um formatador oficial que reescreve o código num estilo canônico (preservando comentários), para acabar com discussões de estilo.
- **Servidor de linguagem (LSP)** — autocompletar, ir para a definição e erros em tempo real nos editores, além do realce de sintaxe que já existe.
- **Depurador** — inspecionar variáveis e acompanhar a execução passo a passo.

## Alcance e distribuição

- **Experimente no navegador** — compilar o interpretador para WebAssembly e oferecer um ambiente onde qualquer pessoa roda kaju sem instalar nada.
- **Mais plataformas nos binários prontos** — cobrir também Linux ARM (`aarch64`), além dos alvos atuais.

## Desempenho

- **Máquina virtual de bytecode** — hoje o kaju interpreta a árvore sintática diretamente. Compilar para bytecode e executar numa VM (nos moldes do *Crafting Interpreters*) daria um salto de desempenho, mantendo a mesma linguagem e a mesma biblioteca.

---

Tem uma ideia que não está aqui? Abra uma *issue* para conversarmos.

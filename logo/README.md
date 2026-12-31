# Logo do kaju

A marca do kaju em todas as versões. O caju tem três placas de cor no mesmo corte inclinado das letras, e o "j" do nome é um caju inteiro: a folha é o pingo, o fruto é a haste e a castanha é a perna.

| Pasta | O que é | Fundo branco | Fundo preto |
| --- | --- | :---: | :---: |
| [`simbolo/`](simbolo) | Só o caju | <img src="simbolo/fundo-branco/kaju-simbolo-fundo-branco-colorida.svg" height="96" alt="Símbolo em fundo branco"> | <img src="simbolo/fundo-preto/kaju-simbolo-fundo-preto-colorida.svg" height="96" alt="Símbolo em fundo preto"> |
| [`escrita/`](escrita) | Só o nome | <img src="escrita/fundo-branco/kaju-escrita-fundo-branco-colorida.svg" height="96" alt="Escrita em fundo branco"> | <img src="escrita/fundo-preto/kaju-escrita-fundo-preto-colorida.svg" height="96" alt="Escrita em fundo preto"> |
| [`horizontal/`](horizontal) | Caju e nome lado a lado | <img src="horizontal/fundo-branco/kaju-horizontal-fundo-branco-colorida.svg" height="96" alt="Horizontal em fundo branco"> | <img src="horizontal/fundo-preto/kaju-horizontal-fundo-preto-colorida.svg" height="96" alt="Horizontal em fundo preto"> |
| [`empilhada/`](empilhada) | Caju em cima do nome | <img src="empilhada/fundo-branco/kaju-empilhada-fundo-branco-colorida.svg" height="96" alt="Empilhada em fundo branco"> | <img src="empilhada/fundo-preto/kaju-empilhada-fundo-preto-colorida.svg" height="96" alt="Empilhada em fundo preto"> |
| [`icone/`](icone) | Caju mais gordo, para tamanhos pequenos | <img src="icone/fundo-branco/kaju-icone-fundo-branco-colorida.svg" height="96" alt="Ícone em fundo branco"> | <img src="icone/fundo-preto/kaju-icone-fundo-preto-colorida.svg" height="96" alt="Ícone em fundo preto"> |

## Como achar o arquivo

Cada pasta tem `fundo-branco/`, `fundo-preto/` e `transparente/`. O SVG fica na própria pasta e os PNGs, em `png/`, com a largura em pixels no fim do nome:

```
kaju-<peça>-<fundo>-<estilo>.svg
kaju-<peça>-<fundo>-<estilo>-<largura>.png
```

| Fundo | Estilos |
| --- | --- |
| `fundo-branco` | `colorida` e `preta` |
| `fundo-preto` | `colorida` e `branca` |
| `transparente` | `colorida` (para pôr sobre cor clara), `colorida-para-fundo-escuro`, `preta` e `branca` |

| Peça | Larguras dos PNGs |
| --- | --- |
| `simbolo` | 64, 128, 256, 512, 1024 e 2048 |
| `escrita` e `horizontal` | 160, 320, 640, 1280 e 2560 |
| `empilhada` | 128, 256, 512, 1024 e 2048 |
| `icone` | 16, 24, 32, 48, 64, 128, 180, 192, 256, 512 e 1024 |

## Qual usar

- **Site, README, documento:** `horizontal`. Em tela que muda de tema, use as duas versões coloridas de `transparente`.
- **Favicon, ícone de arquivo, qualquer coisa com menos de 48 px:** `icone`.
- **Foto de perfil:** `github/`, que tem o fundo inteiro pintado e aceita corte redondo ou quadrado.
- **Impressão em uma cor, carimbo, bordado:** `preta` ou `branca`.

Deixe em volta da logo um espaço livre do tamanho da folha. Não estique, não troque as cores e não ponha a versão colorida sobre um fundo que brigue com o amarelo e o laranja.

## Cores

| Peça | Fundo claro | Fundo escuro |
| --- | --- | --- |
| Placa de cima | `#FDB813` | `#FFC730` |
| Placa do meio | `#F5821F` | `#FB8B24` |
| Placa de baixo | `#E8452B` | `#F0523A` |
| Folha | `#3F9142` | `#63B75A` |
| Castanha | `#7A3E1D` | `#C27A45` |
| Nome | `#3A1D0E` | `#FFF6E1` |

## Refazer os arquivos

Tudo sai do `gerar.py`. Para mudar o desenho, altere o script e rode de novo, em vez de editar os arquivos:

```bash
pip install fonttools skia-pathops   # e o comando rsvg-convert (pacote librsvg)
python3 logo/gerar.py
```

A mesma pasta existe em `kaju-lang` e em `kaju-site`. A de `kaju-lang` é a original: mude nela e copie para a outra. A logo anterior está em `antiga/`.

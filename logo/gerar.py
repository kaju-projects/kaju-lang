"""Gera a pasta logo/ do Kaju: todas as versões da marca, em SVG e PNG.

Uso: python3 logo/gerar.py                      refaz todas as versões
     python3 logo/gerar.py --site arquivo.js    exporta as peças para o kaju-site
Precisa de fonttools e skia-pathops (pip) e do comando rsvg-convert.

O nome é desenhado aqui, sem fonte, com as peças do caju: o pingo do "j" é a
folha e a perna do "j" é a castanha. Cor chapada, sem degradê nem máscara.

Saída, ao lado deste arquivo: simbolo/, escrita/, horizontal/, empilhada/ e
icone/, cada uma com fundo-branco/, fundo-preto/ e transparente/ (o SVG na pasta
e os PNGs em png/), e github/, com a foto de perfil. Estas seis pastas são
apagadas e refeitas a cada execução.
"""
import json, math, os, shutil, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
import pathops
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.svgLib.path import parse_path

AQUI = os.path.dirname(os.path.abspath(__file__))

# ---------------------------------------------------------------- cores
def paleta(amarelo, laranja, vermelho, folha, castanha, texto):
    return dict(amarelo=amarelo, laranja=laranja, vermelho=vermelho,
                folha=folha, castanha=castanha, texto=texto)

COR = paleta("#FDB813", "#F5821F", "#E8452B", "#3F9142", "#7A3E1D", "#3A1D0E")
ESCURO = paleta("#FFC730", "#FB8B24", "#F0523A", "#63B75A", "#C27A45", "#FFF6E1")
PRETA = paleta(*["#111111"] * 6)
BRANCA = paleta(*["#FFFFFF"] * 6)

# pasta do fundo -> (cor do fundo, {estilo: cores da logo})
FUNDOS = {
    "fundo-branco": ("#FFFFFF", {"colorida": COR, "preta": PRETA}),
    "fundo-preto": ("#000000", {"colorida": ESCURO, "branca": BRANCA}),
    "transparente": (None, {"colorida": COR, "colorida-para-fundo-escuro": ESCURO,
                            "preta": PRETA, "branca": BRANCA}),
}

# ---------------------------------------------------------------- geometria
def numero(v):
    return f"{v:.2f}".rstrip("0").rstrip(".")

def arredondado(pts, raios):
    """Polígono com cantos em arco tangente."""
    segs, q = [], len(pts)
    for i in range(q):
        p0, p1, p2, r = pts[i - 1], pts[i], pts[(i + 1) % q], raios[i]
        l1, l2 = math.dist(p0, p1), math.dist(p2, p1)
        u1 = ((p0[0] - p1[0]) / l1, (p0[1] - p1[1]) / l1)
        u2 = ((p2[0] - p1[0]) / l2, (p2[1] - p1[1]) / l2)
        ang = math.acos(max(-1, min(1, u1[0] * u2[0] + u1[1] * u2[1])))
        t = r / math.tan(ang / 2)
        segs.append(((p1[0] + u1[0] * t, p1[1] + u1[1] * t),
                     (p1[0] + u2[0] * t, p1[1] + u2[1] * t),
                     r, 0 if u1[0] * u2[1] - u1[1] * u2[0] > 0 else 1))
    d = f"M{segs[0][1][0]:.3f},{segs[0][1][1]:.3f}"
    for i in range(1, q + 1):
        a, b, r, s = segs[i % q]
        d += f" L{a[0]:.3f},{a[1]:.3f}"
        if r:
            d += f" A{r:.3f},{r:.3f} 0 0 {s} {b[0]:.3f},{b[1]:.3f}"
    return d + " Z"

def curva(d):
    p = pathops.Path()
    parse_path(d, p.getPen())
    return p

def forma(pts, raios=None):
    raios = raios if isinstance(raios, list) else [raios or 0] * len(pts)
    return curva(arredondado(pts, raios))

def retangulo(x0, y0, x1, y1, raios=0):
    return forma([(x0, y0), (x1, y0), (x1, y1), (x0, y1)], raios)

def _op(a, b, qual):
    return pathops.op(a, b, qual, fix_winding=True)

def menos(a, b): return _op(a, b, pathops.PathOp.DIFFERENCE)
def comum(a, b): return _op(a, b, pathops.PathOp.INTERSECTION)
def uniao(a, b): return _op(a, b, pathops.PathOp.UNION)

def mover(f, dx=0, dy=0, e=1, ey=None):
    p = pathops.Path()
    f.draw(TransformPen(p.getPen(), (e, 0, 0, e if ey is None else ey, dx, dy)))
    return p

def girar(f, graus, cx=0, cy=0):
    a = math.radians(graus); c, s = math.cos(a), math.sin(a)
    p = pathops.Path()
    f.draw(TransformPen(p.getPen(), (c, s, -s, c, cx - c * cx + s * cy, cy - s * cx - c * cy)))
    return p

def engordar(f, g):
    p = pathops.Path(f)
    p.stroke(2 * g, pathops.LineCap.ROUND_CAP, pathops.LineJoin.ROUND_JOIN, 10)
    p.convertConicsToQuads()  # o SVG não tem cônicas
    return uniao(p, f)

def caminho(f, escala=1, x=0, y=0):
    p = SVGPathPen(None, ntos=numero)
    f.draw(TransformPen(p, (escala, 0, 0, escala, x, y)))
    return p.getCommands()

# ---------------------------------------------------------------- peças do caju
def castanha():
    """A castanha, na medida da perna do "j": encaixa numa haste de 32 em x=0..32,
    y=0, e curva para a esquerda."""
    return curva("M0,0 L32,0 C35,8 37,16 37,25 C37,52 15,72 -16,72 "
                 "C-42,72 -59,59 -59,41 C-59,27 -49,18 -36,18 "
                 "C-26,18 -21,23 -13,21 C-4,18 0,10 0,0 Z")

def folha():
    """A folha: dois arcos, da base (0,0) à ponta (52,-30)."""
    return curva("M0,0 C-1,-22 18,-40 52,-34 C48,-8 26,8 0,0 Z")

def fruto():
    """O corpo do caju: ombro redondo, base larga, cintura suave."""
    return curva("M128,30 C166,30 184,48 190,78 C195,103 210,116 210,146 "
                 "C210,178 186,194 154,194 L102,194 C70,194 46,178 46,146 "
                 "C46,116 61,103 66,78 C72,48 90,30 128,30 Z")

def faixa(y0, y1, corte=0.5):
    """Faixa inclinada como as placas do Galley; y medido no centro (x=128)."""
    y = lambda b, x: b + (x - 128) * corte
    return forma([(-50, y(y0, -50)), (306, y(y0, 306)), (306, y(y1, 306)), (-50, y(y1, -50))])

# ---------------------------------------------------------------- símbolos: [(papel, forma)]
def simbolo_caju():
    """O caju em três placas de cor, com a castanha e a folha presa no topo."""
    f = mover(fruto(), 0, 12)
    return [("castanha", mover(castanha(), 122, 190, 1.22)),
            ("vermelho", comum(f, faixa(150, 500))),
            ("laranja", comum(f, faixa(94, 150))),
            ("amarelo", comum(f, faixa(-200, 94))),
            ("folha", mover(folha(), 122, 62, 1.72))]

def simbolo_icone():
    """O corte para tamanho pequeno: as mesmas peças, mais gordas, para a folha e a
    castanha continuarem visíveis em 16 px."""
    f = mover(fruto(), 128 - 128 * 1.18, 16, 1.18, 1)
    return [("castanha", mover(castanha(), 126, 192, 1.62)),
            ("vermelho", comum(f, faixa(156, 500))),
            ("laranja", comum(f, faixa(94, 156))),
            ("amarelo", comum(f, faixa(-200, 94))),
            ("folha", mover(folha(), 116, 74, 2.35))]

def ajustar(pecas, uma_cor, vao=7):
    """Com cores, cada peça passa um pouco por baixo da seguinte, para não abrir um
    fio claro na emenda. Em uma cor, abre um vão: não há tom que as separe."""
    saida = []
    for i, (papel, f) in enumerate(pecas):
        for _, seguinte in pecas[i + 1:]:
            f = menos(f, engordar(seguinte, vao)) if uma_cor else uniao(f, comum(engordar(f, 1.5), seguinte))
        saida.append((papel, f))
    return saida

# ---------------------------------------------------------------- nome
class Letreiro:
    """"Kaju" desenhado com as peças do símbolo: a folha é o pingo do "j" e a
    castanha é a perna. Os cortes têm a inclinação das placas do fruto.

    Para ajustar a escrita, mude os números e rode o script.
    """
    def __init__(self,
                 grossura=32,   # largura das hastes verticais
                 barra=25,      # altura dos traços horizontais
                 minuscula=112, # altura de a, j, u
                 maiuscula=154, # altura do K
                 redondo=44,    # raio das curvas grandes
                 canto=8,       # raio dos cantos pequenos
                 corte=0.5,     # inclinação dos cortes
                 espaco=1.0):   # espaço entre as letras (1 = normal)
        s, h, X, C, R, r = grossura, barra, minuscula, maiuscula, redondo, canto
        w, m = 112, (X - 3 * h) / 2
        # K: haste com o corte das placas, braço reto e perna em curva
        W, meio = 118, -C * 0.45
        haste = forma([(0, -C), (s + 2, -C + (s + 2) * corte), (s + 2, 0), (0, 0)], [r + 2, r, r, r])
        braco = forma([(s - 6, meio - 7), (W - 42, -C), (W, -C), (s - 6, meio + 42)], [0, r, r + 2, 0])
        perna = forma([(20, meio - 15), (58, meio - 15), (W + 5, 0), (W - 37, 0)], [0, 0, r + 2, r])
        K = uniao(uniao(haste, comum(braco, retangulo(s - 6, -C, W + 9, 0))), perna)
        # "a": o do Galley, com a boca no corte das placas
        olho = [(s, -X + h), (w - s, -X + h), (w - s, -X + h + m), (s, -X + h + m)]
        y1, y2 = -X + 2 * h + m, -h
        boca = [(s, y1), (w + 12, y1), (w + 12, y2 + corte * 38), (w - 26, y2), (s, y2)]
        gira = lambda ps: [(w - x, -X - y) for x, y in ps]
        q = min(r, m / 2 - 0.5) - 1
        a = menos(retangulo(0, -X, w, 0, [r + 2, R, r, R - 6]), forma(gira(olho), [q] * 4))
        a = menos(a, forma(gira(boca), [q, 0, 0, 2, q]))
        # j: haste curta, folha no lugar do pingo, castanha na perna
        j = forma([(0, -X), (s, -X), (s, 0), (0, 0)], [r + 2, r, 0, 0])
        pingo = mover(folha(), 2, -X - 12, 0.92)
        # u: base redonda e haste direita reta
        u = menos(retangulo(0, -X, w, 0, [r + 2, r, r, R]), retangulo(s, -X - 10, w - s, -h - 1, [0, 0, 20, 24]))
        letras = [("K", "texto", K, W + 4, 0), ("a", "texto", a, w, 3), ("j", "laranja", j, s, 14), ("u", "texto", u, w, 14)]
        self.pecas, x = [], 0
        for nome, papel, f, larg, vao in letras:
            x += vao * espaco
            if nome == "j":
                jx = x
            self.pecas.append((nome, papel, f, x))
            x += larg
        self.pecas.append(("castanha", "castanha", castanha(), jx))
        self.pecas.append(("folha", "folha", pingo, jx))
        self.larg, self.cap, self.alto, self.baixo = x, C, C + 6, 72

    def medidas(self, altura):
        return tuple(v * altura / self.cap for v in (self.larg, self.alto, self.baixo))

    def svg(self, x, base, altura, c):
        e, pecas = altura / self.cap, self.pecas
        if c["laranja"] == c["castanha"]:  # em uma cor, haste e castanha são uma peça só
            j, perna = pecas[2], pecas[4]
            pecas = [*pecas[:2], ("j", "texto", uniao(j[2], perna[2]), j[3]), pecas[3], pecas[5]]
        return "".join(f'<path id="{k}" fill="{c[papel]}" d="{caminho(f, e, x + gx * e, base)}"/>'
                       for k, papel, f, gx in pecas)

NOME = Letreiro()

# ---------------------------------------------------------------- montagem
class Simbolo:
    def __init__(self, pecas, vao=7):
        """vao: a abertura entre as peças na versão de uma cor."""
        self.colorida, self.uma_cor = ajustar(pecas, False), ajustar(pecas, True, vao)

    def caixa(self):
        b = [f.bounds for _, f in self.colorida]
        return min(q[0] for q in b), min(q[1] for q in b), max(q[2] for q in b), max(q[3] for q in b)

    def svg(self, c, x, y, altura):
        """O símbolo com o canto de cima à esquerda em (x, y)."""
        x0, y0, _, y1 = self.caixa()
        e = altura / (y1 - y0)
        pecas = self.uma_cor if c["folha"] == c["texto"] else self.colorida
        return "".join(f'<path fill="{c[p]}" d="{caminho(f, e, x - e * x0, y - e * y0)}"/>' for p, f in pecas)

    def largura(self, altura):
        x0, y0, x1, y1 = self.caixa()
        return altura * (x1 - x0) / (y1 - y0)

CAJU, CAJU_ICONE = Simbolo(simbolo_caju()), Simbolo(simbolo_icone(), 12)

def uma_cor(c):
    """Ao lado do símbolo o nome vai em uma cor só, para não repetir as cores dele."""
    return dict.fromkeys(c, c["texto"])

# Cada peça devolve (desenho, largura, altura), já encostada nas bordas: quem põe a
# folga em volta é `moldura`, para todas as versões terem a mesma.
def simbolo(c):
    return CAJU.svg(c, 0, 0, 240), CAJU.largura(240), 240

def escrita(c):
    w, sobe, desce = NOME.medidas(154)
    return NOME.svg(0, sobe, 154, c), w, sobe + desce

def horizontal(c):
    s, (w, _, _) = CAJU.largura(240), NOME.medidas(136)
    return CAJU.svg(c, 0, 0, 240) + NOME.svg(s + 34, 174, 136, uma_cor(c)), s + 34 + w, 240

def empilhada(c):
    s, (w, sobe, desce) = CAJU.largura(240), NOME.medidas(104)
    W = max(w, s)
    return (CAJU.svg(c, (W - s) / 2, 0, 240) + NOME.svg((W - w) / 2, 240 + 26 + sobe, 104, uma_cor(c)),
            W, 240 + 26 + sobe + desce)

def moldura(peca, fundo, quadrada, folga):
    """Centraliza o desenho na área final e pinta o fundo."""
    corpo, w, h = peca
    W, H = w + 2 * folga, h + 2 * folga
    if quadrada:
        W = H = max(W, H)
    W, H = math.ceil(W), math.ceil(H)
    chao = f'<rect width="{W}" height="{H}" fill="{fundo}"/>' if fundo else ""
    return f'{chao}<g transform="translate({numero((W - w) / 2)} {numero((H - h) / 2)})">{corpo}</g>', W, H

def icone(c, fundo):
    """Com fundo, uma placa de cantos redondos, como ícone de aplicativo."""
    if not fundo:
        return moldura((CAJU_ICONE.svg(c, 0, 0, 252), CAJU_ICONE.largura(252), 252), None, True, 2)
    a = 206
    x = (256 - CAJU_ICONE.largura(a)) / 2
    return f'<rect width="256" height="256" rx="58" fill="{fundo}"/>' + CAJU_ICONE.svg(c, x, 25, a), 256, 256

# peça -> (montagem, larguras dos PNGs)
PECAS = {
    "simbolo": (lambda c, f: moldura(simbolo(c), f, True, 40 if f else 8), (64, 128, 256, 512, 1024, 2048)),
    "escrita": (lambda c, f: moldura(escrita(c), f, False, 56 if f else 8), (160, 320, 640, 1280, 2560)),
    "horizontal": (lambda c, f: moldura(horizontal(c), f, False, 56 if f else 8), (160, 320, 640, 1280, 2560)),
    "empilhada": (lambda c, f: moldura(empilhada(c), f, True, 48 if f else 8), (128, 256, 512, 1024, 2048)),
    "icone": (icone, (16, 24, 32, 48, 64, 128, 180, 192, 256, 512, 1024)),
}

# ---------------------------------------------------------------- foto de perfil
def perfil(com_nome):
    """Quadrado todo pintado, para foto de perfil: aceita corte redondo ou de cantos
    redondos. Campo amarelo com um sol claro atrás, para a placa amarela aparecer."""
    corpo = '<rect width="512" height="512" fill="#FDB813"/><circle cx="256" cy="256" r="212" fill="#FFE59C"/>'
    if com_nome:
        a, (w, sobe, _) = 218, NOME.medidas(96)
        return (corpo + CAJU_ICONE.svg(COR, 256 - CAJU_ICONE.largura(a) / 2, 74, a)
                + NOME.svg(256 - w / 2, 316 + sobe, 96, uma_cor(COR))), 512, 512
    a = 318
    return corpo + CAJU_ICONE.svg(COR, 256 - CAJU_ICONE.largura(a) / 2, 96, a), 512, 512

# ---------------------------------------------------------------- arquivos
def svg(peca):
    corpo, w, h = peca
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"'
            f' role="img" aria-label="Kaju"><title>Kaju</title>{corpo}</svg>\n')

def png(origem, destino, largura, fundo=None):
    # `-b`: sem ele, a altura quebrada deixa a última linha meio transparente
    cor = ["-b", fundo] if fundo else []
    subprocess.run(["rsvg-convert", "-w", str(largura), *cor, origem, "-o", destino], check=True)

def main():
    tarefas = []
    for peca, (montar, larguras) in PECAS.items():
        shutil.rmtree(f"{AQUI}/{peca}", ignore_errors=True)
        for pasta, (fundo, estilos) in FUNDOS.items():
            os.makedirs(f"{AQUI}/{peca}/{pasta}/png")
            for estilo, cores in estilos.items():
                nome = f"kaju-{peca}-{pasta}-{estilo}"
                origem = f"{AQUI}/{peca}/{pasta}/{nome}.svg"
                with open(origem, "w", encoding="utf-8") as f:
                    f.write(svg(montar(cores, fundo)))
                # a placa do ícone tem cantos redondos: fora dela continua transparente
                pinta = None if peca == "icone" else fundo
                tarefas += [(origem, f"{AQUI}/{peca}/{pasta}/png/{nome}-{n}.png", n, pinta) for n in larguras]
    shutil.rmtree(f"{AQUI}/github", ignore_errors=True)
    os.makedirs(f"{AQUI}/github")
    for nome, com_nome in (("kaju-perfil", False), ("kaju-perfil-com-nome", True)):
        origem = f"{AQUI}/github/{nome}.svg"
        with open(origem, "w", encoding="utf-8") as f:
            f.write(svg(perfil(com_nome)))
        tarefas += [(origem, f"{AQUI}/github/{nome}-{n}.png", n, "#FDB813") for n in (500, 1024)]
    with ThreadPoolExecutor(os.cpu_count()) as fila:
        list(fila.map(lambda t: png(*t), tarefas))
    print(f"{len(tarefas)} PNGs em {len(PECAS) + 1} pastas")

def exportar_site(destino):
    """As peças em curvas, com o papel de cada cor, para o site pintar com CSS."""
    x0, y0, x1, y1 = CAJU.caixa()
    simbolo = dict(caixa=[round(v, 1) for v in (x0, y0, x1 - x0, y1 - y0)], partes=[[p, caminho(f)] for p, f in CAJU.colorida])
    letras = [[k, papel, caminho(f, 1, gx, NOME.alto)] for k, papel, f, gx in NOME.pecas]
    alto = min(mover(f, 0, NOME.alto).bounds[1] for _, _, f, _ in NOME.pecas)
    escrita = dict(largura=round(NOME.larg, 1), topo=round(alto, 1), base=NOME.alto, fim=NOME.alto + NOME.baixo, partes=letras)
    with open(destino, "w", encoding="utf-8") as f:
        f.write("// Gerado por logo/gerar.py --site. Não edite à mão.\n"
                "// partes: [papel da cor, caminho] no símbolo; [letra, papel, caminho] na escrita.\n"
                f"export const SIMBOLO = {json.dumps(simbolo)}\nexport const ESCRITA = {json.dumps(escrita)}\n")

if __name__ == "__main__":
    if sys.argv[1:2] == ["--site"]:
        exportar_site(sys.argv[2])
    else:
        main()

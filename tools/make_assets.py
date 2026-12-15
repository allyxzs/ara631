#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) com PIL.

Cena: caixa registradora antiga — corpo escuro, visor com o líquido,
teclas redondas coloridas por meio e bobina de papel saindo pelo topo
com os matches (a bobina cresce nos quadros do GIF). Valores reais da
demo do agente (5 conciliados, líquido R$ 1.590,18).
"""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
L, A = 820, 460
FUNDO = (230, 220, 196)
METAL = (46, 42, 34)
LATAO = (176, 141, 79)
PAPEL = (255, 253, 244)
TINTA = (51, 48, 42)
VERDE = (46, 125, 107)
VERMELHO = (181, 83, 60)
OURO = (201, 147, 43)

LINHAS = [
    ("P1001 <- R1 pix", "R$ 250,00", VERDE),
    ("P1002 <- R2 cartao", "R$ 484,95", VERDE),
    ("P1003 <- R3 boleto", "R$ 176,51", VERDE),
    ("P1004 <- R4 pix", "R$ 320,00", VERDE),
    ("P1005 <- R5 cartao", "R$ 87,21", VERDE),
    ("R6 valor divergente", "-R$ 10,00", VERMELHO),
    ("P1006 pendente", "---", (138, 106, 29)),
]


def fonte(tamanho, negrito=False):
    nomes = ["DejaVuSerif-Bold.ttf" if negrito else "DejaVuSerif.ttf",
             "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf",
             "DejaVuSansMono-Bold.ttf" if negrito else "DejaVuSansMono.ttf"]
    for nome in nomes:
        for pasta in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
            caminho = pasta + nome
            if os.path.exists(caminho):
                return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def cena(linhas_visiveis, tecla_acesa):
    img = Image.new("RGB", (L, A), FUNDO)
    dr = ImageDraw.Draw(img)
    for y in range(0, A, 56):                      # parede de azulejos
        dr.line([(0, y), (L, y)], fill=(222, 208, 178), width=2)
    dr.rectangle([0, 404, L, A], fill=(122, 90, 51))   # balcão de madeira
    dr.line([(0, 404), (L, 404)], fill=(90, 64, 34), width=4)

    # bobina de papel saindo pelo topo, à direita
    px0, px1, py0 = 540, 782, 66
    altura = 58 + 24 * linhas_visiveis + 44
    dr.rounded_rectangle([px0 + 14, py0 - 26, px1 - 14, py0 + 8], 16,
                         fill=PAPEL, outline=(179, 163, 126), width=2)
    dr.rectangle([px0, py0, px1, py0 + altura], fill=PAPEL,
                 outline=(179, 163, 126), width=2)
    dr.text(((px0 + px1) // 2, py0 + 20), "*** CONCILIADO ***",
            font=fonte(14, True), fill=TINTA, anchor="mm")
    ly = py0 + 48
    for texto, valor, cor in LINHAS[:linhas_visiveis]:
        dr.text((px0 + 14, ly), texto, font=fonte(13), fill=TINTA)
        dr.text((px1 - 14, ly), valor, font=fonte(13, True), fill=cor,
                anchor="ra")
        ly += 24
    dr.line([(px0 + 14, ly + 4), (px1 - 14, ly + 4)], fill=TINTA, width=2)
    dr.text((px0 + 14, ly + 14), "LIQUIDO", font=fonte(14, True), fill=TINTA)
    dr.text((px1 - 14, ly + 14), "R$ 1.590,18", font=fonte(14, True),
            fill=TINTA, anchor="ra")

    # corpo da registradora
    dr.rounded_rectangle([56, 150, 500, 410], 26, fill=METAL,
                         outline=(28, 25, 18), width=5)
    dr.text((278, 176), "R E G I S T R A D O R A   A R A", font=fonte(15, True),
            fill=(232, 207, 154), anchor="mm")
    dr.line([(86, 192), (470, 192)], fill=LATAO, width=2)
    dr.rounded_rectangle([120, 204, 436, 256], 8, fill=(28, 16, 6),
                         outline=LATAO, width=4)
    dr.text((278, 216), "LIQUIDO DO PERIODO", font=fonte(11), fill=(201, 171, 124),
            anchor="mm")
    dr.text((278, 240), "R$ 1.590,18", font=fonte(27, True), fill=(255, 217, 138),
            anchor="mm")
    teclas = [("pix", VERDE), ("cartao", VERMELHO), ("boleto", OURO),
              ("todos", (217, 201, 163))]
    for i, (nome, cor) in enumerate(teclas):
        cx, cy, r = 128 + i * 100, 306, 40
        if i == tecla_acesa:
            dr.ellipse([cx - r - 6, cy - r - 6, cx + r + 6, cy + r + 6],
                       outline=(255, 217, 138), width=4)
        dr.ellipse([cx - r, cy - r, cx + r, cy + r], fill=cor,
                   outline=(28, 25, 18), width=3)
        dr.ellipse([cx - r + 10, cy - r + 8, cx - 4, cy - 14],
                   fill=(255, 255, 255))
        dr.text((cx, cy + 4), nome, font=fonte(14, True),
                fill=(255, 255, 255) if i < 3 else TINTA, anchor="mm")
    dr.rounded_rectangle([86, 362, 470, 398], 8, fill=(38, 34, 26),
                         outline=(28, 25, 18), width=3)
    dr.arc([228, 362, 328, 398], 0, 180, fill=LATAO, width=5)

    dr.text((26, 24), "ARA 631 — Ponte de Pagamentos", font=fonte(28, True),
            fill=(61, 44, 18))
    dr.text((26, 60), "Pix, cartões e boletos reconciliados no balcão",
            font=fonte(16), fill=(106, 90, 61))
    dr.text((26, 428), "simulação local · 127.0.0.1:6310 · nada sai da máquina",
            font=fonte(14), fill=(247, 239, 218))
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(7, 3).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(2 + i // 2, i % 4) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=140, loop=0)
    print("print.png e demo.gif gerados (820x460, 12 quadros)")


if __name__ == "__main__":
    main()

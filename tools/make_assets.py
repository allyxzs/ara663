#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) com PIL.

Cena: calendário de parede destacável — folha grande do dia (5, segunda)
pendurada por espiral sobre a folha do dia 6, picote, pilha de folhas já
destacadas e recado com os 2 conflitos da demo. No GIF a folha do dia 5
é destacada e cai, revelando o dia 6.
"""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
L, A = 820, 460


def fonte(tamanho, negrito=False):
    nomes = ["DejaVuSerif-Bold.ttf" if negrito else "DejaVuSerif.ttf",
             "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"]
    for nome in nomes:
        caminho = "/usr/share/fonts/truetype/dejavu/" + nome
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def folha(dia, semana, pautas):
    """Uma folha da folhinha (300x380) como imagem própria."""
    img = Image.new("RGBA", (300, 348), (255, 253, 242, 255))
    dr = ImageDraw.Draw(img)
    dr.rectangle([0, 0, 299, 347], outline=(216, 201, 163), width=2)
    # espiral
    for i in range(8):
        x = 24 + i * 36
        dr.arc([x - 8, 2, x + 8, 30], 0, 180, fill=(125, 116, 102), width=4)
    # faixa vermelha de folhinha
    dr.rectangle([0, 34, 300, 78], fill=(166, 58, 46))
    dr.text((150, 42), "CALENDÁRIO EDITORIAL", font=fonte(14, True),
            fill=(253, 243, 223), anchor="ma")
    dr.text((150, 60), "blog · instagram · newsletter · youtube",
            font=fonte(11), fill=(253, 243, 223), anchor="ma")
    dr.text((150, 80), str(dia), font=fonte(104, True), fill=(38, 34, 28),
            anchor="ma")
    dr.text((150, 194), semana, font=fonte(24, True), fill=(39, 75, 115),
            anchor="ma")
    dr.text((150, 226), "janeiro de 2026", font=fonte(13),
            fill=(111, 99, 80), anchor="ma")
    # picote com tesoura
    for x in range(14, 286, 12):
        dr.line([(x, 250), (x + 6, 250)], fill=(196, 178, 138), width=3)
    dr.text((266, 236), "✂", font=ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 16), fill=(166, 58, 46))
    y = 264
    for hora, titulo, cor in pautas:
        dr.text((18, y), hora, font=fonte(13, True), fill=(166, 58, 46))
        dr.text((66, y), titulo, font=fonte(14), fill=(43, 38, 32))
        dr.ellipse([272, y + 2, 284, y + 14], fill=cor)
        y += 26
    if not pautas:
        dr.text((150, y), "folha em branco…", font=fonte(15),
                fill=(151, 135, 106), anchor="ma")
    return img


DIA5 = folha(5, "segunda-feira", [
    ("09:00", "Guia de calendários vivos", (181, 83, 60)),
    ("18:00", "Foto da folha do dia", (201, 111, 46)),
    ("19:00", "Shorts (encaixe sugerido)", (58, 110, 165)),
])
DIA6 = folha(6, "terça-feira", [
    ("07:30", "Edição 42: o calendário vivo", (46, 125, 107)),
])


def cena(t):
    """t em 0..1: a folha do dia 5 destaca e cai, revelando o dia 6."""
    img = Image.new("RGB", (L, A), (231, 220, 195))
    dr = ImageDraw.Draw(img)
    for x in range(0, L, 64):  # papel de parede listrado
        dr.line([(x, 0), (x, A)], fill=(224, 210, 178), width=2)
    dr.text((26, 18), "ARA 663 — Calendário Editorial Automático",
            font=fonte(25, True), fill=(43, 38, 32))
    dr.text((26, 52), "cadência por canal · conflitos · lacunas · encaixes",
            font=fonte(15), fill=(111, 99, 80))

    # pilha de folhas já destacadas (à direita, tortas)
    for i, dia in enumerate((2, 3, 4)):
        mini = folha(dia, "", []).resize((104, 132))
        mini = mini.rotate((i - 1) * 6, expand=True, resample=Image.BICUBIC)
        img.paste(mini, (560 + i * 62, 96 + (i % 2) * 22), mini)
    dr.text((560, 252), "folhas destacadas", font=fonte(14),
            fill=(111, 99, 80))

    # recado preso com alfinete
    dr.rectangle([548, 286, 792, 404], fill=(255, 248, 217),
                 outline=(227, 210, 154), width=2)
    dr.ellipse([660, 276, 676, 292], fill=(166, 58, 46))
    dr.text((564, 298), "recado da demo:", font=fonte(15, True),
            fill=(43, 38, 32))
    dr.text((564, 324), "2 conflitos · 3 lacunas", font=fonte(15),
            fill=(166, 58, 46))
    dr.text((564, 348), "5 sem data encaixadas", font=fonte(15),
            fill=(43, 38, 32))
    dr.text((564, 376), "exporta ICS e CSV", font=fonte(15),
            fill=(111, 99, 80))

    # prego + folha de baixo (dia 6) + folha do dia 5 caindo
    dr.ellipse([238, 66, 254, 82], fill=(138, 106, 47),
               outline=(90, 70, 30), width=2)
    img.paste(DIA6, (96, 80), DIA6)
    angulo = -14 * t
    caindo = DIA5.rotate(angulo, expand=True, resample=Image.BICUBIC)
    dx = int(120 * t)
    dy = int(150 * t * t)
    img.paste(caindo, (96 + dx - (caindo.width - 300) // 2,
                       80 + dy - (caindo.height - 348) // 2), caindo)
    dr.text((26, 428), "127.0.0.1:6630 · nada sai da máquina",
            font=fonte(14), fill=(111, 99, 80))
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(0.0).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(i / 11) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=150, loop=0)
    print("print.png e demo.gif gerados (820x460, 12 quadros)")


if __name__ == "__main__":
    main()

"""Gera logo.svg, print.png e demo.gif (PIL): prensa tipográfica."""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
ARQUIVOS = ["README.md", "assets/logo.txt", "src/main.rs", "src/pedidos.rs"]


def fonte(tam):
    for caminho in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
                    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tam)
    return ImageFont.load_default()


def cena(revelados=4, carimbo=True):
    img = Image.new("RGB", (1200, 750), (46, 33, 24))
    d = ImageDraw.Draw(img)
    d.text((48, 36), "ARA 747 · Build Reprodutível", font=fonte(40), fill=(240, 228, 204))
    d.text((48, 90), "mesmo código, mesmo binário — cópias idênticas da prensa",
           font=fonte(22), fill=(201, 180, 143))
    # estrutura de madeira da prensa
    d.rectangle([90, 170, 1110, 206], fill=(107, 74, 43))
    d.rectangle([90, 620, 1110, 656], fill=(107, 74, 43))
    d.rectangle([90, 170, 126, 656], fill=(90, 61, 35))
    d.rectangle([1074, 170, 1110, 656], fill=(90, 61, 35))
    d.ellipse([548, 118, 652, 222], outline=(166, 124, 82), width=14)  # rosca
    d.rectangle([592, 200, 608, 262], fill=(166, 124, 82))
    for i, rotulo in enumerate(("BUILD A", "BUILD B")):
        x = 190 + i * 470
        d.rectangle([x, 262, x + 350, 600], fill=(245, 238, 218))
        d.text((x + 118, 288), rotulo, font=fonte(24), fill=(51, 48, 42))
        for j, nome in enumerate(ARQUIVOS[:revelados]):
            d.text((x + 34, 344 + j * 44), f"{nome}", font=fonte(19), fill=(90, 83, 68))
            d.text((x + 250, 344 + j * 44), "≡ igual", font=fonte(18), fill=(46, 110, 60))
        if carimbo:
            d.rounded_rectangle([x + 40, 528, x + 310, 578], radius=6,
                                outline=(138, 47, 35), width=4)
            d.text((x + 62, 540), "hash idêntico ✓", font=fonte(22), fill=(138, 47, 35))
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena().save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(revelados=i, carimbo=False) for i in range(5)] + [cena()] * 3
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=600, loop=0)
    logo = ('<svg xmlns="http://www.w3.org/2000/svg" width="180" height="90" '
            'viewBox="0 0 180 90"><rect width="180" height="90" rx="14" fill="#2e2118"/>'
            '<rect x="24" y="14" width="132" height="10" fill="#6b4a2b"/>'
            '<circle cx="90" cy="14" r="11" fill="none" stroke="#a67c52" stroke-width="5"/>'
            '<rect x="38" y="30" width="44" height="38" fill="#f5eeda"/>'
            '<rect x="98" y="30" width="44" height="38" fill="#f5eeda"/>'
            '<text x="60" y="54" font-family="monospace" font-size="16" fill="#8a2f23" '
            'text-anchor="middle">≡</text>'
            '<text x="120" y="54" font-family="monospace" font-size="16" fill="#8a2f23" '
            'text-anchor="middle">≡</text>'
            '<text x="90" y="84" font-family="monospace" font-size="13" fill="#f0e4cc" '
            'text-anchor="middle">ARA 747</text></svg>\n')
    with open(os.path.join(RAIZ, "assets", "logo.svg"), "w", encoding="utf-8") as f:
        f.write(logo)
    print("assets gerados: logo.svg print.png demo.gif")


if __name__ == "__main__":
    main()

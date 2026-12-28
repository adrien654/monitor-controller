"""Dessine l'icône demandée par Windows, un petit écran : appli/icone.png et appli/icone.ico.     (pip install pillow)"""
from pathlib import Path
from PIL import Image, ImageDraw

N = 1024
im = Image.new("RGBA", (N, N), (0, 0, 0, 0))
d = ImageDraw.Draw(im)
d.rounded_rectangle([40, 176, 984, 848], 130, fill=(43, 55, 89, 255))
d.rounded_rectangle([112, 248, 912, 776], 70, fill=(7, 8, 11, 255))
d.rounded_rectangle([192, 328, 832, 424], 30, fill=(255, 210, 63, 255))
for i, h in enumerate((110, 190, 140, 230)): d.rounded_rectangle([192 + i * 170, 706 - h, 322 + i * 170, 706], 26, fill=(70, 170, 255, 255))
ici = Path(__file__).resolve().parent.parent / "appli"
im.resize((256, 256), Image.LANCZOS).save(ici / "icone.png")
im.save(ici / "icone.ico", sizes=[(n, n) for n in (16, 24, 32, 48, 64, 128, 256)])

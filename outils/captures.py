"""Image de la documentation : quelques pages, dessinées par la simulation. Usage : captures.py simulation.exe docs/pages.png ; en anglais avec FANAL_EN=1     (pip install pillow)"""
import subprocess, sys, tempfile
from pathlib import Path
from PIL import Image

# (rang de la page, instant en ms) ; les rangs 100 et plus sont décrits dans simulation.cpp
VUES = [(100, 3500), (7, 3000), (6, 3000), (8, 3000), (0, 5000), (11, 5000), (104, 2500), (1, 3000), (101, 1700), (102, 4000), (103, 4000), (9, 5000)]

def dalle(o):
    im = Image.new("RGB", (128, 64))
    im.putdata([((255, 214, 40) if y < 16 else (70, 170, 255)) if o[y // 8 * 128 + x] >> (y % 8) & 1 else (7, 8, 11) for y in range(64) for x in range(128)])
    return im.resize((384, 192), Image.NEAREST)

planche = Image.new("RGB", (3 * 404 + 20, 4 * 212 + 20), (29, 32, 39))
with tempfile.TemporaryDirectory() as d:
    brut = Path(d) / "images.raw"
    for i, (rang, t) in enumerate(VUES):
        subprocess.run([sys.argv[1], "--page", str(rang), str(max(t + 80, 6000)), str(brut)], check=True)
        o = brut.read_bytes()[t // 40 * 1024:][:1024]
        planche.paste(dalle(o), (i % 3 * 404 + 20, i // 3 * 212 + 20))
planche.save(sys.argv[2])

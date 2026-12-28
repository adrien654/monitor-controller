"""Convertit le logo officiel de GitHub (github.com/primer/octicons, mark-github-24) en points : carte/src/github.h. Sans autre retouche.     (pip install pillow)"""
import re
from pathlib import Path
from PIL import Image, ImageDraw

TRACE = "M10.226 17.284c-2.965-.36-5.054-2.493-5.054-5.256 0-1.123.404-2.336 1.078-3.144-.292-.741-.247-2.314.09-2.965.898-.112 2.111.36 2.83 1.01.853-.269 1.752-.404 2.853-.404 1.1 0 1.999.135 2.807.382.696-.629 1.932-1.1 2.83-.988.315.606.36 2.179.067 2.942.72.854 1.101 2 1.101 3.167 0 2.763-2.089 4.852-5.098 5.234.763.494 1.28 1.572 1.28 2.807v2.336c0 .674.561 1.056 1.235.786 4.066-1.55 7.255-5.615 7.255-10.646C23.5 6.188 18.334 1 11.978 1 5.62 1 .5 6.188.5 12.545c0 4.986 3.167 9.12 7.435 10.669.606.225 1.19-.18 1.19-.786V20.63a2.9 2.9 0 0 1-1.078.224c-1.483 0-2.359-.808-2.987-2.313-.247-.607-.517-.966-1.034-1.033-.27-.023-.359-.135-.359-.27 0-.27.45-.471.898-.471.652 0 1.213.404 1.797 1.235.45.651.921.943 1.483.943.561 0 .92-.202 1.437-.719.382-.381.674-.718.944-.943"
COTE, FIN = 40, 16                                  # points de côté ; finesse du calcul

points, x, y = [], 0.0, 0.0
for c, suite in re.findall(r"([A-Za-z])([^A-Za-z]*)", TRACE):
    v = [float(n) for n in re.findall(r"-?(?:\d+\.?\d*|\.\d+)", suite)]
    rel = c.islower()
    if c == "M": x, y = v; points.append((x, y))
    elif c in "Vv": y = v[0] + (y if rel else 0); points.append((x, y))
    elif c == "a": x, y = x + v[5], y + v[6]; points.append((x, y))   # un seul arc, d'un point : une droite suffit
    elif c in "Cc":
        for i in range(0, len(v), 6):
            ox, oy = (x, y) if rel else (0, 0)
            p = [(x, y)] + [(ox + v[i + k], oy + v[i + k + 1]) for k in (0, 2, 4)]
            for n in range(1, 25):
                t = n / 24; q = ((1 - t) ** 3, 3 * t * (1 - t) ** 2, 3 * t * t * (1 - t), t ** 3)
                points.append((sum(a * b[0] for a, b in zip(q, p)), sum(a * b[1] for a, b in zip(q, p))))
            x, y = p[3]
    else: raise SystemExit(f"commande inattendue : {c}")

e = COTE * FIN / 23                                 # le logo va de 0,5 à 23,5
im = Image.new("L", (COTE * FIN, COTE * FIN), 0)
ImageDraw.Draw(im).polygon([((a - 0.5) * e, (b - 0.75) * e) for a, b in points], fill=255)
im = im.resize((COTE, COTE), Image.BOX)
octets = [sum((im.getpixel((i * 8 + k, j)) > 127) << k for k in range(8)) for j in range(COTE) for i in range(COTE // 8)]
lignes = "\n".join("  " + ",".join(f"0x{o:02X}" for o in octets[i:i + 20]) + "," for i in range(0, len(octets), 20))
(Path(__file__).resolve().parent.parent / "carte/src/github.h").write_text(
    "// Logo de GitHub, marque de GitHub, Inc. : il signale que ces pages viennent de GitHub. À montrer entier, sans le modifier.\n"
    f"// Fait par outils/logo_github.py. {COTE} x {COTE} points, bit 0 à gauche.\n#pragma once\n#include <stdint.h>\n\nstatic const uint8_t LOGO_GITHUB[{len(octets)}] = {{\n{lignes}\n}};\n", encoding="utf8", newline="\n")

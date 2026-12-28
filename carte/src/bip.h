// Bip, le petit robot : une tête-écran, une antenne et deux roues.
#pragma once
#include "dessin.h"

// (x, y) : coin haut gauche ; 36 de large, 44 de haut.
// yeux : 0 ouverts, 1 fermés, 2 joyeux ; bras : 1 gauche levé, 2 droit levé, 3 les deux ; roule : angle des roues.
static void bip(int x, int y, int yeux, int regard, int bras, uint32_t roule) {
  const int tx = x + 3;
  // Antenne
  rectangle(tx + 14, y + 3, 1, 5, true);
  rectangle(tx + 13, y, 3, 3, true);
  // Tête arrondie, visière sombre
  rectangle(tx + 2, y + 8, 25, 18, true); rectangle(tx, y + 10, 29, 14, true);
  rectangle(tx + 4, y + 11, 21, 12, false); rectangle(tx + 3, y + 12, 23, 10, false);
  for (int c = 0; c < 2; c++) {
    const int ox = tx + 8 + c * 10 + regard;
    if (yeux == 1) rectangle(ox - 1, y + 17, 5, 1, true);
    else if (yeux == 2) { rectangle(ox, y + 15, 3, 1, true); rectangle(ox - 1, y + 16, 1, 2, true); rectangle(ox + 3, y + 16, 1, 2, true); }
    else rectangle(ox, y + 14, 3, 6, true);
  }
  // Corps, avec un voyant
  rectangle(tx + 12, y + 26, 5, 2, true);
  rectangle(tx + 5, y + 28, 19, 10, true);
  rectangle(tx + 9, y + 31, 11, 1, false); rectangle(tx + 9, y + 34, 7, 1, false);
  // Bras articulés
  for (int c = 0; c < 2; c++) {
    const int s = c ? 1 : -1, ex = c ? tx + 25 : tx + 3;
    if (bras & (c + 1)) { rectangle(ex, y + 28, 1, 3, true); rectangle(ex + s, y + 24, 1, 5, true); rectangle(ex + s * 3 - 1, y + 20, 3, 4, true); }
    else { rectangle(ex, y + 29, 1, 4, true); rectangle(ex + s, y + 32, 1, 3, true); rectangle(ex + s * 2 - 1, y + 35, 3, 3, true); }
  }
  // Roues à rayon
  for (int c = 0; c < 2; c++) {
    const int rx = tx + 9 + c * 11, ry = y + 41;
    for (int j = -3; j <= 3; j++) for (int i = -3; i <= 3; i++) if (i * i + j * j <= 11) point(rx + i, ry + j, true);
    static const int8_t RAYON[4][2] = {{1, 0}, {1, 1}, {0, 1}, {-1, 1}};
    const int8_t *q = RAYON[roule / 60 % 4];
    point(rx, ry, false); point(rx + q[0], ry + q[1], false); point(rx - q[0], ry - q[1], false);
  }
}

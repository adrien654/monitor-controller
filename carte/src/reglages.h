// Réglages modifiables depuis l'appli, enregistrés dans la carte. Chaque valeur reçue est ramenée dans ses limites.
#pragma once
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

struct Reglages {
  static const int NB_PAGES = 12;
  // Ordre : compteur, projet, historique, objectif, version, message, températures, charge, mémoire, visites, image, étoiles
  uint8_t allume = 1;
  uint8_t luminosite = 0x60;
  uint8_t retourne = 0;                            // écran monté à l'envers
  uint8_t fete = 1, paliers = 1;
  uint8_t intervalle = 5;                          // minutes entre deux lectures de GitHub
  uint8_t active[NB_PAGES] = {1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1};
  uint8_t secondes[NB_PAGES] = {14, 9, 10, 7, 7, 10, 10, 12, 8, 10, 12, 9};
  uint32_t objectif = 0;                           // 0 : prochain palier automatique
  static const int MAX_DEPOTS = 5;
  char depots[MAX_DEPOTS][101] = {};               // projets GitHub suivis, « proprietaire/projet », les vides à la fin
  uint8_t langue = 1;                              // 0 français, 1 anglais ; l'appli envoie la sienne
  // Dalle : 0 SSD1306 128x64, 1 SH1106 128x64, 2 SSD1306 128x32, 3 SSD1309 128x64
  uint8_t modele = 0;
  uint8_t couleur = 0;                             // 0 jaune et bleu, 1 bleu, 2 blanc, 3 jaune, 4 vert
  char titre[21] = "";
  char texte[61] = "";
  uint8_t alerte = 1;                              // prévenir quand le processeur ou la carte graphique chauffe trop
  uint8_t seuil = 88;                              // en °C
  uint8_t rythme = 4;                              // une page du projet toutes les 4 séries de performances ; 0 : jamais
  // Passage d'une page à l'autre : 0 mélange, 1 blocs, 2 rideau, 3 losange, 4 balayage, 5 points, 6 aucun.
  static const int TRANSITIONS = 7;
  uint8_t transition = 0;
  uint8_t reflets = 1, vagues = 1, poussieres = 1; // petites animations
  uint16_t passage = 450;                          // durée d'une transition, en ms
  uint8_t claude = 1;                              // Bip, quand un assistant (Claude, Codex) a fini ou attend une réponse
  uint8_t travail = 1;                             // et quand il travaille : 0 jamais, 1 par moments, 2 en continu

  // Une valeur « nom=valeur ». Un nom inconnu est ignoré.
  void appliquer(char *mot) {
    char *v = strchr(mot, '=');
    if (!v) return;
    *v++ = 0;
    const long n = strtol(v, nullptr, 10);
    if (!strcmp(mot, "allume")) allume = n != 0;
    else if (!strcmp(mot, "lum")) luminosite = borner(n, 1, 255);
    else if (!strcmp(mot, "sens")) retourne = n != 0;
    else if (!strcmp(mot, "fete")) fete = n != 0;
    else if (!strcmp(mot, "paliers")) paliers = n != 0;
    else if (!strcmp(mot, "alerte")) alerte = n != 0;
    else if (!strcmp(mot, "seuil")) seuil = borner(n, 50, 110);
    else if (!strcmp(mot, "rythme")) rythme = borner(n, 0, 20);
    else if (!strcmp(mot, "trans")) transition = borner(n, 0, TRANSITIONS - 1);
    else if (!strcmp(mot, "passage")) passage = borner(n, 150, 1500);
    else if (!strcmp(mot, "reflets")) reflets = n != 0;
    else if (!strcmp(mot, "vagues")) vagues = n != 0;
    else if (!strcmp(mot, "poussieres")) poussieres = n != 0;
    else if (!strcmp(mot, "claude")) claude = n != 0;
    else if (!strcmp(mot, "travail")) travail = borner(n, 0, 2);
    else if (!strcmp(mot, "inter")) intervalle = borner(n, 3, 60);
    else if (!strcmp(mot, "objectif")) objectif = borner(n, 0, 100000000);
    else if (!strcmp(mot, "modele")) modele = borner(n, 0, 3);
    else if (!strcmp(mot, "couleur")) couleur = borner(n, 0, 4);
    else if (!strcmp(mot, "depot")) lireDepots(v);
    else if (!strcmp(mot, "langue")) langue = borner(n, 0, 1);
    else if (!strcmp(mot, "titre")) lireTexte(v, titre, sizeof titre);
    else if (!strcmp(mot, "texte")) lireTexte(v, texte, sizeof texte);
    else if (mot[0] == 'p' && mot[1] >= '0' && mot[1] <= '9') {
      const int i = atoi(mot + 1);
      const char *d = strchr(v, ',');
      if (i >= NB_PAGES) return;
      active[i] = n != 0;
      if (d) secondes[i] = borner(strtol(d + 1, nullptr, 10), 3, 120);
    }
  }

  int ecrire(char *s, size_t taille) const {
    int l = snprintf(s, taille, "allume=%d lum=%d sens=%d fete=%d paliers=%d inter=%d objectif=%lu alerte=%d seuil=%d rythme=%d trans=%d passage=%d reflets=%d vagues=%d poussieres=%d claude=%d travail=%d modele=%d couleur=%d langue=%d depot=", allume, luminosite, retourne,
                     fete, paliers, intervalle, (unsigned long)objectif, alerte, seuil, rythme,
                     transition, passage, reflets, vagues, poussieres, claude, travail, modele, couleur, langue);
    for (int i = 0; i < nbDepots(); i++) l += snprintf(s + l, taille - l, "%s%s", i ? "," : "", depots[i]);
    for (int i = 0; i < NB_PAGES; i++) l += snprintf(s + l, taille - l, " p%d=%d,%d", i, active[i], secondes[i]);
    l += snprintf(s + l, taille - l, " titre=");
    l += enHexa(titre, s + l, taille - l);
    l += snprintf(s + l, taille - l, " texte=");
    l += enHexa(texte, s + l, taille - l);
    return l;
  }

  // Les textes voyagent en hexadécimal : espaces et lettres accentuées passent sans risque.
  static int enHexa(const char *de, char *vers, size_t taille) {
    int l = 0;
    vers[0] = 0;
    for (; *de && l + 2 < (int)taille; de++) l += snprintf(vers + l, taille - l, "%02x", (uint8_t)*de);
    return l;
  }

  static bool lireTexte(const char *hexa, char *vers, size_t taille) {
    size_t n = 0;
    for (; hexa[0] && hexa[1]; hexa += 2) {
      const int a = chiffre(hexa[0]), b = chiffre(hexa[1]);
      if (a < 0 || b < 0 || a * 16 + b < 32 || n + 1 >= taille) { vers[n] = 0; return false; }
      vers[n++] = (char)(a * 16 + b);
    }
    vers[n] = 0;
    return !hexa[0];
  }

  // Suite de « nom=valeur » séparés par des espaces : la forme échangée avec l'appli, et enregistrée dans la carte.
  // Un réglage ajouté plus tard prend simplement sa valeur d'origine.
  void appliquerTout(char *s) {
    while (s) {
      char *suite = strchr(s, ' ');
      if (suite) *suite++ = 0;
      appliquer(s);
      s = suite;
    }
  }

  int nbDepots() const { int n = 0; while (n < MAX_DEPOTS && depots[n][0]) n++; return n; }

  // Projets séparés par des virgules. Un nom incorrect ou en double est écarté.
  void lireDepots(char *v) {
    char neufs[MAX_DEPOTS][101] = {};
    int n = 0;
    while (v && n < MAX_DEPOTS) {
      char *suite = strchr(v, ',');
      if (suite) *suite++ = 0;
      bool bon = *v && depotValable(v);
      for (int i = 0; i < n; i++) if (!strcmp(neufs[i], v)) bon = false;
      if (bon) strcpy(neufs[n++], v);
      v = suite;
    }
    memcpy(depots, neufs, sizeof depots);
  }

  // « proprietaire/projet », avec les seuls signes que GitHub accepte : ce texte entre dans une adresse.
  static bool depotValable(const char *s) {
    int barres = 0;
    size_t n = strlen(s);
    if (!n) return true;
    if (n > 100 || s[0] == '/' || s[n - 1] == '/') return false;
    for (; *s; s++) {
      if (*s == '/') barres++;
      else if (!((*s >= 'a' && *s <= 'z') || (*s >= 'A' && *s <= 'Z') || (*s >= '0' && *s <= '9') || *s == '-' || *s == '_' || *s == '.')) return false;
    }
    return barres == 1;
  }

  int hauteur() const { return modele == 2 ? 32 : 64; }
  bool bicolore() const { return couleur == 0 && modele != 2; }

 private:
  static long borner(long n, long min, long max) { return n < min ? min : n > max ? max : n; }
  static int chiffre(char c) { return c >= '0' && c <= '9' ? c - '0' : c >= 'a' && c <= 'f' ? c - 'a' + 10 : -1; }
};

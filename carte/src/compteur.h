// Lit la réponse de GitHub (300 Ko environ) au fil de l'eau, sans la garder en mémoire.
#pragma once
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

// Ce que l'écran affiche. Les versions vont de la plus récente à la plus ancienne.
struct Bilan {
  static const int MAX = 8;
  struct Version { char nom[12]; uint32_t nombre; };
  uint32_t total;                                  // fichiers téléchargés, toutes versions
  uint32_t nb;                                     // versions remplies ci-dessous
  Version versions[MAX];
  uint32_t etoiles;
};

class Compteur {
 public:
  Bilan bilan = {};
  int versions = 0;                                // versions présentes dans la page en cours

  void nouvellePage() {
    versions = 0; niveau = 0; dansChaine = echappe = enNombre = fini = invalide = false;
    longueur = 0; cle[0] = nom[0] = 0;
  }

  // Vrai seulement si la réponse est une liste JSON reçue jusqu'au bout.
  bool complet() const { return fini && !invalide; }

  void octet(char c) {
    if (dansChaine) {
      if (echappe) { echappe = false; ajouter('?'); }
      else if (c == '\\') echappe = true;
      else if (c == '"') { dansChaine = false; mot[longueur] = 0; }
      else ajouter(c);
      return;
    }
    if (enNombre) {
      if (c >= '0' && c <= '9') { ajouter(c); return; }
      enNombre = false; mot[longueur] = 0;
      if (!strcmp(cle, "download_count")) compter(strtoul(mot, nullptr, 10));
      cle[0] = 0; longueur = 0;
    }
    switch (c) {
      case '"': dansChaine = true; longueur = 0; break;
      case ':': copier(cle, mot, sizeof cle); longueur = 0; mot[0] = 0; break;
      case '[': case '{':
        if (niveau == 0 && c != '[') invalide = true;
        if (++niveau == 2 && c == '{') versions++;
        cle[0] = 0;
        break;
      case ',': valeur(); break;
      case ']': case '}':
        valeur();
        if (--niveau == 0) fini = true;
        break;
      default:
        if (c >= '0' && c <= '9' && cle[0]) { enNombre = true; longueur = 0; ajouter(c); }
    }
  }

 private:
  char mot[96], cle[24], nom[96];
  int longueur = 0, niveau = 0, rang = -1;
  bool dansChaine = false, echappe = false, enNombre = false, fini = false, invalide = false;

  void ajouter(char c) { if (longueur < (int)sizeof mot - 1) mot[longueur++] = c; }

  static void copier(char *vers, const char *de, size_t taille) {
    strncpy(vers, de, taille - 1); vers[taille - 1] = 0;
  }

  void valeur() {
    if (!strcmp(cle, "name")) copier(nom, mot, sizeof nom);
    if (!strcmp(cle, "tag_name")) {
      rang++;
      if (rang < Bilan::MAX) {
        copier(bilan.versions[rang].nom, mot, sizeof bilan.versions[rang].nom);
        bilan.nb = rang + 1;
      }
    }
    cle[0] = 0;
  }

  static bool finitPar(const char *s, const char *fin) {
    size_t a = strlen(s), b = strlen(fin);
    return a >= b && !strcmp(s + a - b, fin);
  }

  // Empreintes, signatures et fichiers lus par les mises à jour automatiques : ce ne sont pas des téléchargements.
  void compter(uint32_t n) {
    for (const char *f : {".json", ".sig", ".asc", ".sha256", ".sha512", ".md5", ".txt", ".yml", ".yaml", ".blockmap", ".minisig"})
      if (finitPar(nom, f)) return;
    bilan.total += n;
    if (rang >= 0 && rang < Bilan::MAX) bilan.versions[rang].nombre += n;
  }
};

// Cherche « "stargazers_count": nombre » dans la fiche du projet. Le premier est le bon.
class ChercheEtoiles {
 public:
  bool trouve = false;
  uint32_t nombre = 0;
  void octet(char c) {
    static const char CLE[] = "\"stargazers_count\":";
    if (trouve) return;
    if (!CLE[rang]) {
      if (c >= '0' && c <= '9') { nombre = nombre * 10 + (c - '0'); chiffres = true; }
      else if (chiffres) trouve = true;
      else if (c != ' ') rang = 0;
    } else if (c == CLE[rang]) rang++;
    else rang = c == '"';
  }
 private:
  int rang = 0;
  bool chiffres = false;
};

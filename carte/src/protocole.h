// Dialogue avec l'appli, par l'USB. Une ligne de texte par message, terminée par une somme de contrôle :
//   appli -> carte   @LC COMMANDE arguments *somme
//   carte -> appli   #LC REPONSE arguments *somme
// Aucune commande ne renvoie le mot de passe ni la clé du Wi-Fi.
#pragma once
#include "reglages.h"
#include "scenes.h"

class Protocole {
 public:
  static const int NUMERO = 10;

  Protocole(Reglages &r, Scenes &s) : reglages(r), scenes(s) {}
  virtual ~Protocole() {}

  void octet(char c) {
    if (c == '\n') {
      if (longueur < (int)sizeof ligne) { ligne[longueur] = 0; traiter(); }
      longueur = 0;
    } else if (longueur < (int)sizeof ligne) ligne[longueur++] = c;   // trop longue : ignorée jusqu'à la fin
  }

 protected:
  Reglages &reglages;
  Scenes &scenes;

  virtual void envoyer(const char *s, size_t n) = 0;
  virtual void appliquer() = 0;                                      // réglages modifiés
  virtual void etat(char *s, size_t taille) = 0;
  virtual const char *wifi(const char *nom, const char *passe) = 0;  // nul si tout va bien
  virtual void actualiser() = 0;
  virtual void visites(const Visites &v) = 0;
  virtual void redemarrer() = 0;
  virtual void image128(const uint8_t *i) = 0;                       // nul : l'oublier
  virtual void logo40(int q, const uint8_t *l) = 0;                  // nul : l'oublier
  // Mise à jour du programme de la carte. Nul si tout va bien.
  virtual const char *majDebut(uint32_t taille, const char *sha256) = 0;
  virtual const char *majMorceau(uint32_t position, const uint8_t *o, int n) = 0;
  virtual const char *majFin() = 0;

 private:
  char ligne[1400], sortie[1700];
  int longueur = 0;

  static unsigned somme(const char *s, int n) {
    unsigned v = 0;
    for (int i = 0; i < n; i++) v = (v * 31 + (uint8_t)s[i]) & 0xFFFF;
    return v;
  }

  void repondre(int n) {
    n += snprintf(sortie + n, sizeof sortie - n, " *%04x\n", somme(sortie, n));
    envoyer(sortie, n);
  }
  void repondre(const char *s) { repondre(snprintf(sortie, sizeof sortie - 8, "#LC %s", s)); }

  void traiter() {
    if (longueur && ligne[longueur - 1] == '\r') ligne[--longueur] = 0;
    if (strncmp(ligne, "@LC ", 4) || longueur < 10 || strncmp(ligne + longueur - 6, " *", 2)) return;
    if (strtoul(ligne + longueur - 4, nullptr, 16) != somme(ligne, longueur - 6)) { repondre("ERREUR somme"); return; }
    ligne[longueur - 6] = 0;
    char *c = ligne + 4, *args = strchr(c, ' ');
    if (args) *args++ = 0; else args = c + strlen(c);

    if (!strcmp(c, "ETAT")) {
      int n = snprintf(sortie, sizeof sortie, "#LC ETAT proto=%d ", NUMERO);
      etat(sortie + n, sizeof sortie - n - 8);
      repondre((int)strlen(sortie));
    } else if (!strcmp(c, "LIRE")) envoyerReglages();
    else if (!strcmp(c, "REGLER")) {
      reglages.appliquerTout(args);
      appliquer();
      envoyerReglages();
    } else if (!strcmp(c, "DEFAUT")) { reglages = Reglages(); appliquer(); envoyerReglages(); }
    else if (!strcmp(c, "MESURES")) {              // état du PC, dans l'ordre de la structure Mesures
      Mesures m;
      int *const v[] = {&m.cpu, &m.gpu, &m.usageCpu, &m.usageGpu, &m.ram, &m.ramTotal, &m.vram, &m.vramTotal, &m.watts, &m.ventilo};
      for (int *x : v) {
        char *suite;
        const long n = strtol(args, &suite, 10);
        if (suite == args) break;
        *x = n < 0 || n > 100000 ? -1 : (int)n;
        args = suite;
      }
      scenes.mesurer(m);
      repondre("OK mesures");
    } else if (!strcmp(c, "VISITES")) {            // total, puis un nombre par jour ; -1 : plus rien à montrer
      Visites v = {};
      char *suite;
      const long total = strtol(args, &suite, 10);
      int n = 0;
      if (suite != args && total >= 0) {
        v.total = total;
        for (args = suite; n < Visites::JOURS; n++, args = suite) {
          const long j = strtol(args, &suite, 10);
          if (suite == args) break;
          v.jours[n] = j < 0 ? 0 : j > 65535 ? 65535 : j;
        }
        v.connu = n == Visites::JOURS;
      }
      if (!v.connu) v = Visites();
      visites(v);
      repondre("OK visites");
    } else if (!strcmp(c, "IMAGE")) envoyerImage();
    else if (!strcmp(c, "MONTRER")) { scenes.montrer(atoi(args)); repondre("OK montrer"); }
    else if (!strcmp(c, "IA")) {                     // assistant, puis 1 : a fini, 2 : attend, 3 : essai du travail
      int q = -1, n = 0;
      sscanf(args, "%d %d", &q, &n);
      scenes.ia(q, n);
      repondre("OK ia");
    } else if (!strcmp(c, "TRAVAIL")) {              // sessions en cours de chaque assistant, à rappeler
      int a = 0, b = 0;
      sscanf(args, "%d %d", &a, &b);
      scenes.travailler(a, b);
      repondre("OK travail");
    } else if (!strcmp(c, "LOGO")) {
      uint8_t l[200];
      char *d = strchr(args, ' ');
      const int q = atoi(args);
      if (!d || q < 0 || q >= Scenes::NB_IA) repondre("REFUSLOGO demande incorrecte");
      else if (!strcmp(d + 1, "OUBLIER")) { logo40(q, nullptr); repondre("OK logo"); }
      else if (octets(d + 1, l, sizeof l) != 200) repondre("REFUSLOGO icone incorrecte");
      else { logo40(q, l); repondre("OK logo"); }
    }
    else if (!strcmp(c, "PERSO")) {                  // assistant, puis OUBLIER, ou une pose et son image ; la dernière le fait entrer en scène
      static uint8_t recus[Scenes::NB_IA][Scenes::POSES * Scenes::TAILLE_POSE];
      char *d = strchr(args, ' '), *o = d ? strchr(d + 1, ' ') : nullptr;
      const int q = atoi(args), i = d ? atoi(d + 1) : -1;
      if (!d || q < 0 || q >= Scenes::NB_IA) repondre("REFUSPERSO demande incorrecte");
      else if (!strcmp(d + 1, "OUBLIER")) { scenes.poserPerso(q, nullptr); repondre("OK perso"); }
      else if (!o || i < 0 || i >= Scenes::POSES || octets(o + 1, recus[q] + i * Scenes::TAILLE_POSE, Scenes::TAILLE_POSE) != Scenes::TAILLE_POSE) repondre("REFUSPERSO image incorrecte");
      else { if (i == Scenes::POSES - 1) scenes.poserPerso(q, recus[q]); repondre("OK perso"); }
    }
    else if (!strcmp(c, "ETOILE")) { scenes.essayerEtoile(); repondre("OK etoile"); }
    else if (!strcmp(c, "PHOTO")) photo(args);                       // 16 morceaux de 128 octets, puis FIN ; ou OUBLIER
    else if (!strcmp(c, "MAJ")) {
      char *sha = strchr(args, ' ');
      if (sha) *sha++ = 0;
      suiteMaj(sha ? majDebut(strtoul(args, nullptr, 10), sha) : "demande incorrecte", 0);
    } else if (!strcmp(c, "MAJD")) {
      static uint8_t o[600];
      char *d = strchr(args, ' ');
      if (d) *d++ = 0;
      const uint32_t position = strtoul(args, nullptr, 10);
      const int n = d ? octets(d, o, sizeof o) : -1;
      suiteMaj(n > 0 ? majMorceau(position, o, n) : "morceau incorrect", position + (n > 0 ? n : 0));
    } else if (!strcmp(c, "MAJF")) {
      const char *refus = majFin();
      suiteMaj(refus, 0);
      if (!refus) redemarrer();
    }
    else if (!strcmp(c, "FETE")) { scenes.essayerFete(); repondre("OK fete"); }
    else if (!strcmp(c, "ACTUALISER")) { actualiser(); repondre("OK actualiser"); }
    else if (!strcmp(c, "REDEMARRER")) { repondre("OK redemarrer"); redemarrer(); }
    else if (!strcmp(c, "WIFI")) {
      char *p = strchr(args, ' ');
      char nom[33], passe[64];
      const char *refus = "nom ou mot de passe incorrect";
      if (p) {
        *p++ = 0;
        if (Reglages::lireTexte(args, nom, sizeof nom) && Reglages::lireTexte(p, passe, sizeof passe) && nom[0] && strlen(passe) >= 8)
          refus = wifi(nom, passe);
      }
      memset(passe, 0, sizeof passe);
      memset(ligne, 0, sizeof ligne);
      if (refus) { char s[80]; snprintf(s, sizeof s, "REFUS %s", refus); repondre(s); }
      else { repondre("OK wifi"); redemarrer(); }
    } else repondre("ERREUR commande");
  }

  void suiteMaj(const char *refus, uint32_t position) {
    char s[90];
    if (refus) snprintf(s, sizeof s, "REFUSMAJ %s", refus);
    else snprintf(s, sizeof s, "MAJ %lu", (unsigned long)position);
    repondre(s);
  }

  // Décode du base64 ; -1 si le texte est abîmé ou trop long.
  static int octets(const char *s, uint8_t *o, int taille) {
    int n = 0, bits = 0;
    uint32_t v = 0;
    for (; *s && *s != '='; s++) {
      const char c = *s;
      const int x = c >= 'A' && c <= 'Z' ? c - 'A' : c >= 'a' && c <= 'z' ? c - 'a' + 26 : c >= '0' && c <= '9' ? c - '0' + 52 : c == '+' ? 62 : c == '/' ? 63 : -1;
      if (x < 0) return -1;
      v = v << 6 | x; bits += 6;
      if (bits >= 8) { bits -= 8; if (n >= taille) return -1; o[n++] = v >> bits; }
    }
    return n;
  }

  void photo(char *args) {
    static uint8_t recue[2048];
    static uint16_t morceaux = 0;
    if (!strcmp(args, "OUBLIER")) { image128(nullptr); repondre("OK photo"); return; }
    if (!strcmp(args, "FIN")) {
      const bool ok = morceaux == 0xFFFF;
      morceaux = 0;
      if (ok) image128(recue);
      repondre(ok ? "OK photo" : "REFUSPHOTO image incomplete");
      return;
    }
    char *d = strchr(args, ' ');
    const int i = atoi(args);
    if (!d || i < 0 || i > 15 || octets(d + 1, recue + i * 128, 128) != 128) { repondre("REFUSPHOTO morceau incorrect"); return; }
    if (i == 0) morceaux = 0;
    morceaux |= 1 << i;
    repondre("OK morceau");
  }

  void envoyerReglages() {
    int n = snprintf(sortie, sizeof sortie, "#LC REGLAGES ");
    repondre(n + reglages.ecrire(sortie + n, sizeof sortie - n - 8));
  }

  void envoyerImage() {
    static const char B64[] = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    int n = snprintf(sortie, sizeof sortie, "#LC IMAGE ");
    // Dalle de 32 lignes : la partie visible est ramenée en haut, le reste est vide.
    const int b = scenes.haut / 8, d = scenes.haut % 8;
    const bool petit = reglages.hauteur() == 32;
    auto lu = [&](int i) -> uint32_t {
      if (i >= (petit ? 512 : 1024)) return 0;
      if (!petit) return image[i];
      return (image[i + b * 128] >> d | (d ? image[i + b * 128 + 128] << (8 - d) : 0)) & 255;
    };
    for (int i = 0; i < 1024; i += 3) {
      uint32_t v = lu(i) << 16 | lu(i + 1) << 8 | lu(i + 2);
      for (int k = 18; k >= 0; k -= 6) sortie[n++] = B64[v >> k & 63];
    }
    repondre(n);
  }
};

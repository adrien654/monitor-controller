// Dessiné pour une dalle bicolore : lignes 0 à 15 pour les titres, lignes 16 à 63 pour le reste.
// Les animations. Tout dépend seulement de l'heure donnée à dessiner(), en millisecondes.
#pragma once
#include <stdio.h>
#include <stdlib.h>
#include "compteur.h"
#include "dessin.h"
#include "reglages.h"
#include "bip.h"
#include "github.h"

#define TELECHARGEMENT "t\x7f" "l\x7f" "chargement"

static float borne(float v) { return v < 0 ? 0 : v > 1 ? 1 : v; }
static float ralentir(float p) { p = 1 - borne(p); return 1 - p * p * p; }

// Chute avec un petit rebond à l'arrivée.
static float rebond(float p) {
  p = borne(p);
  if (p < 0.7f) { p /= 0.7f; return p * p; }
  p = (p - 0.85f) / 0.15f;
  return 1 - 0.06f * (1 - p * p);
}

// ---------- Nombre à rouleaux ----------
static int nbChiffres(uint32_t n) { int c = 1; while (n >= 10) { n /= 10; c++; } return c; }

static void rouleaux(int cx, int y, float valeur, uint32_t cible) {
  int n = nbChiffres(cible);
  int taille = n <= 3 ? 4 : n == 4 ? 3 : n <= 6 ? 2 : 1, pas = 6 * taille, haut = 8 * taille;
  int x = cx + (n * pas - taille) / 2 - 5 * taille;
  uint32_t entier = (uint32_t)valeur, puissance = 1;
  float reste = valeur - entier;
  coupeHaut = y; coupeBas = y + 7 * taille;
  for (int p = 0; p < n; p++, x -= pas, puissance *= 10) {
    uint32_t v = entier / puissance;
    // Un chiffre ne tourne que si tous ceux à sa droite passent de 9 à 0.
    float f = entier % puissance == puissance - 1 ? reste : 0;
    int dy = (int)lroundf(f * haut);
    if (v || p == 0) lettre(x, y - dy, '0' + v % 10, taille);
    if (dy) lettre(x, y - dy + haut, '0' + (v + 1) % 10, taille);
  }
  coupeHaut = 0; coupeBas = HAUTEUR;
}

// Titre dans la bande jaune, en grand s'il tient.
static void titre(const char *s) {
  if (largeurTexte(s, 2) <= 122) texteCentre(63, 0, s, 2);        // 16 lignes tout juste, jambes comprises
  else texteCentre(63, 4, s);
}

// Prochain cap : 10, 25, 50, 100, 250, 500, 1000...
static uint32_t palier(uint32_t n) {
  for (uint32_t p = 10; p < 1000000000; p *= 10) {
    if (n < p) return p;
    if (n < p * 5 / 2) return p * 5 / 2;
    if (n < p * 5) return p * 5;
  }
  return n + 1;
}
static uint32_t palierAvant(uint32_t n) {
  uint32_t avant = 0;
  for (uint32_t p = 10; p <= n && p != avant; p = palier(p)) avant = p;
  return avant;
}

// Valeurs envoyées par le PC ; -1 : inconnue.
struct Mesures {
  int cpu = -1, gpu = -1;                          // °C
  int usageCpu = -1, usageGpu = -1;                // %
  int ram = -1, ramTotal = -1;                     // dixièmes de Go
  int vram = -1, vramTotal = -1;
  int watts = -1, ventilo = -1;                    // carte graphique : W et %
};

// Visiteurs du site, jour par jour, le dernier étant aujourd'hui.
struct Visites {
  static const int JOURS = 30;
  uint32_t connu;                                  // 0 : rien à montrer
  uint32_t total;
  uint16_t jours[JOURS];
};

// ---------- Enchaînement ----------
class Scenes {
 public:
  bool horsLigne = false;

  explicit Scenes(const Reglages &reglages) : r(reglages) {}

  // Demandes de l'appli : montrer une page tout de suite, ou jouer la fête sans rien compter.
  void montrer(int n) { if (n >= 0 && n < Reglages::NB_PAGES) demande = n + 1; }
  void mesurer(const Mesures &m) {
    mesures = m;
    for (int *v : {&mesures.cpu, &mesures.gpu}) if (*v < 0 || *v > 150) *v = -1;
    for (int *v : {&mesures.usageCpu, &mesures.usageGpu}) if (*v < 0 || *v > 100) *v = -1;
    if (mesures.cpu > maxCpu) maxCpu = mesures.cpu;
    if (mesures.gpu > maxGpu) maxGpu = mesures.gpu;
    // Un point de graphique par envoi, c'est-à-dire par seconde.
    memmove(courbes[0], courbes[0] + 1, sizeof courbes[0] - 1);
    memmove(courbes[1], courbes[1] + 1, sizeof courbes[1] - 1);
    courbes[0][POINTS - 1] = mesures.usageCpu < 0 ? 0 : mesures.usageCpu;
    courbes[1][POINTS - 1] = mesures.usageGpu < 0 ? 0 : mesures.usageGpu;
    recues = true;
  }
  // Image de l'utilisateur : 128 x 128 points, 8 par octet. Nul : aucune.
  void poserImage(const uint8_t *i) { photo = i; }
  // Mise à jour de la carte en cours, en %. -1 : aucune.
  int avancement = -1;
  // Un autre projet est suivi : les anciens chiffres ne valent plus rien.
  void oublier() { connu = false; bilan = Bilan(); gagnes = atteint = etoilesGagnees = depart = 0; }
  uint32_t etoiles() const { return bilan.etoiles; }
  void essayerEtoile() { etoilesGagnees = 1; }
  void visiter(const Visites &v) { visites = v; }
  // Assistants de programmation : 0 Claude, 1 Codex.
  static const int NB_IA = 2;
  // Bip réagit : 1 il a fini, 2 il attend une réponse, 3 essai du travail.
  void ia(int q, int n) {
    if (q < 0 || q >= NB_IA || !(n == 3 || (r.claude && (n == 1 || n == 2)))) return;
    persoDemande = n; quiDemande = q;
  }
  // Sessions au travail. Sans rappel pendant 30 s, on considère que c'est fini.
  void travailler(int claude, int codex) {
    travaux[0] = claude < 0 ? 0 : claude > 99 ? 99 : claude;
    travaux[1] = codex < 0 ? 0 : codex > 99 ? 99 : codex;
    travail = travaux[0] + travaux[1];
    travailRecu = true;
  }
  // Icône du programme installé sur le PC, envoyée par l'appli : 40 x 40 points, 8 par octet. Nul : aucune.
  void poserLogo(int q, const uint8_t *l) { if (q >= 0 && q < NB_IA) logos[q] = l; }
  void essayerFete() { if (!gagnes) { depart = bilan.total ? bilan.total - 1 : 0; gagnes = 1; essai = true; } }

  void demarrer(uint32_t t) { page = INTRO; debut = t; }

  // Bilan relu au démarrage : affiché tout de suite, sans fête.
  void initial(const Bilan &b) { connu = true; bilan = b; depart = b.total; }

  void nouveauBilan(const Bilan &b) {
    const uint32_t avant = bilan.total;
    if (connu && r.fete && b.etoiles > bilan.etoiles) etoilesGagnees += b.etoiles - bilan.etoiles;
    bilan = b;
    if (!connu) { connu = true; depart = 0; if (page == PRINCIPALE) relancer = true; return; }
    if (b.total > avant) {
      if (essai) { gagnes = 0; essai = false; }
      if (!gagnes) depart = avant;
      if (r.fete) gagnes += b.total - avant;
      uint32_t p = palierAvant(b.total);
      if (r.objectif > avant && r.objectif <= b.total) p = r.objectif;
      if (r.paliers && p > avant) atteint = p;
    }
  }

  void dessiner(uint32_t t) {
    memset(image, 0, sizeof image);
    // L'image glisse d'un pixel chaque minute pour user moins les mêmes points ; jamais en hauteur,
    // sinon les titres déborderaient dans l'autre couleur.
    static const int8_t PAS[4] = {0, 1, 2, 1};
    decalX = PAS[t / 60000 % 4];
    if (avancement >= 0) { pageMaj(t); decalX = 0; haut = r.hauteur() == 32 ? 16 : 0; return; }

    if (relancer) { relancer = false; debut = t; }
    uint32_t age = t - debut;
    if (recues) { recues = false; mesuresOk = true; mesuresDate = t; }
    if (t - mesuresDate > 10000) mesuresOk = false;   // PC muet : plus de températures périmées
    // Trop chaud : la page passe devant, puis revient chaque minute tant que cela dure.
    if (r.alerte && chaud() && page != INTRO && page != TEMPERATURES && (!alerteDate || t - alerteDate > 60000)) {
      alerteDate = t | 1;
      demande = 7;                                 // rang de la page des températures
    }
    if (demande && page != INTRO) {
      const Page p = PAGES[demande - 1];
      demande = 0; depart = 0;
      aller(p, t); force = true; age = 0;
      if (!duree()) { aller(PROJET, t); force = true; }
    }
    if (persoDemande && page != FETE && page != PALIER && page != ETOILE_GAGNEE && (page != INTRO || age >= duree())) {
      const Page p = persoDemande == 1 ? PERSO_FINI : persoDemande == 2 ? PERSO_ATTEND : PERSO_TRAVAIL;
      const bool essaiTravail = persoDemande == 3;
      const int avant = qui;
      qui = quiDemande;
      persoDemande = 0;
      if (p != page || essaiTravail || avant != qui) { aller(p, t); age = 0; force = essaiTravail; }
    }
    if (travailRecu) { travailRecu = false; travailDate = t; }
    if (t - travailDate > 30000) travail = travaux[0] = travaux[1] = 0;
    // En continu : il prend l'écran dès qu'il s'y met, sauf pendant une page demandée ou une alerte.
    if (r.travail == 2 && travail && page < FETE && page != INTRO && !force) { aller(PERSO_TRAVAIL, t); age = 0; }
    if (etoilesGagnees && page != FETE && page != PALIER && page != ETOILE_GAGNEE && (page != INTRO || age >= duree())) {
      etoilesMontrees = etoilesGagnees; etoilesGagnees = 0;
      aller(ETOILE_GAGNEE, t); age = 0;
    }
    // Une bonne nouvelle passe devant le reste, mais après l'intro.
    if (gagnes && page != FETE && page != PALIER && page != ETOILE_GAGNEE && (page != INTRO || age >= duree())) { aller(FETE, t); age = 0; }
    else if (age >= duree()) {
      if (page == FETE) { gagnes = 0; essai = false; aller(atteint ? PALIER : PRINCIPALE, t); }
      else if (page == PALIER) { atteint = 0; aller(PRINCIPALE, t); }
      else {
        depart = 0;
        suivante(t);
        if (!duree()) { aller(PROJET, t); force = true; }   // rien à montrer : la page du projet
      }
      age = 0;
    }
    switch (page) {
      case INTRO: pageIntro(age); break;
      case PRINCIPALE: pagePrincipale(age); break;
      case PROJET: pageProjet(age); break;
      case ETOILES: pageEtoiles(age); break;
      case ETOILE_GAGNEE: pageEtoileGagnee(age); break;
      case VERSION: pageVersion(age); break;
      case HISTORIQUE: pageHistorique(age); break;
      case OBJECTIF: pageObjectif(age); break;
      case MESSAGE: pageMessage(age); break;
      case TEMPERATURES: pageTemperatures(age); break;
      case CHARGE: pageCharge(age); break;
      case MEMOIRE: pageMemoire(age); break;
      case VISITES: pageVisites(age); break;
      case IMAGE: pageImage(age); break;
      case FETE: pageFete(age); break;
      case PERSO_FINI: pagePersoFini(age); break;
      case PERSO_ATTEND: pagePersoAttend(age); break;
      case PERSO_TRAVAIL: pagePersoTravail(age); break;
      case PALIER: pagePalier(age); break;
    }
    decalX = 0;
    haut = r.hauteur() == 32 ? fenetre(t) : 0;
    if (page != FETE && page != PALIER && page != ETOILE_GAGNEE) {
      const float d = r.passage;
      if (page != INTRO) transition(age / d, false);
      if (age + r.passage > duree()) transition((duree() - age) / d, true);
    }
  }

  // Dalle de 32 lignes : on n'en voit que la moitié. Le titre d'abord, puis on glisse vers l'essentiel de la page.
  int haut = 0;                                    // première ligne visible, tenue à jour par dessiner()
  int fenetre(uint32_t t) const {
    const int but = avancement >= 0 ? 16 : page == PERSO_FINI || page == PERSO_ATTEND || page == PERSO_TRAVAIL || page == INTRO ? 28 : page == OBJECTIF ? 32 : 18;
    const float p = ((float)(t - debut) - 1300) / 450;
    return (int)lroundf(but * (p < 0 ? 0 : ralentir(p)));
  }

 private:
  enum Page { INTRO, PRINCIPALE, PROJET, VERSION, HISTORIQUE, OBJECTIF, MESSAGE, TEMPERATURES, CHARGE, MEMOIRE, VISITES, IMAGE, ETOILES, FETE, PALIER, ETOILE_GAGNEE, PERSO_FINI, PERSO_ATTEND, PERSO_TRAVAIL };
  const Page PERFS[3] = {CHARGE, TEMPERATURES, MEMOIRE};
  static const int NB_AUTRES = 9;
  const Page AUTRES[NB_AUTRES] = {PRINCIPALE, ETOILES, IMAGE, VISITES, PROJET, OBJECTIF, VERSION, HISTORIQUE, MESSAGE};
  const Page PAGES[Reglages::NB_PAGES] = {PRINCIPALE, PROJET, HISTORIQUE, OBJECTIF, VERSION, MESSAGE, TEMPERATURES, CHARGE, MEMOIRE, VISITES, IMAGE, ETOILES};   // ordre des réglages
  const Reglages &r;
  static const int POINTS = 56;                    // largeur d'un graphique
  Mesures mesures;
  uint8_t courbes[2][POINTS] = {};
  int maxCpu = -1, maxGpu = -1;                    // depuis l'allumage
  bool recues = false, mesuresOk = false;
  uint32_t mesuresDate = 0, alerteDate = 0;
  Bilan bilan = {};
  Visites visites = {};
  const uint8_t *photo = nullptr;
  uint32_t etoilesGagnees = 0, etoilesMontrees = 0;
  Page page = INTRO;
  uint32_t debut = 0, depart = 0, gagnes = 0, atteint = 0;
  int etape = 0, perf = 0, series = 0, autre = 0;
  int demande = 0, persoDemande = 0, quiDemande = 0, qui = 0, travail = 0, travaux[NB_IA] = {};
  const uint8_t *logos[NB_IA] = {};
  bool travailRecu = false;
  uint32_t travailDate = 0;
  bool connu = false, relancer = false, force = false, essai = false;

  void aller(Page p, uint32_t t) { page = p; debut = t; force = false; }

  // Des séries de performances, et une page du projet de temps en temps. Sans mesures du PC, le projet seul.
  void suivante(uint32_t t) {
    etape++;
    if (r.travail == 2 && travail) { aller(PERSO_TRAVAIL, t); return; }
    for (int essais = 0; essais < 100; essais++) {
      if (perf < 3) {
        aller(PERFS[perf++], t);
        if (duree()) return;
        continue;
      }
      if (perf == 3) {                             // Claude au travail, une fois par série
        perf = 4;
        aller(PERSO_TRAVAIL, t);
        if (duree()) return;
      }
      perf = 0;
      if (mesuresOk && (!r.rythme || ++series < r.rythme)) continue;
      series = 0;
      for (int i = 0; i < NB_AUTRES; i++) {
        aller(AUTRES[autre], t);
        autre = (autre + 1) % NB_AUTRES;
        if (duree()) return;
      }
    }
  }

  uint32_t duree() const {
    switch (page) {
      case INTRO: case FETE: return 4500;
      case PALIER: case ETOILE_GAGNEE: return 6000;
      case PRINCIPALE: if (!r.depot[0]) return 0; break;
      case ETOILES: if (!r.depot[0] || !connu) return 0; break;
      case IMAGE: if (!photo) return 0; break;
      case PROJET: if (force) return 9000; break;
      case PERSO_FINI: case PERSO_ATTEND: return 7000;
      case PERSO_TRAVAIL: return force ? 9000 : !travail || !r.travail ? 0 : r.travail == 2 ? 2000000000 : 10000;
      case VERSION: if (!bilan.nb) return 0; break;
      case HISTORIQUE: if (bilan.nb < 2) return 0; break;
      case OBJECTIF: if (!connu) return 0; break;
      case MESSAGE: if (!r.texte[0]) return 0; break;
      case VISITES: if (!visites.connu) return 0; break;
      case TEMPERATURES: case CHARGE: if (!mesuresOk) return 0; break;
      case MEMOIRE: if (!mesuresOk || mesures.ram < 0) return 0; break;
      default: break;
    }
    int i = 0;
    while (PAGES[i] != page) i++;
    return r.active[i] || force ? r.secondes[i] * 1000u : 0;
  }

  // p va de 0 (tout est caché) à 1. En mélange, chaque passage est différent du précédent.
  void transition(float p, bool sortie) const {
    if (p >= 1 || r.transition == 6) return;
    const int genre = r.transition ? r.transition - 1 : (etape + (sortie ? 1 : 0)) % 5;
    for (int y = 0; y < HAUTEUR; y++)
      for (int x = 0; x < LARGEUR; x++) {
        bool visible;
        if (genre == 0) visible = trame(x >> 3, y >> 3, (int)(p * 16));
        else if (genre == 1) {
          const int colonne = x >> 3, retard = colonne * 5 % 8;
          visible = y < (p * 1.6f - retard * 0.08f) * HAUTEUR;
        } else if (genre == 2) visible = abs(x - 64) + abs(y - 32) * 2 < p * 132;
        else if (genre == 3) {                     // balayage oblique, toujours vers la droite
          const float bord = p * 176 - 16, q = x + (63 - y) * 0.5f;
          visible = sortie ? q > 160 - bord : q < bord;
        } else visible = ((x * 73 + y * 151 + (x * y) * 31) & 255) < p * 256;
        if (!visible) image[(y >> 3) * 128 + x] &= ~(1 << (y & 7));
      }
  }

  // Poussières de blocs qui montent lentement derrière le reste.
  void poussieres(uint32_t t, int x0, int x1, int n) const {
    if (!r.poussieres) return;
    for (int i = 0; i < n; i++) {
      uint32_t cycle = t / (28 + i * 7 % 23) + i * 41;
      int x = x0 + (i * 53 + cycle / 80 * 17) % (x1 - x0), y = 70 - (int)(cycle % 80);
      rectangle(x, y, 1 + i % 2, 1 + i % 2, true);
    }
  }

  // Reflet oblique qui balaie une zone : il inverse ce qui est allumé sur son passage.
  void reflet(int x, int y, int l, int h, uint32_t t, uint32_t periode) const {
    if (!r.reflets) return;
    int tete = (int)(t % periode) / 9 - 10;
    for (int j = 0; j < h; j++)
      for (int i = 0; i < 7; i++) {
        int px = tete - j / 2 + i;
        if (px >= 0 && px < l && (i < 5 || trame(px, j, 8))) point(x + px, y + j, false);
      }
  }

  static void eclats(uint32_t t, int cx, int cy, int graine, float force) {
    const float s = t / 1000.0f;
    if (s > 1.5f) return;
    for (int i = 0; i < 18; i++) {
      float a = i * 2.399f + graine, v = (26.0f + (i * 37 + graine * 11) % 34) * force;
      int c = s < 0.5f ? 4 : s < 1 ? 3 : 2;
      rectangle(cx + (int)(cosf(a) * v * 1.7f * s), cy + (int)(sinf(a) * v * s + 34 * s * s), c, c, true);
    }
  }

  // Bip arrive et salue.
  void pageIntro(uint32_t t) const {
    static const char MOT[] = "Bonjour !";
    char tape[sizeof MOT] = "";
    int n = t < 1300 ? 0 : (int)((t - 1300) / 90);
    if (n > 9) n = 9;
    memcpy(tape, MOT, n);
    const int x = texte(63 - largeurTexte(MOT, 2) / 2, 0, tape, 2);
    if (n > 0 && n < 9) rectangle(x, 0, 6, 14, true);
    sol();
    const bool arrive = t < 1200;
    bip(arrive ? -40 + (int)(86 * ralentir(t / 1200.0f)) : 46, 18, arrive ? 0 : 2, 0, !arrive && t / 220 % 2 ? 2 : 0, arrive ? t : 0);
  }

  // Nom du projet sans son propriétaire, raccourci à la place disponible.
  void nomProjet(char *s, size_t taille, int large) const {
    const char *b = strchr(r.depot, '/');
    snprintf(s, taille, "%s", b ? b + 1 : r.depot);
    size_t n = strlen(s);
    while (n > 3 && largeurTexte(s) > large) { s[--n] = 0; s[n - 1] = '.'; s[n - 2] = '.'; }
  }

  void pagePrincipale(uint32_t t) {
    // Flèche qui descend dans son bac ; le bac encaisse le choc et lâche un bloc, qui passe du jaune au bleu.
    const int cycle = t % 1260;
    int f = cycle / 90, choc = f == 7 || f == 8;
    if (f > 6) f = 6;
    coupeBas = 11;
    rectangle(8, f - 5, 3, 4, true);
    for (int i = 0; i < 4; i++) rectangle(6 + i, f - 1 + i, 7 - 2 * i, 1, true);
    coupeBas = HAUTEUR;
    rectangle(3, 9 + choc, 1, 4, true); rectangle(15, 9 + choc, 1, 4, true); rectangle(3, 12 + choc, 13, 1, true);
    if (cycle > 720 && cycle < 1000) rectangle(7, 13 + (cycle - 720) / 90, 4, 2, true);
    logo(LOGO_GITHUB, 2, 21);
    // Les lettres du titre ondulent l'une après l'autre.
    const char *m = bilan.total == 1 ? TELECHARGEMENT : TELECHARGEMENT "s";
    int x = 23;
    for (int i = 0; m[i]; i++) {
      float v = ((float)(t % 5000) - 2200 - i * 60) / 320;
      char c[2] = {m[i], 0};
      x = texte(x, 5 - (r.vagues && v > 0 && v < 1 ? (int)lroundf(3 * sinf(v * 3.14159f)) : 0), c);
    }
    if (horsLigne && t / 800 % 2) texte(122, 5, "!");
    if (connu) {
      float p = ralentir(((float)t - 300) / 1800);
      rouleaux(84, 21, depart + ((float)bilan.total - depart) * p, bilan.total);
      if (t > 3000) reflet(42, 21, 84, 28, t - 3000, 3600);
    } else {
      for (int i = 0; i < 3; i++) rectangle(71 + i * 10, 34 - (t / 250 % 4 == (uint32_t)i ? 4 : 0), 5, 5, true);
    }
    char nom[40];
    nomProjet(nom, sizeof nom, 80);
    texteCentre(84, 55, nom);
  }

  // Le logo de GitHub sous les étoiles, avec le nom du projet.
  void pageProjet(uint32_t t) const {
    char nom[40];
    if (r.depot[0]) nomProjet(nom, sizeof nom, 120); else strcpy(nom, "Bonjour !");
    titre(nom);
    for (int i = 0; i < 26; i++) {                 // les étoiles scintillent de chaque côté
      const int x = (i % 2 ? 90 : 2) + i * 17 % 36, y = 19 + i * 23 % 40;
      if ((t / 300 + i * 5) % 11) point(x, y, true);
      if ((t / 300 + i * 5) % 11 == 5) { point(x - 1, y, true); point(x + 1, y, true); point(x, y - 1, true); point(x, y + 1, true); }
    }
    logo(LOGO_GITHUB, 44, 21);
  }

  void pageEtoiles(uint32_t t) const {
    titre("\x7ftoiles");
    for (int c = 0; c < 2; c++) etoilePleine(c ? 117 : 9, 8, 6.5f, (c ? -0.0016f : 0.0016f) * t);
    logo(LOGO_GITHUB, 2, 21);
    rouleaux(85, 22, bilan.etoiles * ralentir(((float)t - 300) / 1500), bilan.etoiles);
    if (t > 2600) reflet(48, 22, 78, 28, t - 2600, 3400);
    char nom[40];
    nomProjet(nom, sizeof nom, 76);
    texteCentre(86, 55, nom);
  }

  // Quelqu'un vient d'ajouter une étoile : elle tombe du ciel et rebondit.
  void pageEtoileGagnee(uint32_t t) const {
    for (int i = 0; i < 12; i++) {                 // pluie de petites étoiles
      const int y = (int)((t / (14 + i % 5) + i * 31) % 84) - 10, x = 50 + (i * 43 + 7) % 76;
      if (t > 900) etoilePleine(x, y, 2.5f + i % 3, t * 0.002f + i);
    }
    if (t > 900) rectangle(47, 27, 20, 26, false);
    etoilePleine(57, -14 + 54 * rebond(t / 900.0f), 9 + sinf(t * 0.006f), t < 900 ? t * 0.008f : 0.2f * sinf(t * 0.004f));
    char s[16];
    snprintf(s, sizeof s, "+%u", (unsigned)etoilesMontrees);
    if (t > 900) {
      const int taille = largeurTexte(s, 3) < 56 ? 3 : largeurTexte(s, 2) < 56 ? 2 : 1, l = largeurTexte(s, taille);
      rectangle(97 - l / 2 - 3, 38 - 4 * taille, l + 6, 7 * taille + 6, false);
      texteCentre(97, 41 - 4 * taille, s, taille);
    }
    rectangle(4, 0, 120, 16, false);
    titre(etoilesMontrees > 1 ? "\x7ftoiles !" : "\x7ftoile !");
    if (t > 900 && t < 1500 && t / 150 % 2 == 0) eclair();
    logo(LOGO_GITHUB, 2, 21);
  }

  static void eclair() { for (uint8_t &o : image) o = ~o; }

  void pageMaj(uint32_t t) const {
    titre("Mise \x80 jour");
    char s[8];
    snprintf(s, sizeof s, "%d%%", avancement);
    texteCentre(64, 20, s, 3);
    for (int i = 0; i < 24; i++) rectangle(5 + i * 5, 48, 4, 6, i * 100 < avancement * 24 || (i * 100 < (avancement + 5) * 24 && t / 300 % 2));
    rectangle(4, 56, 120, 1, true);
  }

  void pageVersion(uint32_t t) {
    char s[32];
    titre("Derni\x81re version");
    int y = (int)lroundf(-16 + 34 * rebond(t / 700.0f));
    coupeHaut = 16;                                // le numéro sort de sous le titre
    texteCentre(64, y, bilan.versions[0].nom, 2);
    coupeHaut = 0;
    if (t > 2000) reflet(30, y, 68, 14, t - 2000, 2500);
    const uint32_t n = bilan.versions[0].nombre;
    snprintf(s, sizeof s, "%u " TELECHARGEMENT "%s", (unsigned)(n * ralentir(t / 1500.0f) + 0.5f), n > 1 ? "s" : "");
    texteCentre(64, 36, s);
    // Sol de petits cubes parcouru par une vague.
    for (int rang = 0; rang < 2; rang++)
      for (int i = -1; i < 10; i++) {
        int cx = i * 14 + rang * 7 + 4;
        cube(cx, 49 + rang * 4 + (int)lroundf(2.4f * sinf(cx * 0.07f - t * 0.003f)), 7, 12);
      }
  }

  // Une pile de blocs par version, la plus récente à droite ; chacune est présentée à son tour.
  void pageHistorique(uint32_t t) {
    const int n = bilan.nb, pas = 128 / n, l = pas > 18 ? 16 : pas - 2;
    uint32_t max = 1;
    for (int i = 0; i < n; i++) if (bilan.versions[i].nombre > max) max = bilan.versions[i].nombre;
    const uint32_t temps = duree() > 2700 ? (duree() - 2200) / n : 500;   // chacune a la même part du temps
    int choisi = t < 1700 ? -1 : (int)((t - 1700) / temps);
    if (choisi >= n) choisi = n - 1;
    rectangle(0, 62, 128, 1, true);
    for (int i = 0; i < n; i++) {
      const Bilan::Version &v = bilan.versions[n - 1 - i];
      int blocs = (int)((v.nombre * 11 + max - 1) / max), x = (128 - n * pas) / 2 + i * pas + (pas - l) / 2;
      for (int b = 0; b < blocs; b++) {
        float p = ((float)t - i * 90 - b * 60) / 400;
        if (p <= 0) continue;
        int y = 58 - b * 4 + (int)lroundf(-60 * (1 - rebond(p)));
        for (int j = 0; j < 3; j++) for (int k = 0; k < l; k++)
          point(x + k, y + j, i == choisi || trame(k, j + b, 6));
      }
      if (i == choisi) {
        char s[28];
        snprintf(s, sizeof s, "%s : %u", v.nom, (unsigned)v.nombre);
        titre(s);
      }
    }
    if (choisi < 0) titre("Par version");
  }

  void pageObjectif(uint32_t t) {
    const uint32_t but = r.objectif > bilan.total ? r.objectif : palier(bilan.total);
    char s[32];
    snprintf(s, sizeof s, "Objectif %u", (unsigned)but);
    titre(s);
    float p = ralentir(((float)t - 400) / 2200), part = (float)bilan.total / but * p;
    // Barre faite de blocs, avec un cube qui rebondit sur le dernier.
    rectangle(4, 40, 120, 1, true); rectangle(4, 50, 120, 1, true);
    rectangle(3, 41, 1, 9, true); rectangle(124, 41, 1, 9, true);
    int plein = (int)(116 * part);
    for (int i = 0; i < plein; i++)
      if (i % 6 != 5) for (int j = 0; j < 7; j++) point(6 + i, 42 + j, trame(i - (int)(t / 60), j, 13));
    int saut = (int)(9 * fabsf(sinf(t * 0.0045f)));
    int cx = 6 + plein; if (cx < 12) cx = 12; if (cx > 116) cx = 116;
    cube(cx, 24 - saut + 2, 6, 7);
    snprintf(s, sizeof s, "%u / %u", (unsigned)(bilan.total * p + 0.5f), (unsigned)but);
    if (t < 4000) texteCentre(64, 55, s);
    else {
      snprintf(s, sizeof s, "Encore %u !", (unsigned)(but - bilan.total));
      texteCentre(64, 55, s);
    }
  }

  bool chaud() const { return mesuresOk && (mesures.cpu >= r.seuil || mesures.gpu >= r.seuil); }

  // Le nom et la valeur en grand, dans une moitié de page. Renvoie faux si la valeur est inconnue.
  static bool moitie(int cx, const char *nom, int valeur, bool degres, uint32_t t, bool clignote = false) {
    texteCentre(cx, 17, nom);
    if (valeur < 0) { texteCentre(cx, 30, "--", 2); return false; }
    char s[8];
    snprintf(s, sizeof s, "%d", (int)(valeur * ralentir(t / 900.0f) + 0.5f));
    const int l = largeurTexte(s, 3), x = cx - (l + 8) / 2;
    if (clignote && t / 300 % 3 == 0) return true;
    texte(x, 26, s, 3);
    if (degres) { rectangle(x + l + 3, 26, 6, 6, true); rectangle(x + l + 5, 28, 2, 2, false); }
    else texte(x + l + 3, 40, "%");
    return true;
  }

  // Barre fine de blocs, de 0 à 1.
  static void jauge(int cx, float part, uint32_t t) {
    const float plein = 14 * borne(part) * ralentir(t / 900.0f);
    for (int i = 0; i < 14; i++)
      if (i < plein) rectangle(cx - 28 + i * 4, 49, 3, 4, true);
      else rectangle(cx - 28 + i * 4, 52, 3, 1, true);
  }

  static void separation() { for (int y = 18; y < 62; y += 4) rectangle(63, y, 1, 2, true); }

  void pageCharge(uint32_t t) const {
    titre("Charge");
    // Petit graphique animé de part et d'autre du titre.
    for (int i = 0; i < 4; i++) {
      const int h = 3 + (int)(4.5f + 4.5f * sinf(t * 0.004f + i * 1.7f));
      rectangle(5 + i * 4, 14 - h, 3, h, true);
      rectangle(108 + i * 4, 14 - h, 3, h, true);
    }
    separation();
    const int valeurs[2] = {mesures.usageCpu, mesures.usageGpu};
    for (int k = 0; k < 2; k++) {
      const int cx = k ? 95 : 31;
      moitie(cx, k ? "GPU" : "CPU", valeurs[k], false, t);
      // La dernière minute : ligne pleine en haut, trame en dessous.
      const int visibles = (int)(POINTS * ralentir(t / 1200.0f));
      for (int i = POINTS - visibles; i < POINTS; i++) {
        const int h = courbes[k][i] * 13 / 100;
        for (int j = 0; j <= h; j++) point(cx - 28 + i, 63 - j, j == h || trame(i, j, 6));
      }
    }
  }

  void pageTemperatures(uint32_t t) const {
    const bool alerte = r.alerte && chaud();
    if (!alerte || t / 400 % 2 == 0) titre(alerte ? "Trop chaud !" : "Temp\x7fratures");
    if (!alerte)                                   // deux thermomètres qui montent
      for (int x : {8, 116}) {
        rectangle(x, 1, 3, 9, true); rectangle(x - 1, 9, 5, 5, true);
        rectangle(x + 1, 2, 1, 6 - (int)(t / 200 % 7), false);
      }
    separation();
    if (moitie(31, "CPU", mesures.cpu, true, t, r.alerte && mesures.cpu >= r.seuil)) jauge(31, (mesures.cpu - 20) / 80.0f, t);
    else texteCentre(31, 50, "non lue");
    if (moitie(95, "GPU", mesures.gpu, true, t, r.alerte && mesures.gpu >= r.seuil)) jauge(95, (mesures.gpu - 20) / 80.0f, t);
    // Sous chaque température : le maximum depuis l'allumage ; pour le GPU, en alternance avec ses watts et son ventilateur.
    char s[24];
    if (mesures.cpu >= 0) { snprintf(s, sizeof s, "max %d", maxCpu); texteCentre(31, 56, s); }
    const int tour = t / 2200 % 3;
    s[0] = 0;
    if (tour == 1 && mesures.ventilo >= 0) snprintf(s, sizeof s, "vent. %d%%", mesures.ventilo);
    else if (tour == 2 && maxGpu >= 0) snprintf(s, sizeof s, "max %d", maxGpu);
    else if (mesures.watts >= 0) snprintf(s, sizeof s, "%d W", mesures.watts);
    texteCentre(95, 56, s);
  }

  void pageMemoire(uint32_t t) const {
    titre("M\x7fmoire");
    // Deux barrettes dont les puces s'allument tour à tour.
    for (int x : {3, 107}) {
      rectangle(x, 4, 17, 7, true);
      for (int i = 0; i < 4; i++) if ((int)(t / 250 % 4) != i) rectangle(x + 2 + i * 4, 6, 2, 3, false);
      for (int i = 0; i < 8; i++) rectangle(x + 1 + i * 2, 11, 1, 2, true);
    }
    separation();
    const int utilise[2] = {mesures.ram, mesures.vram}, total[2] = {mesures.ramTotal, mesures.vramTotal};
    for (int k = 0; k < 2; k++) {
      const int cx = k ? 95 : 31;
      const bool ok = utilise[k] >= 0 && total[k] > 0;
      const float part = ok ? (float)utilise[k] / total[k] : 0;
      if (!moitie(cx, k ? "VRAM" : "RAM", ok ? (int)(part * 100 + 0.5f) : -1, false, t)) continue;
      jauge(cx, part, t);
      char s[48];
      snprintf(s, sizeof s, "%d,%d/%d Go", utilise[k] / 10, utilise[k] % 10, (total[k] + 5) / 10);
      texteCentre(cx, 56, s);
    }
  }

  // Le total, les visites du jour et le dernier mois en barres.
  void pageVisites(uint32_t t) const {
    titre("Visites");
    for (int x : {4, 107}) {                       // deux yeux qui clignent
      static const uint8_t DEMI[9] = {2, 4, 6, 7, 8, 7, 6, 4, 2};
      const bool ferme = t % 2600 > 2420;
      for (int j = 0; j < 9; j++) {
        if (ferme && j != 4) continue;
        rectangle(x + 8 - DEMI[j], 3 + j, DEMI[j] * 2 + 1, 1, true);
      }
      if (!ferme) {
        const int regard = (int)lroundf(2.4f * sinf(t * 0.0016f));
        rectangle(x + 6 + regard, 5, 5, 5, false);
        rectangle(x + 8 + regard, 6, 2, 2, true);
      }
    }
    rouleaux(42, 18, visites.total * ralentir(((float)t - 200) / 1600), visites.total);
    const int jour = visites.jours[Visites::JOURS - 1];
    char s[16];
    snprintf(s, sizeof s, "+%d", (int)(jour * ralentir(t / 1200.0f) + 0.5f));
    texteCentre(106, 20, s, largeurTexte(s, 2) <= 42 ? 2 : 1);
    texteCentre(106, 37, "ce jour");
    int max = 1;
    for (int n : visites.jours) if (n > max) max = n;
    for (int i = 0; i < Visites::JOURS; i++) {
      const float p = rebond(((float)t - 300 - i * 35) / 450);
      const int h = (visites.jours[i] * 14 + max - 1) / max, y = 63 - (int)lroundf(h * (p < 0 ? 0 : p));
      const bool dernier = i == Visites::JOURS - 1;
      for (int k = 0; k < 3; k++)
        for (int j = y; j < 63; j++) point(4 + i * 4 + k, j, j == y || dernier || trame(k + i * 4, j, 9));
      rectangle(4 + i * 4, 63, 3, 1, true);
    }
  }

  // ---------- Bip réagit aux assistants de programmation ----------
  static void sol() { for (int i = 0; i < 128; i += 4) point(i, 63, true); }
  static const char *nomIa(int q) { return q ? "Codex" : "Claude"; }

  static void logo(const uint8_t *l, int x, int y) {
    rectangle(x - 1, y - 1, 42, 42, false);
    for (int j = 0; j < 40; j++) for (int i = 0; i < 40; i++) if (l[j * 5 + i / 8] >> (i & 7) & 1) point(x + i, y + j, true);
  }

  void pagePersoFini(uint32_t t) const {
    const uint8_t *l = logos[qui];
    const int pose = l ? 16 : 46;                  // l'icône prend place à côté de lui
    int x = pose, y = 18, yeux = t % 1900 > 1780, bras = 0;
    if (t < 1300) x = -40 + (int)((pose + 40) * ralentir(t / 1300.0f));
    else if (t < 3700) {                           // il bondit de joie
      const uint32_t s = t - 1300;
      const float h = sinf(s % 800 / 800.0f * 3.14159f);
      y -= (int)lroundf(13 * h); yeux = 2; bras = h > 0.2f ? 3 : 0;
      eclats(s % 1600, 64, 34, s / 1600 * 5, 1);
    } else if (t < 5400) { bras = t / 190 % 2 ? 2 : 0; yeux = 2; }
    else x = pose + (int)((130 - pose) * ((t - 5400) / 1500.0f) * ((t - 5400) / 1500.0f));
    sol();
    if (l && t > 700) {
      const float saut = t > 1300 && t < 3700 ? 2 * fabsf(sinf((t - 1300) * 0.0039f)) : 0;
      logo(l, 74, 20 - (int)lroundf(58 * (1 - rebond((t - 700) / 600.0f)) - saut));
    }
    if (t < 1300) titre(nomIa(qui));
    else if (t > 1900 || t / 150 % 2) titre("C'est fini !");
    if (y < 18) rectangle(x - 1, y - 2, 38, 18 - y + 2, false);
    bip(x, y, yeux, 0, bras, t < 1300 || t > 5400 ? t : 0);
  }

  void pagePersoAttend(uint32_t t) const {
    const bool arrive = t < 1000;
    const uint8_t *icone = logos[qui];
    const int pose = icone ? 6 : 16;
    const int x = arrive ? -40 + (int)((pose + 40) * ralentir(t / 1000.0f)) : pose;
    const int regard = arrive ? 0 : t / 900 % 3 == 0 ? 2 : t / 900 % 3 == 1 ? 0 : -2;
    sol();
    bip(x, 18, t % 2300 > 2170, regard, !arrive && t / 260 % 6 == 1 ? 2 : 0, arrive ? t : 0);
    char s[24];
    snprintf(s, sizeof s, "%s attend", nomIa(qui));
    titre(arrive || t / 1500 % 2 ? s : "A toi !");
    if (t < 1200) return;
    const float p = ralentir((t - 1200) / 350.0f);
    const int l = (int)((icone ? 50 : 42) * p), h = (int)((icone ? 44 : 28) * p), bx = icone ? 98 : 96;
    const int by = icone ? 39 : 35 + (int)lroundf(1.5f * sinf(t * 0.004f));
    rectangle(bx - l / 2 + 2, by - h / 2, l - 4, h, true);
    rectangle(bx - l / 2, by - h / 2 + 2, l, h - 4, true);
    if (p < 1) return;
    for (int i = 0; i < 7; i++) rectangle(bx - l / 2 - 6 + i, by + 5 - i / 2, 1, 2 + i / 2, true);
    rectangle(bx - l / 2 + 3, by - h / 2 + 2, l - 6, h - 4, false);
    rectangle(bx - l / 2 + 2, by - h / 2 + 3, l - 4, h - 6, false);
    if (icone) logo(icone, bx - 20, by - 20);
    else lettre(bx - 7, by - 10 - (t / 350 % 2), '?', 3);
  }

  // Il fait tourner des engrenages ; la charge du PC reste visible à droite.
  static void engrenage(float cx, float cy, float r, int dents, float angle) {
    for (int y = (int)(cy - r) - 3; y <= (int)(cy + r) + 3; y++)
      for (int x = (int)(cx - r) - 3; x <= (int)(cx + r) + 3; x++) {
        const float dx = x - cx, dy = y - cy, d = sqrtf(dx * dx + dy * dy);
        if (d <= r + (cosf((atan2f(dy, dx) - angle) * dents) > 0.1f ? 2.6f : 0) && d > r * 0.4f) point(x, y, true);
      }
  }

  void pagePersoTravail(uint32_t t) const {
    // Les deux travaillent : chacun son tour, 5 s.
    const int q = force ? qui : travaux[0] && travaux[1] ? t / 5000 % 2 : travaux[1] ? 1 : 0;
    char s[40];
    if (travaux[q] > 1) snprintf(s, sizeof s, "%d %s travaillent", travaux[q], nomIa(q));
    else snprintf(s, sizeof s, "%s travaille", nomIa(q));
    texteCentre(63, 5, s);
    const bool arrive = t < 900, pause = t % 9000 > 6800;
    sol();
    bip(arrive ? -40 + (int)(42 * ralentir(t / 900.0f)) : 2, 18 - (!pause && !arrive && t / 180 % 4 == 0), pause ? 2 : t % 2700 > 2580, 2,
        !arrive && !pause && t / 180 % 2 ? 2 : 0, arrive ? t : 0);
    if (logos[q]) {
      logo(logos[q], 50, 20);
      reflet(48, 20, 42, 40, t, 2600);
    } else {
      const float a = (t - (pause ? t % 9000 - 6800 : 0)) * 0.0021f;
      engrenage(62, 47, 10, 8, a);
      engrenage(78, 31, 6.5f, 6, -a * 8 / 6 + 0.25f);
    }
    if (!mesuresOk) return;
    const int valeurs[2] = {mesures.usageCpu, mesures.usageGpu};
    for (int k = 0; k < 2; k++) {
      if (valeurs[k] < 0) continue;
      texteCentre(112, 20 + k * 22, k ? "GPU" : "CPU");
      snprintf(s, sizeof s, "%d%%", valeurs[k]);
      texteCentre(112, 30 + k * 22, s);
    }
  }

  // L'image de l'utilisateur : elle défile, se cadre, puis se balance doucement.
  void pageImage(uint32_t t) const {
    const int cadre = 32;
    const float p = borne(((float)t - 500) / 2600), doux = p * p * (3 - 2 * p);
    const int haut = (int)lroundf(64 + (cadre - 64) * doux);          // du bas de l'image vers son centre
    const float calme = borne(((float)t - 3100) / 800);
    const int dx = (int)lroundf(2.4f * calme * sinf(t * 0.0012f)), dy = (int)lroundf(1.4f * calme * sinf(t * 0.0019f));
    for (int y = 0; y < HAUTEUR; y++)
      for (int x = 0; x < LARGEUR; x++) {
        const int sx = x + dx < 0 ? 0 : x + dx > 127 ? 127 : x + dx, sy = y + haut + dy;
        point(x, y, photo[sy * 16 + sx / 8] >> (sx & 7) & 1);
      }
    if (t > 4200) reflet(0, 0, LARGEUR, HAUTEUR, t - 4200, 4200);
  }

  // Texte libre : en grand s'il tient, sinon il défile.
  void pageMessage(uint32_t t) {
    poussieres(t, 2, 126, 8);
    rectangle(0, 0, 128, 16, false);
    titre(r.titre[0] ? r.titre : "Message");
    int taille = largeurTexte(r.texte, 3) <= 122 ? 3 : largeurTexte(r.texte, 2) <= 122 ? 2 : 0;
    if (taille) {
      const int l = largeurTexte(r.texte, taille), h = 8 * taille, y = 40 - h / 2;
      rectangle(64 - l / 2 - 2, y - 2, l + 4, h + 3, false);
      texte(64 - l / 2, y + (int)lroundf(-46 * (1 - rebond(t / 700.0f))), r.texte, taille);
      if (t > 2000) reflet(64 - l / 2, y, l, h, t - 2000, 2600);
    } else {
      const int l = largeurTexte(r.texte, 3) + 150;
      rectangle(0, 26, 128, 28, false);
      texte(128 - (int)(t * 60 / 1000 % l), 28, r.texte, 3);
    }
  }

  void pageFete(uint32_t t) {
    eclats(t % 1500, 64, 38, (int)(t / 1500) * 3, 1);
    char s[16];
    snprintf(s, sizeof s, "+%u", (unsigned)gagnes);
    const bool place = largeurTexte(s, 4) <= 76;    // le logo tient à côté du nombre
    const int taille = place ? 4 : largeurTexte(s, 3) < 120 ? 3 : 2, l = largeurTexte(s, taille), cx = place ? 86 : 64;
    int y = 41 - taille * 7 / 2 - (int)(6 * fabsf(sinf(t * 0.006f)) * (1 - borne(t / 2500.0f)));
    rectangle(cx - l / 2 - 3, y - 2, l + 6, 7 * taille + 4, false);
    texteCentre(cx, y, s, taille);
    rectangle(4, 0, 120, 16, false);
    titre(gagnes > 1 ? TELECHARGEMENT "s !" : TELECHARGEMENT " !");
    if (t < 600 && t / 150 % 2 == 0) eclair();
    if (place) logo(LOGO_GITHUB, 2, 21);
  }

  // Cap franchi : feu d'artifice.
  void pagePalier(uint32_t t) {
    static const int8_t LIEU[6][2] = {{24,30},{100,26},{64,38},{16,44},{110,42},{60,24}};
    for (int i = 0; i < 6; i++) if (t > i * 750u) eclats(t - i * 750, LIEU[i][0], LIEU[i][1], i, 0.6f);
    char s[16];
    snprintf(s, sizeof s, "%u", (unsigned)atteint);
    int taille = largeurTexte(s, 5) < 122 ? 5 : largeurTexte(s, 3) < 122 ? 3 : 2, l = largeurTexte(s, taille);
    int y = 36 - taille * 7 / 2;
    rectangle(64 - l / 2 - 3, y - 1, l + 6, 7 * taille + 2, false);
    texteCentre(64, y, s, taille);
    if (t > 800) reflet(64 - l / 2, y, l, 7 * taille, t - 800, 1800);
    rectangle(20, 0, 88, 16, false);
    titre("Palier franchi !");
    rectangle(16, 55, 96, 9, false);
    texteCentre(64, 56, TELECHARGEMENT "s");
  }
};

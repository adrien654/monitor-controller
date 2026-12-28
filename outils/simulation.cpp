// Joue les animations sur PC, sans carte.
//   simulation --serie                       carte simulée, pour essayer l'appli
//   simulation --page rang duree images.raw  une page, en images de 1024 octets toutes les 40 ms
//   simulation --compter reponse.json        lit une réponse de GitHub enregistrée
#include <stdio.h>
#include <chrono>
#include <mutex>
#include <string>
#include <thread>
#ifdef _WIN32
#include <fcntl.h>
#include <io.h>
#endif
#include "../carte/src/compteur.h"
#include "../carte/src/protocole.h"
#include "../carte/src/scenes.h"
#include "../carte/src/version.h"

static const Bilan AUTRE = {96, 2, {{"v0.2.0",61},{"v0.1.0",35}}, 27};
static const Bilan EXEMPLE = {1874, 8, {{"v2.0.0",311},{"v1.2.8",531},{"v1.2.7",216},{"v1.2.6",118},{"v1.2.5",196},{"v1.2.4",218},{"v1.2.3",172},{"v1.2.2",112}}, 342};

// Carte simulée : parle à l'appli par l'entrée et la sortie du programme.
struct CarteSimulee : Protocole {
  using Protocole::Protocole;
  bool arret = false;
  void envoyer(const char *s, size_t n) override { fwrite(s, 1, n, stdout); fflush(stdout); }
  char suivis[Reglages::MAX_DEPOTS][101] = {};
  void appliquer() override {
    if (!memcmp(suivis, reglages.depots, sizeof suivis)) return;
    scenes.ranger(suivis);
    memcpy(suivis, reglages.depots, sizeof suivis);
    for (int i = 0; i < reglages.nbDepots(); i++) if (!scenes.total(i) && !strstr(suivis[i], "absent")) scenes.initial(i, i ? AUTRE : EXEMPLE);
  }
  void etat(char *s, size_t t) override { snprintf(s, t, "version=%s ecran=1 wifi=1 force=-58 nom=4d6169736f6e enregistre=1 projets=", getenv("FANAL_ANCIENNE") ? "0.9.0" : FANAL_VERSION);
    for (int i = 0; i < reglages.nbDepots(); i++) { const size_t l = strlen(s); snprintf(s + l, t - l, "%s%s:%d:%u:%u", i ? "," : "", reglages.depots[i], strstr(reglages.depots[i], "absent") ? 404 : 200, scenes.total(i), scenes.etoiles(i)); }
  }
  const char *wifi(const char *nom, const char *) override { return strcmp(nom, "refus") ? nullptr : "enregistrement impossible"; }
  void actualiser() override {}
  void visites(const Visites &v) override { scenes.visiter(v); }
  void redemarrer() override { arret = true; }
  uint8_t gardee[2048];
  void image128(const uint8_t *i) override { if (i) memcpy(gardee, i, sizeof gardee); scenes.poserImage(i ? gardee : nullptr); }
  uint8_t logos[2][200];
  void logo40(int q, const uint8_t *l) override { if (l) memcpy(logos[q], l, 200); scenes.poserLogo(q, l ? logos[q] : nullptr); }
  uint32_t taille = 0, recu = 0;
  const char *majDebut(uint32_t t, const char *) override { taille = t; recu = 0; scenes.avancement = 0; return nullptr; }
  const char *majMorceau(uint32_t p, const uint8_t *, int n) override {
    if (p != recu) return "morceau inattendu";
    recu += n; scenes.avancement = recu * 100ull / taille; return nullptr;
  }
  const char *majFin() override { scenes.avancement = -1; return recu == taille ? nullptr : "mise a jour incomplete"; }
};

static int serie() {
#ifdef _WIN32
  _setmode(0, _O_BINARY); _setmode(1, _O_BINARY);
#endif
  static Reglages r;
  strcpy(r.depots[0], "exemple/mon-projet"); strcpy(r.depots[1], "exemple/petit-outil");
  static Scenes s(r);
  static CarteSimulee c(r, s);
  c.appliquer();
  static std::mutex m;
  static std::string recu;
  static bool fini = false;
  std::thread([] { for (int o; (o = getchar()) != EOF;) { std::lock_guard<std::mutex> g(m); recu += (char)o; } fini = true; }).detach();
  const auto t0 = std::chrono::steady_clock::now();
  for (bool dernier = false; !dernier && !c.arret;) {
    dernier = fini;
    s.dessiner((uint32_t)std::chrono::duration_cast<std::chrono::milliseconds>(std::chrono::steady_clock::now() - t0).count());
    std::string x;
    { std::lock_guard<std::mutex> g(m); x.swap(recu); }
    if (const char *j = getenv("FANAL_JOURNAL"))   // pour les essais : ce que la carte reçoit
      if (FILE *f = fopen(j, "ab")) { fwrite(x.data(), 1, x.size(), f); fclose(f); }
    for (char o : x) c.octet(o);
    std::this_thread::sleep_for(std::chrono::milliseconds(20));
  }
  return 0;
}

// Une page à la fois, 128 x 64 : « simulation --page 7 4000 images.raw » pour la page 7 pendant 4 s.
// Rangs 100 et plus : 100 intro, 101 fini, 102 attend, 103 travaille, 104 étoile, 105 fête, 106 mise à jour.
static int pages(int rang, uint32_t duree, const char *fichier) {
  FILE *f = fopen(fichier, "wb");
  if (!f) return 1;
  static Reglages r;
  strcpy(r.depots[0], "exemple/mon-projet"); if (getenv("FANAL_PROJETS")) strcpy(r.depots[1], "exemple/petit-outil");
  r.langue = getenv("FANAL_EN") != nullptr;
  strcpy(r.titre, "Info"); strcpy(r.texte, "Bonjour \x85 tous !");
  r.transition = 6;
  static Scenes s(r);
  s.demarrer(0);
  s.initial(0, EXEMPLE); s.initial(1, AUTRE);
  Visites v = {1, 1874, {0}};
  for (int i = 0; i < 30; i++) v.jours[i] = 30 + (i * 37) % 53 + i;
  s.visiter(v);
  static uint8_t damier[2048];
  for (int i = 0; i < 2048; i++) damier[i] = (i / 16 / 8 + i % 16) & 1 ? 0xFF : 0;
  s.poserImage(damier);
  static uint8_t poses[2][Scenes::POSES * Scenes::TAILLE_POSE];   // FANAL_PERSO=dossier : claude.poses et codex.poses, pour les essais
  if (const char *d = getenv("FANAL_PERSO"))
    for (int q = 0; q < 2; q++) {
      const std::string nom = std::string(d) + (q ? "/codex.poses" : "/claude.poses");
      if (FILE *g = fopen(nom.c_str(), "rb")) { if (fread(poses[q], 1, sizeof poses[q], g) == sizeof poses[q]) s.poserPerso(q, poses[q]); fclose(g); }
    }
  if (rang == 100) { for (uint32_t t = 0; t < duree; t += 40) { s.dessiner(t); fwrite(image, 1, 1024, f); } fclose(f); return 0; }
  for (uint32_t t = 0; t < 66000 + duree; t += 40) {
    if (t % 1000 == 0) {
      Mesures m;
      m.cpu = 52; m.gpu = 64; m.watts = 145; m.ventilo = 42;
      m.usageCpu = (int)(45 + 35 * sinf(t * 0.0003f)); m.usageGpu = (int)(60 + 28 * sinf(t * 0.00017f + 1));
      m.ram = 128; m.ramTotal = 319; m.vram = 21; m.vramTotal = 80;
      s.mesurer(m);
    }
    if (t == 66000) {
      if (rang < 100) s.montrer(rang);
      else if (rang < 104) s.ia(getenv("FANAL_IA") ? 1 : 0, rang - 100);
      else if (rang == 104) s.essayerEtoile();
      else if (rang == 105) s.essayerFete();
    }
    if (rang == 106 && t >= 66000) s.avancement = (t - 66000) * 100 / duree;
    s.dessiner(t);
    if (t >= 66000) fwrite(image, 1, 1024, f);
  }
  fclose(f);
  return 0;
}

int main(int n, char **a) {
  if (n == 2 && !strcmp(a[1], "--serie")) return serie();
  if (n == 5 && !strcmp(a[1], "--page")) return pages(atoi(a[2]), atoi(a[3]), a[4]);
  if (n == 3 && !strcmp(a[1], "--compter")) {
    FILE *f = fopen(a[2], "rb");
    if (!f) return 1;
    static Compteur c;
    static ChercheEtoiles e;
    c.nouvellePage();
    for (int o; (o = fgetc(f)) != EOF;) { c.octet((char)o); e.octet((char)o); }
    printf("total=%u complet=%d etoiles=%u trouve=%d\n", c.bilan.total, c.complet(), e.nombre, e.trouve);
    return 0;
  }
  puts("simulation --serie | --page rang duree images.raw | --compter reponse.json");
  return 1;
}

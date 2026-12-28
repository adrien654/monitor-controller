// Performances du PC, projet GitHub et petites animations sur un écran OLED.
#include <Arduino.h>
#include <DNSServer.h>
#include <HTTPClient.h>
#include <Preferences.h>
#include <Update.h>
#include <WebServer.h>
#include <WiFi.h>
#include <WiFiClientSecure.h>
#include <Wire.h>
#include <esp_task_wdt.h>
#include <mbedtls/sha256.h>
#include <mbedtls/ssl.h>
#include "coffre.h"
#include "compteur.h"
#include "protocole.h"
#include "scenes.h"
#include "version.h"

// ---------- Réglages ----------
constexpr int ECRAN_SDA = 21, ECRAN_SCL = 22;
constexpr int BOUTON = 0;                          // bouton BOOT de la carte
constexpr uint32_t VITESSE = 460800;               // liaison USB avec l'appli
constexpr uint32_t MINUTE = 60000;
constexpr uint32_t ECART_MIN = MINUTE;             // entre deux lectures demandées : GitHub en accepte 60 par heure
constexpr uint32_t PAUSE_REFUS = 20 * MINUTE;      // quand GitHub répond qu'on demande trop
constexpr size_t TAILLE_MAX = 4 * 1024 * 1024;      // au-delà, la réponse n'est pas celle attendue
constexpr char NOM_POINT_ACCES[] = "Monitor Controller";

extern const uint8_t CERTIFICATS[] asm("_binary_src_certificats_bin_start");

Preferences memoire;
Coffre coffre(memoire);
Reglages reglages;
Scenes scenes(reglages);
TaskHandle_t reseau = nullptr;

// ---------- Écran OLED ----------
uint8_t ecranAdresse = 0;
uint8_t envoi[1024];                               // image rangée comme la dalle l'attend
uint8_t affiche[1024];                             // ce que l'écran montre déjà

int bandes() { return reglages.hauteur() / 8; }

void ecranRanger() {
  if (reglages.hauteur() == 32) {
    // 32 lignes prises n'importe où dans l'image : décalage bit à bit.
    const int b = scenes.haut / 8, d = scenes.haut % 8;
    for (int page = 0; page < 4; page++)
      for (int x = 0; x < 128; x++) {
        const int i = (page + b) * 128 + x;
        envoi[page * 128 + x] = image[i] >> d | (d ? image[i + 128] << (8 - d) : 0);
      }
    return;
  }
  if (!reglages.retourne || !reglages.bicolore()) { memcpy(envoi, image, 1024); return; }
  // Dalle bicolore à l'envers : la bande jaune se retrouve en bas, les titres doivent donc y descendre aussi.
  memcpy(envoi, image + 256, 768);
  memcpy(envoi + 768, image, 256);
}

bool ecranCommande(std::initializer_list<uint8_t> octets) {
  Wire.beginTransmission(ecranAdresse);
  Wire.write((uint8_t)0x00);
  for (uint8_t o : octets) Wire.write(o);
  return Wire.endTransmission() == 0;
}

bool ecranZone(int page, int debut, int fin) {
  const int base = page * 128;
  bool ok;
  if (reglages.modele == 1) {                      // SH1106 : mémoire de 132 colonnes, adressage par page seulement
    const int c = debut + 2;
    ok = ecranCommande({(uint8_t)(0xB0 | page), (uint8_t)(c & 15), (uint8_t)(0x10 | c >> 4)});
  } else ok = ecranCommande({0x20, 0x00, 0x21, (uint8_t)debut, (uint8_t)fin, 0x22, (uint8_t)page, (uint8_t)page});
  for (int x = debut; ok && x <= fin; x += 64) {
    int n = min(64, fin - x + 1);
    Wire.beginTransmission(ecranAdresse);
    Wire.write((uint8_t)0x40);
    Wire.write(envoi + base + x, n);
    ok = Wire.endTransmission() == 0;
  }
  if (ok) memcpy(affiche + base + debut, envoi + base + debut, fin - debut + 1);
  return ok;
}

void ecranDemarrer() {
  ecranAdresse = 0;
  for (uint8_t a : {0x3C, 0x3D}) {
    Wire.beginTransmission(a);
    if (Wire.endTransmission() == 0) { ecranAdresse = a; break; }
  }
  if (!ecranAdresse) return;
  const bool petit = reglages.hauteur() == 32;
  ecranCommande({0xAE, 0xD5, 0x80, 0xA8, (uint8_t)(petit ? 0x1F : 0x3F), 0xD3, 0x00, 0x40, 0x2E,
                 (uint8_t)(reglages.retourne ? 0xA0 : 0xA1), (uint8_t)(reglages.retourne ? 0xC0 : 0xC8),
                 0xDA, (uint8_t)(petit ? 0x02 : 0x12), 0x81, reglages.luminosite, 0xD9, 0xF1, 0xDB, 0x40, 0xA4, 0xA6});
  if (reglages.modele == 1) ecranCommande({0xAD, 0x8B});           // alimentation interne du SH1106
  else ecranCommande({0x8D, 0x14, 0x20, 0x00});                    // celle du SSD1306, et adressage horizontal
  ecranRanger();
  bool ok = true;
  for (int page = 0; ok && page < bandes(); page++) ok = ecranZone(page, 0, 127);
  if (!ok || !ecranCommande({(uint8_t)(reglages.allume ? 0xAF : 0xAE)})) ecranAdresse = 0;
}

// N'envoie que ce qui a changé. Un écran débranché ou perturbé est relancé tout seul.
void ecranActualiser() {
  static uint32_t essai = 0, entretien = 0;
  static int bande = 0;
  if (!ecranAdresse) {
    if (millis() - essai > 2000) { essai = millis(); ecranDemarrer(); }
    return;
  }
  ecranRanger();
  bool ok = true;
  for (int page = 0; ok && page < bandes(); page++) {
    const uint8_t *v = envoi + page * 128, *a = affiche + page * 128;
    int debut = 0, fin = 127;
    while (debut < 128 && v[debut] == a[debut]) debut++;
    if (debut == 128) continue;
    while (v[fin] == a[fin]) fin--;
    ok = ecranZone(page, debut, fin);
  }
  // Une bande est redessinée en entier de temps en temps, pour effacer un éventuel parasite.
  if (ok && millis() - entretien > 500) {
    entretien = millis();
    ok = ecranCommande({0x81, reglages.luminosite, 0xA4, 0xA6, (uint8_t)(reglages.allume ? 0xAF : 0xAE)}) && ecranZone(bande % bandes(), 0, 127);
    bande = (bande + 1) % bandes();
  }
  if (!ok) ecranAdresse = 0;
}

// ---------- Lecture de GitHub, dans une tâche à part pour ne jamais figer l'animation ----------
QueueHandle_t resultats;
typedef char Depots[Reglages::MAX_DEPOTS][101];
struct Lecture { char depot[101]; int code; Bilan bilan; };         // une réponse de GitHub, ou son refus
struct Garde { char depot[101]; Bilan bilan; };                    // ce que la carte retient d'un projet
Garde connus[Reglages::MAX_DEPOTS] = {};
int codes[Reglages::MAX_DEPOTS] = {};              // 404 : ce projet n'existe pas, ou il est privé ; 301 : il a changé de nom ; 0 : pas encore lu
volatile bool enLigne = false;
Depots depotsSuivis = {};                          // partagés avec la tâche du réseau, sous verrou
portMUX_TYPE verrou = portMUX_INITIALIZER_UNLOCKED;

// Reçoit la réponse et la passe à qui la lit, octet par octet.
template <class Lit> class Lecteur : public Stream {
 public:
  explicit Lecteur(Lit &l) : lit(l) {}
  size_t write(uint8_t o) override { return write(&o, 1); }
  size_t write(const uint8_t *d, size_t n) override {
    recu += n;
    if (recu > TAILLE_MAX) return 0;               // interrompt la lecture
    for (size_t i = 0; i < n; i++) lit.octet((char)d[i]);
    return n;
  }
  int available() override { return 0; }
  int read() override { return -1; }
  int peek() override { return -1; }
  void flush() override {}
 private:
  Lit &lit;
  size_t recu = 0;
};

// GitHub propose deux chaînes de certificats. Vérifier celle à courbes elliptiques (P-384) prend une dizaine de
// secondes à l'ESP32, et GitHub raccroche ; celle en RSA passe par le circuit de calcul de la puce. On demande donc
// le RSA, et l'échange de clés sur P-256. La vérification du certificat reste la même. En cas d'échec, l'essai
// suivant accepte tout ce que la bibliothèque connaît, au cas où GitHub abandonnerait le RSA.
bool tlsLeger = true;
extern "C" int __real_mbedtls_ssl_config_defaults(mbedtls_ssl_config *conf, int cote, int transport, int preset);
extern "C" int __wrap_mbedtls_ssl_config_defaults(mbedtls_ssl_config *conf, int cote, int transport, int preset) {
  static const int SUITES[] = {MBEDTLS_TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256, MBEDTLS_TLS_ECDHE_RSA_WITH_AES_256_GCM_SHA384, 0};
  static const mbedtls_ecp_group_id COURBES[] = {MBEDTLS_ECP_DP_SECP256R1, MBEDTLS_ECP_DP_NONE};
  int ret = __real_mbedtls_ssl_config_defaults(conf, cote, transport, preset);
  if (!ret && cote == MBEDTLS_SSL_IS_CLIENT) {
    mbedtls_ssl_conf_min_version(conf, MBEDTLS_SSL_MAJOR_VERSION_3, MBEDTLS_SSL_MINOR_VERSION_3);   // TLS 1.2 au moins
    if (tlsLeger) {
      mbedtls_ssl_conf_ciphersuites(conf, SUITES);
      mbedtls_ssl_conf_curves(conf, COURBES);
    }
  }
  return ret;
}

// Lit une adresse de l'API de GitHub. Renvoie le code HTTP, ou un nombre négatif si la réponse est inutilisable.
template <class Lit> int lireAdresse(const String &url, Lit &lit) {
  WiFiClientSecure client;
  client.setCACertBundle(CERTIFICATS);
  client.setHandshakeTimeout(20);
  HTTPClient http;
  http.setConnectTimeout(15000);
  http.setTimeout(15000);
  http.setUserAgent("fanal-esp32");
  if (!http.begin(client, url)) return -1;
  http.addHeader("Accept", "application/vnd.github+json");
  const int code = http.GET();
  if (code == 200) {
    Lecteur<Lit> lecteur(lit);
    if (http.writeToStream(&lecteur) < 0) { http.end(); return -100; }
  }
  http.end();
  return code;
}

int lireGithub(const char *depot, Compteur &compteur, int &demandes) {
  const String base = String("https://api.github.com/repos/") + depot;
  ChercheEtoiles etoiles;
  demandes = 1;
  int code = lireAdresse(base, etoiles);
  if (code != 200) return code;
  if (!etoiles.trouve) return -100;
  compteur.bilan.etoiles = etoiles.nombre;
  for (int page = 1; page <= 10; page++) {
    compteur.nouvellePage();
    demandes++;
    code = lireAdresse(base + "/releases?per_page=100&page=" + page, compteur);
    if (code != 200) return code;
    if (!compteur.complet()) return -100;
    if (compteur.versions < 100) break;
  }
  return code;
}

// Chaque projet a son échéance. GitHub accepte 60 demandes par heure : avec plusieurs projets, on espace d'autant.
void tacheReseau(void *) {
  struct Vu { char depot[101]; uint32_t quand, attente; int demandes; };
  static Vu vus[Reglages::MAX_DEPOTS] = {}, avant[Reglages::MAX_DEPOTS];
  static Lecture l;
  uint32_t dernierSucces = millis(), refus = 0;
  bool force = false;
  for (;;) {
    if (WiFi.status() != WL_CONNECTED) {
      enLigne = false;
      // Au-delà de 30 s sans réseau, on relance la connexion.
      for (int i = 0; i < 30 && WiFi.status() != WL_CONNECTED; i++) delay(1000);
      if (WiFi.status() != WL_CONNECTED) { Serial.println("Wi-Fi absent, nouvel essai"); WiFi.disconnect(); delay(200); WiFi.begin(); }
      dernierSucces = millis();
      continue;
    }
    if (!memoire.getBool("valide", false)) memoire.putBool("valide", true);
    // L'appli peut demander une lecture avant l'heure, mais jamais plus d'une par minute et par projet.
    if (ulTaskNotifyTake(pdTRUE, pdMS_TO_TICKS(1000))) force = true;
    if (refus && millis() - refus < PAUSE_REFUS) { dernierSucces = millis(); force = false; continue; }
    refus = 0;

    memcpy(avant, vus, sizeof avant);
    memset(vus, 0, sizeof vus);
    portENTER_CRITICAL(&verrou);
    for (int i = 0; i < Reglages::MAX_DEPOTS; i++) memcpy(vus[i].depot, depotsSuivis[i], sizeof vus[i].depot);
    portEXIT_CRITICAL(&verrou);
    int nb = 0, demandes = 0;
    for (Vu &v : vus) {
      if (!v.depot[0]) break;
      nb++;
      for (const Vu &a : avant) if (!strcmp(a.depot, v.depot)) v = a;
      demandes += v.demandes ? v.demandes : 2;
    }
    if (!nb) { enLigne = true; dernierSucces = millis(); force = false; continue; }
    const uint32_t ecart = max((uint32_t)reglages.intervalle, (uint32_t)(demandes * 60 / 50 + 1)) * MINUTE;
    // Un seul projet par passage : la liste a pu changer pendant la lecture.
    int choix = -1;
    for (int i = 0; i < nb && choix < 0; i++) {
      const Vu &v = vus[i];
      const uint32_t age = millis() - v.quand;
      if (!v.demandes || age >= (v.attente ? v.attente : ecart) || (force && age >= ECART_MIN && demandes * 2 < 50)) choix = i;
    }
    if (choix < 0) { force = false; continue; }

    Vu &v = vus[choix];
    Compteur compteur;
    const uint32_t depart = millis();
    strcpy(l.depot, v.depot);
    l.code = lireGithub(v.depot, compteur, v.demandes);
    l.bilan = compteur.bilan;
    Serial.printf("GitHub : %d, total %u, etoiles %u, %u ms, memoire libre %u\n", l.code, l.bilan.total, l.bilan.etoiles, (unsigned)(millis() - depart), ESP.getFreeHeap());
    v.quand = millis();
    v.attente = l.code == 200 ? 0 : l.code == 404 || l.code == 301 ? 30 * MINUTE : MINUTE;
    if (l.code < 0 && l.code != -100) tlsLeger = !tlsLeger;   // -100 : connexion bonne, réponse incomplète
    if (l.code == 403 || l.code == 429) refus = millis() | 1;
    if (l.code == 200 || l.code == 404 || l.code == 301 || refus) dernierSucces = millis();
    enLigne = l.code == 200 || l.code == 404 || l.code == 301;
    xQueueSend(resultats, &l, pdMS_TO_TICKS(5000));
    // Réseau présent mais rien ne passe depuis une heure : on repart de zéro.
    if (millis() - dernierSucces > 60 * MINUTE) ESP.restart();
  }
}

// ---------- Dialogue avec l'appli ----------
void enregistrerReglages() {
  static char s[1400];
  reglages.ecrire(s, sizeof s);
  memoire.putString("reglages", s);
}

uint8_t imagePerso[2048], logos[Scenes::NB_IA][200];
const char *const CLES_BILANS[Reglages::MAX_DEPOTS] = {"bilan0", "bilan1", "bilan2", "bilan3", "bilan4"};
const char *const CLES_LOGOS[Scenes::NB_IA] = {"logo0", "logo1"};

class Appli : public Protocole {
 public:
  Appli() : Protocole(::reglages, ::scenes) {}

  void suivre() {
    for (int n = 0; n < 512 && Serial.available(); n++) octet((char)Serial.read());
    // Enregistré une fois les curseurs lâchés : la mémoire flash s'use.
    if (modifie && millis() - modifie > 1500) { modifie = 0; enregistrerReglages(); }
    if (arret && millis() - arret > 300) ESP.restart();
    if (Update.isRunning() && millis() - majDate > 15000) { Update.abort(); scenes.avancement = -1; }   // le PC a disparu
  }

 protected:
  void envoyer(const char *s, size_t n) override { Serial.write((const uint8_t *)s, n); }
  void appliquer() override {
    modifie = millis() | 1;
    if (memcmp(depotsSuivis, reglages.depots, sizeof depotsSuivis)) {
      static Depots avant;
      static Garde gardes[Reglages::MAX_DEPOTS];
      int lus[Reglages::MAX_DEPOTS] = {};
      memcpy(avant, depotsSuivis, sizeof avant);
      memset(gardes, 0, sizeof gardes);
      for (int i = 0; i < reglages.nbDepots(); i++)
        for (int j = 0; j < Reglages::MAX_DEPOTS; j++)
          if (!strcmp(avant[j], reglages.depots[i])) { gardes[i] = connus[j]; lus[i] = codes[j]; }
      for (int i = 0; i < Reglages::MAX_DEPOTS; i++) {
        if (!memcmp(&gardes[i], &connus[i], sizeof gardes[i])) continue;
        if (gardes[i].depot[0]) memoire.putBytes(CLES_BILANS[i], &gardes[i], sizeof gardes[i]); else memoire.remove(CLES_BILANS[i]);
      }
      memcpy(connus, gardes, sizeof connus);
      memcpy(codes, lus, sizeof codes);
      scenes.ranger(avant);
      portENTER_CRITICAL(&verrou);
      memcpy(depotsSuivis, reglages.depots, sizeof depotsSuivis);
      portEXIT_CRITICAL(&verrou);
    }
    static uint8_t sens = 255, lum = 0, allume = 1, modele = 255;
    if (sens != reglages.retourne || modele != reglages.modele) ecranDemarrer();
    else if (ecranAdresse && (lum != reglages.luminosite || allume != reglages.allume))
      ecranCommande({0x81, reglages.luminosite, (uint8_t)(reglages.allume ? 0xAF : 0xAE)});
    modele = reglages.modele; sens = reglages.retourne; lum = reglages.luminosite; allume = reglages.allume;
  }
  void etat(char *s, size_t taille) override {
    const bool joint = WiFi.status() == WL_CONNECTED;
    char nom[70] = "";
    if (joint) Reglages::enHexa(WiFi.SSID().c_str(), nom, sizeof nom);
    int l = snprintf(s, taille, "version=" FANAL_VERSION " ecran=%d wifi=%d force=%d nom=%s enregistre=%d projets=", ecranAdresse != 0, joint, joint ? (int)WiFi.RSSI() : 0, nom, modifie == 0);
    for (int i = 0; i < reglages.nbDepots(); i++)
      l += snprintf(s + l, taille - l, "%s%s:%d:%lu:%lu", i ? "," : "", reglages.depots[i], codes[i], (unsigned long)connus[i].bilan.total, (unsigned long)connus[i].bilan.etoiles);
  }
  const char *wifi(const char *nom, const char *passe) override {
    Acces a;
    const bool ok = Coffre::deriver(nom, passe, a) && coffre.enregistrer(a);
    mbedtls_platform_zeroize(&a, sizeof a);
    if (!ok) return "enregistrement impossible";
    memoire.putBool("valide", false);
    return nullptr;
  }
  void visites(const Visites &v) override {
    static Visites gardees = {};
    if (!lues) { lues = true; if (memoire.isKey("visites") && memoire.getBytesLength("visites") == sizeof gardees) memoire.getBytes("visites", &gardees, sizeof gardees); }
    scenes.visiter(v);
    if (!memcmp(&v, &gardees, sizeof v)) return;   // la mémoire flash s'use : seulement si cela change
    gardees = v;
    memoire.putBytes("visites", &v, sizeof v);
  }
  void image128(const uint8_t *i) override {
    if (!i) { scenes.poserImage(nullptr); memoire.remove("image"); return; }
    memcpy(imagePerso, i, sizeof imagePerso);
    scenes.poserImage(imagePerso);
    memoire.putBytes("image", imagePerso, sizeof imagePerso);
  }

  void logo40(int q, const uint8_t *l) override {
    if (!l) { scenes.poserLogo(q, nullptr); memoire.remove(CLES_LOGOS[q]); return; }
    const bool neuf = memcmp(logos[q], l, sizeof logos[q]);
    memcpy(logos[q], l, sizeof logos[q]);
    scenes.poserLogo(q, logos[q]);
    if (neuf) memoire.putBytes(CLES_LOGOS[q], l, sizeof logos[q]);
  }

  // Le nouveau programme s'écrit dans l'autre moitié de la mémoire : la carte ne change qu'une fois l'empreinte vérifiée.
  const char *majDebut(uint32_t taille, const char *sha) override {
    if (taille < 100000 || strlen(sha) != 64) return "demande incorrecte";
    if (Update.isRunning()) Update.abort();
    if (!Update.begin(taille)) return "pas assez de place";
    strlcpy(majSha, sha, sizeof majSha);
    majTaille = taille; majRecu = 0; majDate = millis();
    mbedtls_sha256_init(&majCalcul);
    mbedtls_sha256_starts_ret(&majCalcul, 0);
    scenes.avancement = 0;
    return nullptr;
  }
  const char *majMorceau(uint32_t position, const uint8_t *o, int n) override {
    if (!Update.isRunning()) return "aucune mise a jour en cours";
    if (position + n == majRecu) return nullptr;   // déjà reçu : la réponse s'était perdue
    if (position != majRecu || majRecu + n > majTaille) return "morceau inattendu";
    if (Update.write((uint8_t *)o, n) != (size_t)n) return "ecriture impossible";
    mbedtls_sha256_update_ret(&majCalcul, o, n);
    majRecu += n; majDate = millis();
    scenes.avancement = majRecu * 100ull / majTaille;
    return nullptr;
  }
  const char *majFin() override {
    if (!Update.isRunning() || majRecu != majTaille) return "mise a jour incomplete";
    uint8_t h[32];
    char texte[65];
    mbedtls_sha256_finish_ret(&majCalcul, h);
    for (int i = 0; i < 32; i++) snprintf(texte + i * 2, 3, "%02x", h[i]);
    scenes.avancement = -1;
    if (strcmp(texte, majSha)) { Update.abort(); return "empreinte differente"; }
    return Update.end(true) ? nullptr : "programme refuse";
  }

  void actualiser() override { if (reseau) xTaskNotifyGive(reseau); }
  void redemarrer() override {
    if (modifie) enregistrerReglages();
    modifie = 0;
    arret = millis() | 1;
  }

 private:
  uint32_t modifie = 0, arret = 0;
  uint32_t majTaille = 0, majRecu = 0, majDate = 0;
  char majSha[65] = "";
  mbedtls_sha256_context majCalcul;
  bool lues = false;
};
Appli appli;

// ---------- Réglage du Wi-Fi depuis un téléphone ----------
String echapper(const String &s) {
  String r;
  for (char c : s) {
    if (c == '&') r += "&amp;"; else if (c == '<') r += "&lt;"; else if (c == '>') r += "&gt;";
    else if (c == '"') r += "&quot;"; else r += c;
  }
  return r;
}

const char PAGE_DEBUT[] =
  "<!doctype html><meta charset=utf-8><meta name=viewport content='width=device-width'>"
  "<title>Wi-Fi</title><style>body{font:17px sans-serif;max-width:22em;margin:2em auto;padding:0 1em;"
  "background:#1d2027;color:#eee}input,button{font:inherit;width:100%;box-sizing:border-box;padding:.7em;margin:.3em 0 1em;"
  "border-radius:8px;border:1px solid #555;background:#2a2e38;color:#eee}button{background:#ffd23f;color:#111;border:0}</style>"
  "<h2>Monitor Controller</h2>";

// Ne rend jamais la main : la carte redémarre une fois le Wi-Fi choisi.
void reglerWifi() {
  const bool dejaRegle = coffre.existe();
  anglais = reglages.langue;
  WiFi.mode(WIFI_STA);
  int n = WiFi.scanNetworks();
  String liste, wpa3 = "\n";
  for (int i = 0; i < n; i++) {
    if (WiFi.encryptionType(i) == WIFI_AUTH_OPEN || WiFi.encryptionType(i) == WIFI_AUTH_WEP) continue;
    if (WiFi.encryptionType(i) == WIFI_AUTH_WPA3_PSK) wpa3 += WiFi.SSID(i) + "\n";
    liste += "<option value=\"" + echapper(WiFi.SSID(i)) + "\">";
  }

  // Le code change à chaque fois et n'est visible que sur l'écran : le mot de passe du Wi-Fi circule chiffré.
  WiFi.mode(WIFI_AP);
  // 10 signes parmi 32, sans ceux qui se confondent (0/O, 1/I) : impossible à deviner en un temps utile.
  static const char SIGNES[] = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
  char code[11] = "";
  for (int i = 0; i < 10; i++) code[i] = SIGNES[esp_random() & 31];
  WiFi.softAP(NOM_POINT_ACCES, code, 1, 0, 1);     // un seul appareil à la fois
  delay(100);

  DNSServer dns;
  WebServer web(80);
  dns.start(53, "*", WiFi.softAPIP());
  uint32_t redemarrage = 0;
  web.on("/", [&] {
    web.send(200, "text/html", String(PAGE_DEBUT) +
      "<form method=post action=/ok><label>" + T("Réseau Wi-Fi (2,4 GHz)", "Wi-Fi network (2.4 GHz)") + "<input name=s list=r maxlength=32 required autocomplete=off></label>"
      "<datalist id=r>" + liste + "</datalist><label>" + T("Mot de passe", "Password") + "<input name=p type=password minlength=8 maxlength=63 required></label>"
      "<button>" + T("Enregistrer", "Save") + "</button></form>");
  });
  web.on("/ok", HTTP_POST, [&] {
    const String nom = web.arg("s"), passe = web.arg("p");
    const char *refus = nullptr;
    Acces a;
    if (!nom.length() || nom.length() > 32) refus = T("Nom du réseau incorrect.", "Incorrect network name.");
    else if (passe.length() < 8 || passe.length() > 63) refus = T("Le mot de passe doit faire de 8 à 63 caractères.", "The password must be 8 to 63 characters long.");
    else if (wpa3.indexOf("\n" + nom + "\n") >= 0) refus = T("Ce réseau n'accepte que le WPA3. Activez le mode WPA2/WPA3 sur la box.", "This network only accepts WPA3. Turn on WPA2/WPA3 mode on your router.");
    else if (!Coffre::deriver(nom.c_str(), passe.c_str(), a) || !coffre.enregistrer(a)) refus = T("Enregistrement impossible, recommencez.", "Could not save, please try again.");
    mbedtls_platform_zeroize(&a, sizeof a);
    if (refus) { web.send(400, "text/html", String(PAGE_DEBUT) + "<p>" + refus + "</p><a href=/ style='color:#ffd23f'>" + T("Retour", "Back") + "</a>"); return; }
    memoire.putBool("valide", false);
    web.send(200, "text/html", String(PAGE_DEBUT) + T("<p>C'est enregistré. L'écran redémarre et se connecte.</p>", "<p>Saved. The screen restarts and connects.</p>"));
    redemarrage = millis() | 1;
  });
  web.onNotFound([&] {                             // ouvre la page toute seule sur la plupart des téléphones
    web.sendHeader("Location", "http://192.168.4.1/");
    web.send(302, "text/plain", "");
  });
  web.begin();

  const uint32_t debut = millis();
  for (;;) {
    dns.processNextRequest();
    web.handleClient();
    appli.suivre();                                // le Wi-Fi peut aussi être choisi depuis l'appli
    memset(image, 0, sizeof image);
    titre(dejaRegle ? T("Wi-Fi introuvable", "Wi-Fi not found") : T("R\x7fglage du Wi-Fi", "Wi-Fi setup"));
    texte(0, 18, T("1. Rejoindre le Wi-Fi", "1. Join this Wi-Fi"));
    texte(10, 27, NOM_POINT_ACCES);
    char s[24];
    snprintf(s, sizeof s, "Code : %s", code);
    texte(10, 36, s);
    texte(0, 47, T("2. Ouvrir", "2. Open"));
    texte(10, 56, "http://192.168.4.1");
    ecranActualiser();
    if (redemarrage && millis() - redemarrage > 2000) ESP.restart();
    // Après 5 min sans personne : nouveau code, et nouvel essai de connexion si un réseau est déjà choisi.
    if (millis() - debut > 5 * MINUTE && !WiFi.softAPgetStationNum()) ESP.restart();
    delay(5);
  }
}

void setup() {
  Serial.setRxBufferSize(2048);
  Serial.setTxBufferSize(4096);                    // une image entière part sans retarder l'animation
  Serial.begin(VITESSE);
  pinMode(BOUTON, INPUT_PULLUP);
  // 200 kHz : plus sûr que 400 avec des fils volants, et on n'envoie que ce qui change.
  Wire.begin(ECRAN_SDA, ECRAN_SCL, 200000);
  delay(100);                                      // l'écran démarre en même temps que la carte
  memoire.begin("fanal", false);
  static char lus[1400];
  if (memoire.isKey("reglages") && memoire.getString("reglages", lus, sizeof lus)) reglages.appliquerTout(lus);
  memcpy(depotsSuivis, reglages.depots, sizeof depotsSuivis);
  ecranDemarrer();
  Serial.println(ecranAdresse ? "Ecran trouve" : "Ecran introuvable : verifier SDA (21) et SCL (22)");

  WiFi.persistent(false);
  const bool regler = memoire.getBool("regler", false);
  if (regler) memoire.remove("regler");            // après 5 min sans réponse, on retente la connexion
  Acces acces;
  const bool lisible = coffre.lire(acces);
  if (regler || !lisible) reglerWifi();

  for (int q = 0; q < Scenes::NB_IA; q++)
    if (memoire.isKey(CLES_LOGOS[q]) && memoire.getBytes(CLES_LOGOS[q], logos[q], sizeof logos[q]) == sizeof logos[q]) scenes.poserLogo(q, logos[q]);
  if (memoire.isKey("image") && memoire.getBytes("image", imagePerso, sizeof imagePerso) == sizeof imagePerso) scenes.poserImage(imagePerso);
  if (memoire.isKey("bilan")) memoire.remove("bilan");   // rangement de la version 1.0
  for (int i = 0; i < reglages.nbDepots(); i++) {
    static Garde g;
    if (!memoire.isKey(CLES_BILANS[i]) || memoire.getBytesLength(CLES_BILANS[i]) != sizeof g) continue;
    memoire.getBytes(CLES_BILANS[i], &g, sizeof g);
    if (strcmp(g.depot, reglages.depots[i])) continue;
    connus[i] = g;
    scenes.initial(i, g.bilan);
  }
  Visites visites;
  if (memoire.isKey("visites") && memoire.getBytesLength("visites") == sizeof visites && memoire.getBytes("visites", &visites, sizeof visites)) scenes.visiter(visites);
  resultats = xQueueCreate(Reglages::MAX_DEPOTS, sizeof(Lecture));
  WiFi.mode(WIFI_STA);
  WiFi.setAutoReconnect(true);
  WiFi.begin(acces.ssid, acces.cle);
  mbedtls_platform_zeroize(&acces, sizeof acces);
  // Priorité la plus basse : les calculs du HTTPS durent plusieurs secondes, et la tâche de repos doit garder
  // sa part de temps, sinon la surveillance interne croit la carte bloquée et la redémarre.
  xTaskCreatePinnedToCore(tacheReseau, "reseau", 12288, nullptr, tskIDLE_PRIORITY, &reseau, 0);
  enableLoopWDT();                                 // si l'animation se bloque, la carte redémarre
  scenes.demarrer(millis());
}

void loop() {
  static uint32_t appui = 0, image0 = 0;
  appli.suivre();

  // Réseau jamais joint : le mot de passe est sans doute faux, on repropose le réglage.
  if (millis() > 45000 && millis() < 60000 && WiFi.status() != WL_CONNECTED && !memoire.getBool("valide", false)) {
    memoire.putBool("regler", true);
    ESP.restart();
  }
  // BOOT maintenu 3 s : tout effacer et choisir un autre Wi-Fi.
  if (digitalRead(BOUTON) == HIGH) appui = 0;
  else if (!appui) appui = millis() | 1;
  else if (millis() - appui > 3000) { coffre.toutEffacer(); ESP.restart(); }

  static Lecture lue;
  if (xQueueReceive(resultats, &lue, 0))
    for (int i = 0; i < reglages.nbDepots(); i++) {
      if (strcmp(lue.depot, reglages.depots[i])) continue;   // retiré entre-temps
      codes[i] = lue.code;
      if (lue.code != 200) break;
      static Garde g;
      memset(&g, 0, sizeof g);
      strcpy(g.depot, lue.depot);
      g.bilan = lue.bilan;
      if (memcmp(&g, &connus[i], sizeof g)) {      // seulement en cas de changement : la mémoire flash s'use
        connus[i] = g;
        memoire.putBytes(CLES_BILANS[i], &g, sizeof g);
      }
      scenes.nouveauBilan(i, lue.bilan);
      break;
    }
  scenes.horsLigne = reglages.nbDepots() && !enLigne && millis() > MINUTE;

  if (millis() - image0 >= 33) {
    image0 = millis();
    scenes.dessiner(millis());
    ecranActualiser();
  }
  delay(1);
}

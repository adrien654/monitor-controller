// Accès Wi-Fi enregistré dans la carte.
// Le mot de passe n'est jamais conservé : on garde la clé WPA2 qui en est dérivée, valable pour ce seul réseau,
// et elle est chiffrée (AES-256-GCM) avec une clé propre à cette puce.
// Limite : qui possède la carte ET ce code source peut refaire le calcul. Seul le chiffrement matériel
// de l'ESP32 l'empêcherait, mais il est irréversible.
#pragma once
#include <Preferences.h>
#include <mbedtls/gcm.h>
#include <mbedtls/pkcs5.h>
#include <mbedtls/platform_util.h>
#include <nvs_flash.h>

struct Acces { char ssid[33]; char cle[65]; };     // cle : 64 chiffres hexadécimaux

class Coffre {
 public:
  explicit Coffre(Preferences &m) : memoire(m) {}

  bool existe() { return memoire.isKey("acces"); }

  // Calcul normalisé du WPA2 : PBKDF2-SHA1, 4096 tours, sel = nom du réseau.
  static bool deriver(const char *ssid, const char *passe, Acces &a) {
    memset(&a, 0, sizeof a);
    uint8_t brut[32];
    if (strlen(ssid) > 32 || !pbkdf2(MBEDTLS_MD_SHA1, passe, strlen(passe), (const uint8_t *)ssid, strlen(ssid), 4096, brut)) return false;
    strlcpy(a.ssid, ssid, sizeof a.ssid);
    for (int i = 0; i < 32; i++) snprintf(a.cle + i * 2, 3, "%02x", brut[i]);
    mbedtls_platform_zeroize(brut, sizeof brut);
    return true;
  }

  // À appeler radio allumée : c'est elle qui rend le générateur aléatoire imprévisible.
  bool enregistrer(const Acces &a) {
    Boite b;
    esp_fill_random(b.sel, sizeof b.sel);
    esp_fill_random(b.iv, sizeof b.iv);
    uint8_t cle[32];
    if (!clePuce(b.sel, cle)) return false;
    mbedtls_gcm_context g;
    mbedtls_gcm_init(&g);
    bool ok = !mbedtls_gcm_setkey(&g, MBEDTLS_CIPHER_ID_AES, cle, 256) &&
              !mbedtls_gcm_crypt_and_tag(&g, MBEDTLS_GCM_ENCRYPT, sizeof a, b.iv, sizeof b.iv, nullptr, 0,
                                         (const uint8_t *)&a, b.donnees, sizeof b.sceau, b.sceau);
    mbedtls_gcm_free(&g);
    mbedtls_platform_zeroize(cle, sizeof cle);
    return ok && memoire.putBytes("acces", &b, sizeof b) == sizeof b;
  }

  // Faux si rien n'est enregistré, si les données ont été modifiées ou si elles viennent d'une autre carte.
  bool lire(Acces &a) {
    Boite b;
    if (!existe() || memoire.getBytesLength("acces") != sizeof b) return false;
    memoire.getBytes("acces", &b, sizeof b);
    uint8_t cle[32];
    if (!clePuce(b.sel, cle)) return false;
    mbedtls_gcm_context g;
    mbedtls_gcm_init(&g);
    bool ok = !mbedtls_gcm_setkey(&g, MBEDTLS_CIPHER_ID_AES, cle, 256) &&
              !mbedtls_gcm_auth_decrypt(&g, sizeof a, b.iv, sizeof b.iv, nullptr, 0, b.sceau, sizeof b.sceau, b.donnees, (uint8_t *)&a);
    mbedtls_gcm_free(&g);
    mbedtls_platform_zeroize(cle, sizeof cle);
    a.ssid[32] = a.cle[64] = 0;
    return ok;
  }

  // Une simple suppression laisserait les anciennes données lisibles dans la mémoire flash : on efface toute la zone.
  void toutEffacer() {
    memoire.end();
    nvs_flash_deinit();
    nvs_flash_erase();
    nvs_flash_init();
    memoire.begin("fanal", false);
  }

 private:
  struct Boite { uint8_t sel[16], iv[12], sceau[16], donnees[sizeof(Acces)]; };
  Preferences &memoire;

  static bool pbkdf2(mbedtls_md_type_t type, const void *secret, size_t n, const uint8_t *sel, size_t ns, unsigned tours, uint8_t *sortie) {
    mbedtls_md_context_t c;
    mbedtls_md_init(&c);
    bool ok = !mbedtls_md_setup(&c, mbedtls_md_info_from_type(type), 1) &&
              !mbedtls_pkcs5_pbkdf2_hmac(&c, (const uint8_t *)secret, n, sel, ns, tours, 32, sortie);
    mbedtls_md_free(&c);
    return ok;
  }

  static bool clePuce(const uint8_t *sel, uint8_t *cle) {
    uint8_t secret[24] = "Fanal/1";
    esp_efuse_mac_get_default(secret + 18);        // numéro unique gravé dans la puce
    return pbkdf2(MBEDTLS_MD_SHA256, secret, sizeof secret, sel, 16, 5000, cle);
  }
};

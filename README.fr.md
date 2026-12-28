<h1 align="center">Monitor Controller</h1>
<p align="center">Les performances de votre PC, vos projets GitHub et quelques animations sur un petit écran OLED.</p>
<p align="center"><a href="README.md">English</a></p>

![Quelques pages](docs/pages.png)

## Ce que l'écran affiche

- **Votre PC, chaque seconde :** charge, températures et mémoire du processeur et de la carte graphique.
- **Jusqu'à cinq projets GitHub :** collez leurs liens. Leurs téléchargements, étoiles et versions passent à tour de rôle.
- **Une nouvelle étoile ?** Elle tombe du ciel sur l'écran, avec une notification Windows.
- **Bip, le petit robot,** prévient quand Claude Code ou Codex a fini, attend votre accord, ou travaille.
- **En français ou en anglais :** l'appli et l'écran, au choix dans **Paramètres**.
- **Et aussi :** les visites d'un site derrière Cloudflare, une image à vous, un message.

![L'appli](docs/appli.png)

## Matériel

- Une carte **ESP32** classique (type « DevKit », 4 Mo de mémoire).
- Un écran OLED en I2C :

| Écran | Puce | État |
|---|---|---|
| 0,96 pouce, 128 × 64 | SSD1306 | testé |
| 1,3 pouce, 128 × 64 | SH1106 | prévu, pas encore testé sur du vrai matériel |
| 0,91 pouce, 128 × 32 | SSD1306 | prévu, pas encore testé sur du vrai matériel |
| 2,42 pouces, 128 × 64 | SSD1309 | prévu, pas encore testé sur du vrai matériel |

Le type et la couleur (jaune et bleu, bleu, blanc, jaune, vert) se choisissent dans l'appli.

| Écran | Carte |
|---|---|
| GND | GND |
| VCC | 3V3 |
| SCL | GPIO 22 |
| SDA | GPIO 21 |

## Installation (Windows 10 ou 11)

1. Installez [Python](https://www.python.org/downloads/), puis : `pip install esptool`
2. Téléchargez `Monitor-Controller-installation.zip` et `Monitor-Controller.exe` depuis la page des [versions](../../releases/latest).
3. Décompressez le zip, branchez la carte en USB et lancez `installer.bat`.
4. Lancez `Monitor-Controller.exe`. Dans **Paramètres**, choisissez le Wi-Fi (2,4 GHz). Dans **GitHub**, collez un lien.

Ensuite, tout se met à jour depuis **Paramètres** : l'appli, puis l'écran, sans refaire ces étapes.

Windows peut afficher un avertissement au premier lancement, car l'appli n'est pas signée.

**Température du processeur :** Windows ne la donne pas. Lancez [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) avec son serveur web (port 8085), ou Core Temp. Le GPU est lu directement sur les cartes NVIDIA.

**Assistants :** l'onglet **Assistants** fournit le réglage à ajouter à Claude Code ou à Codex. Si ces programmes sont installés, leur icône est lue sur votre PC ; aucune n'est livrée avec l'appli.

**Votre propre personnage à la place de Bip :** posez `claude.png` ou `codex.png` dans un dossier `personnages`, à côté de `Monitor-Controller.exe`. C'est une image de 560 × 44 points, clair sur fond sombre, avec dix poses de 56 × 44 côte à côte : repos, yeux fermés, joie (2), travail (2), salut (2), marche (2). N'utilisez que des dessins dont vous avez le droit de vous servir.

## Vie privée et sécurité

- Aucune statistique, aucun compte, aucun serveur à nous.
- La carte n'ouvre aucun port une fois le Wi-Fi réglé. Elle lit seulement l'API publique de GitHub, en HTTPS vérifié.
- Le mot de passe du Wi-Fi n'est pas conservé : la carte garde la clé qui en est dérivée, chiffrée. Quelqu'un qui a la carte en main et ce code source peut toutefois retrouver cette clé.
- La clé Cloudflare, facultative, est chiffrée par Windows et n'est envoyée qu'à Cloudflare.
- Le texte de vos échanges avec un assistant n'est ni lu ni enregistré.
- Une mise à jour n'est installée que si son empreinte SHA-256 est celle annoncée par GitHub.

## Construire

```
cd carte && pio run                 # programme de la carte, à copier dans carte/monitor-controller.bin
cd appli && cargo build --release   # l'appli, qui contient carte/monitor-controller.bin
```

Sans carte : `outils/simulation.cpp` se compile sur PC. `FANAL_SIMU=chemin/simulation.exe` relie l'appli à cette carte simulée, y compris pour `cargo test`.

## Licence

[GPL-3.0](LICENSE). Composants tiers : [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
GitHub, Cloudflare, Claude et Codex appartiennent à leurs propriétaires ; ce projet n'est lié à aucun d'eux.

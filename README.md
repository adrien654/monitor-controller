<h1 align="center">Monitor Controller</h1>
<p align="center">Your PC's vitals, your GitHub projects and a few animations on a small OLED screen.</p>
<p align="center"><a href="README.fr.md">Français</a></p>

![Some of the pages](docs/pages.en.png)

## What it shows

- **Your PC, every second:** CPU and GPU load, temperatures and memory.
- **Up to five GitHub projects:** paste their links. Their downloads, stars and releases take turns on the screen.
- **A new star?** It falls from the sky on the screen, with a Windows notification.
- **Bip, the little robot,** tells you when Claude Code or Codex is done, needs your approval, or is working.
- **In English or French:** both the app and the screen, your choice in **Settings**.
- **Also:** visits of a site behind Cloudflare, a picture of your own, a message.

![The app](docs/appli.en.png)

## Hardware

- A classic **ESP32** board (DevKit style, 4 MB of flash).
- An I2C OLED screen:

| Screen | Chip | Status |
|---|---|---|
| 0.96 inch, 128 × 64 | SSD1306 | tested |
| 1.3 inch, 128 × 64 | SH1106 | supported, not yet tested on real hardware |
| 0.91 inch, 128 × 32 | SSD1306 | supported, not yet tested on real hardware |
| 2.42 inch, 128 × 64 | SSD1309 | supported, not yet tested on real hardware |

Pick the type and the colour (yellow and blue, blue, white, yellow, green) in the app.

Wiring: GND to GND, VCC to 3V3, SCL to GPIO 22, SDA to GPIO 21.

## Install (Windows 10 or 11)

1. Install [Python](https://www.python.org/downloads/), then run `pip install esptool`.
2. Download `Monitor-Controller-installation.zip` and `Monitor-Controller.exe` from the [latest release](../../releases/latest).
3. Unzip, plug the board in over USB and run `installer.bat`.
4. Run `Monitor-Controller.exe`. Under **Settings**, choose the Wi-Fi (2.4 GHz). Under **GitHub**, paste a link.

From then on, everything updates from **Settings**: the app, then the screen.

Windows may show a warning the first time, because the app is not signed.

**CPU temperature:** Windows does not expose it. Run [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) with its web server (port 8085), or Core Temp. NVIDIA GPUs are read directly.

**Assistants:** the **Assistants** tab gives you the hook settings to add to Claude Code or Codex. If those programs are installed, their icon is read from your own PC; none is shipped with the app.

**Your own character instead of Bip:** put `claude.png` or `codex.png` in a `personnages` folder next to `Monitor-Controller.exe`. It is a 560 × 44 picture, light on dark, with ten 56 × 44 poses side by side: idle, eyes closed, joy (2), working (2), waving (2), walking (2). Only use drawings you are allowed to use.

## Privacy and security

- No analytics, no account, no server of ours.
- The board opens no port once the Wi-Fi is set. It only reads GitHub's public API, over verified HTTPS.
- The Wi-Fi password is not kept: the board stores the key derived from it, encrypted. Someone holding the board and this source code could still recover that key.
- The optional Cloudflare key is encrypted by Windows and only ever sent to Cloudflare.
- What you write to an assistant is neither read nor stored.
- An update is installed only if its SHA-256 matches the one GitHub reports.

## Build

```
cd carte && pio run                 # board firmware, to copy to carte/monitor-controller.bin
cd appli && cargo build --release   # the app, which embeds carte/monitor-controller.bin
```

No board? `outils/simulation.cpp` builds on a PC. `FANAL_SIMU=path/simulation.exe` connects the app to that simulated board, `cargo test` included.

## Licence

[GPL-3.0](LICENSE). Third-party components: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
GitHub, Cloudflare, Claude and Codex belong to their owners; this project is not affiliated with any of them.

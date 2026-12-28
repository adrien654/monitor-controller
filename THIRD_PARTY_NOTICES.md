# Composants tiers / Third-party components

## Carte / Board firmware (carte/monitor-controller.bin, installation/*.bin)

- Arduino core for the ESP32, LGPL-2.1-or-later, https://github.com/espressif/arduino-esp32
- ESP-IDF, Apache-2.0, https://github.com/espressif/esp-idf (FreeRTOS, MIT ; lwIP, BSD-3-Clause ; Mbed TLS, Apache-2.0 ; wpa_supplicant, BSD-3-Clause)
- carte/src/certificats.bin : autorités de certification de Mozilla / Mozilla CA certificates, MPL-2.0
- Police 5x7 / 5x7 font : adaptée de / adapted from Adafruit GFX, BSD-2-Clause, Copyright (c) 2012 Adafruit Industries

## Appli / App (Monitor-Controller.exe)

| Bibliothèque / Crate | Version | Licence |
|---|---|---|
| [ab_glyph](https://crates.io/crates/ab_glyph) | 0.2.33 | Apache-2.0 |
| [ab_glyph_rasterizer](https://crates.io/crates/ab_glyph_rasterizer) | 0.1.10 | Apache-2.0 |
| [adler2](https://crates.io/crates/adler2) | 2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| [ahash](https://crates.io/crates/ahash) | 0.8.17 | MIT OR Apache-2.0 |
| [arboard](https://crates.io/crates/arboard) | 3.7.0 | MIT OR Apache-2.0 |
| [autocfg](https://crates.io/crates/autocfg) | 1.5.2 | Apache-2.0 OR MIT |
| [bitflags](https://crates.io/crates/bitflags) | 2.13.2 | MIT OR Apache-2.0 |
| [block-buffer](https://crates.io/crates/block-buffer) | 0.10.4 | MIT OR Apache-2.0 |
| [bytemuck](https://crates.io/crates/bytemuck) | 1.25.2 | Zlib OR Apache-2.0 OR MIT |
| [bytemuck_derive](https://crates.io/crates/bytemuck_derive) | 1.12.1 | Zlib OR Apache-2.0 OR MIT |
| [byteorder-lite](https://crates.io/crates/byteorder-lite) | 0.1.0 | Unlicense OR MIT |
| [cc](https://crates.io/crates/cc) | 1.16.0 | MIT OR Apache-2.0 |
| [cfg-if](https://crates.io/crates/cfg-if) | 1.0.5 | MIT OR Apache-2.0 |
| [cfg_aliases](https://crates.io/crates/cfg_aliases) | 0.2.2 | MIT |
| [clipboard-win](https://crates.io/crates/clipboard-win) | 5.5.1 | BSL-1.0 |
| [color_quant](https://crates.io/crates/color_quant) | 1.1.0 | MIT |
| [cpufeatures](https://crates.io/crates/cpufeatures) | 0.2.17 | MIT OR Apache-2.0 |
| [crc32fast](https://crates.io/crates/crc32fast) | 1.5.6 | MIT OR Apache-2.0 |
| [crossbeam-channel](https://crates.io/crates/crossbeam-channel) | 0.5.17 | MIT OR Apache-2.0 |
| [crossbeam-utils](https://crates.io/crates/crossbeam-utils) | 0.8.23 | MIT OR Apache-2.0 |
| [crypto-common](https://crates.io/crates/crypto-common) | 0.1.7 | MIT OR Apache-2.0 |
| [cursor-icon](https://crates.io/crates/cursor-icon) | 1.2.0 | MIT OR Apache-2.0 OR Zlib |
| [digest](https://crates.io/crates/digest) | 0.10.7 | MIT OR Apache-2.0 |
| [displaydoc](https://crates.io/crates/displaydoc) | 0.2.7 | MIT OR Apache-2.0 |
| [document-features](https://crates.io/crates/document-features) | 0.2.12 | MIT OR Apache-2.0 |
| [dpi](https://crates.io/crates/dpi) | 0.1.2 | Apache-2.0 AND MIT |
| [ecolor](https://crates.io/crates/ecolor) | 0.33.3 | MIT OR Apache-2.0 |
| [eframe](https://crates.io/crates/eframe) | 0.33.3 | MIT OR Apache-2.0 |
| [egui](https://crates.io/crates/egui) | 0.33.3 | MIT OR Apache-2.0 |
| [egui-winit](https://crates.io/crates/egui-winit) | 0.33.3 | MIT OR Apache-2.0 |
| [egui_glow](https://crates.io/crates/egui_glow) | 0.33.3 | MIT OR Apache-2.0 |
| [emath](https://crates.io/crates/emath) | 0.33.3 | MIT OR Apache-2.0 |
| [embed-resource](https://crates.io/crates/embed-resource) | 3.0.12 | MIT |
| [epaint](https://crates.io/crates/epaint) | 0.33.3 | MIT OR Apache-2.0 |
| [epaint_default_fonts](https://crates.io/crates/epaint_default_fonts) | 0.33.3 | (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0 |
| [equivalent](https://crates.io/crates/equivalent) | 1.0.3 | Apache-2.0 OR MIT |
| [error-code](https://crates.io/crates/error-code) | 3.4.1 | BSL-1.0 |
| [fax](https://crates.io/crates/fax) | 0.2.7 | MIT |
| [fdeflate](https://crates.io/crates/fdeflate) | 0.3.7 | MIT OR Apache-2.0 |
| [find-msvc-tools](https://crates.io/crates/find-msvc-tools) | 0.1.18 | MIT OR Apache-2.0 |
| [flate2](https://crates.io/crates/flate2) | 1.1.11 | MIT OR Apache-2.0 |
| [form_urlencoded](https://crates.io/crates/form_urlencoded) | 1.2.3 | MIT OR Apache-2.0 |
| [generic-array](https://crates.io/crates/generic-array) | 0.14.7 | MIT |
| [getrandom](https://crates.io/crates/getrandom) | 0.4.4 | MIT OR Apache-2.0 |
| [gif](https://crates.io/crates/gif) | 0.14.2 | MIT OR Apache-2.0 |
| [gl_generator](https://crates.io/crates/gl_generator) | 0.14.0 | Apache-2.0 |
| [glow](https://crates.io/crates/glow) | 0.16.0 | MIT OR Apache-2.0 OR Zlib |
| [glutin](https://crates.io/crates/glutin) | 0.32.3 | Apache-2.0 |
| [glutin-winit](https://crates.io/crates/glutin-winit) | 0.5.0 | MIT |
| [glutin_egl_sys](https://crates.io/crates/glutin_egl_sys) | 0.7.1 | Apache-2.0 |
| [glutin_wgl_sys](https://crates.io/crates/glutin_wgl_sys) | 0.6.1 | Apache-2.0 |
| [half](https://crates.io/crates/half) | 2.7.1 | MIT OR Apache-2.0 |
| [hashbrown](https://crates.io/crates/hashbrown) | 0.17.2 | MIT OR Apache-2.0 |
| [icu_collections](https://crates.io/crates/icu_collections) | 2.4.0 | Unicode-3.0 |
| [icu_locale_core](https://crates.io/crates/icu_locale_core) | 2.4.0 | Unicode-3.0 |
| [icu_normalizer](https://crates.io/crates/icu_normalizer) | 2.4.0 | Unicode-3.0 |
| [icu_normalizer_data](https://crates.io/crates/icu_normalizer_data) | 2.4.0 | Unicode-3.0 |
| [icu_properties](https://crates.io/crates/icu_properties) | 2.4.0 | Unicode-3.0 |
| [icu_properties_data](https://crates.io/crates/icu_properties_data) | 2.4.0 | Unicode-3.0 |
| [icu_provider](https://crates.io/crates/icu_provider) | 2.4.0 | Unicode-3.0 |
| [idna](https://crates.io/crates/idna) | 1.1.0 | MIT OR Apache-2.0 |
| [idna_adapter](https://crates.io/crates/idna_adapter) | 1.2.2 | Apache-2.0 OR MIT |
| [image](https://crates.io/crates/image) | 0.25.10 | MIT OR Apache-2.0 |
| [image-webp](https://crates.io/crates/image-webp) | 0.2.5 | MIT OR Apache-2.0 |
| [indexmap](https://crates.io/crates/indexmap) | 2.15.0 | Apache-2.0 OR MIT |
| [itoa](https://crates.io/crates/itoa) | 1.0.19 | MIT OR Apache-2.0 |
| [jobserver](https://crates.io/crates/jobserver) | 0.1.36 | MIT OR Apache-2.0 |
| [keyboard-types](https://crates.io/crates/keyboard-types) | 0.7.0 | MIT OR Apache-2.0 |
| [khronos_api](https://crates.io/crates/khronos_api) | 3.1.0 | Apache-2.0 |
| [libc](https://crates.io/crates/libc) | 0.2.192 | MIT OR Apache-2.0 |
| [libloading](https://crates.io/crates/libloading) | 0.8.9 | ISC |
| [litemap](https://crates.io/crates/litemap) | 0.8.3 | Unicode-3.0 |
| [litrs](https://crates.io/crates/litrs) | 1.1.0 | MIT OR Apache-2.0 |
| [lock_api](https://crates.io/crates/lock_api) | 0.4.14 | MIT OR Apache-2.0 |
| [log](https://crates.io/crates/log) | 0.4.35 | MIT OR Apache-2.0 |
| [memchr](https://crates.io/crates/memchr) | 2.8.4 | Unlicense OR MIT |
| [memoffset](https://crates.io/crates/memoffset) | 0.9.1 | MIT |
| [miniz_oxide](https://crates.io/crates/miniz_oxide) | 0.8.9 | MIT OR Zlib OR Apache-2.0 |
| [miniz_oxide](https://crates.io/crates/miniz_oxide) | 0.9.1 | MIT OR Zlib OR Apache-2.0 |
| [moxcms](https://crates.io/crates/moxcms) | 0.8.2 | BSD-3-Clause OR Apache-2.0 |
| [muda](https://crates.io/crates/muda) | 0.17.2 | Apache-2.0 OR MIT |
| [nohash-hasher](https://crates.io/crates/nohash-hasher) | 0.2.0 | Apache-2.0 OR MIT |
| [num-traits](https://crates.io/crates/num-traits) | 0.2.19 | MIT OR Apache-2.0 |
| [once_cell](https://crates.io/crates/once_cell) | 1.21.4 | MIT OR Apache-2.0 |
| [owned_ttf_parser](https://crates.io/crates/owned_ttf_parser) | 0.25.3 | Apache-2.0 |
| [parking_lot](https://crates.io/crates/parking_lot) | 0.12.5 | MIT OR Apache-2.0 |
| [parking_lot_core](https://crates.io/crates/parking_lot_core) | 0.9.12 | MIT OR Apache-2.0 |
| [percent-encoding](https://crates.io/crates/percent-encoding) | 2.3.2 | MIT OR Apache-2.0 |
| [pin-project-lite](https://crates.io/crates/pin-project-lite) | 0.2.19 | Apache-2.0 OR MIT |
| [png](https://crates.io/crates/png) | 0.18.1 | MIT OR Apache-2.0 |
| [potential_utf](https://crates.io/crates/potential_utf) | 0.1.6 | Unicode-3.0 |
| [proc-macro2](https://crates.io/crates/proc-macro2) | 1.0.112 | MIT OR Apache-2.0 |
| [profiling](https://crates.io/crates/profiling) | 1.0.18 | MIT OR Apache-2.0 |
| [pxfm](https://crates.io/crates/pxfm) | 0.2.4 | BSD-3-Clause OR Apache-2.0 |
| [quick-error](https://crates.io/crates/quick-error) | 2.0.1 | MIT/Apache-2.0 |
| [quote](https://crates.io/crates/quote) | 1.0.47 | MIT OR Apache-2.0 |
| [raw-window-handle](https://crates.io/crates/raw-window-handle) | 0.6.2 | MIT OR Apache-2.0 OR Zlib |
| [rfd](https://crates.io/crates/rfd) | 0.15.4 | MIT |
| [rustc_version](https://crates.io/crates/rustc_version) | 0.4.1 | MIT OR Apache-2.0 |
| [scopeguard](https://crates.io/crates/scopeguard) | 1.2.0 | MIT OR Apache-2.0 |
| [semver](https://crates.io/crates/semver) | 1.0.28 | MIT OR Apache-2.0 |
| [serde](https://crates.io/crates/serde) | 1.0.230 | MIT OR Apache-2.0 |
| [serde_core](https://crates.io/crates/serde_core) | 1.0.230 | MIT OR Apache-2.0 |
| [serde_derive](https://crates.io/crates/serde_derive) | 1.0.230 | MIT OR Apache-2.0 |
| [serde_json](https://crates.io/crates/serde_json) | 1.0.157 | MIT OR Apache-2.0 |
| [serde_spanned](https://crates.io/crates/serde_spanned) | 1.1.3 | MIT OR Apache-2.0 |
| [serialport](https://crates.io/crates/serialport) | 4.10.1 | MPL-2.0 |
| [sha2](https://crates.io/crates/sha2) | 0.10.9 | MIT OR Apache-2.0 |
| [shlex](https://crates.io/crates/shlex) | 2.0.1 | MIT OR Apache-2.0 |
| [simd-adler32](https://crates.io/crates/simd-adler32) | 0.3.10 | MIT |
| [smallvec](https://crates.io/crates/smallvec) | 1.16.7 | MIT OR Apache-2.0 |
| [smol_str](https://crates.io/crates/smol_str) | 0.2.2 | MIT OR Apache-2.0 |
| [stable_deref_trait](https://crates.io/crates/stable_deref_trait) | 1.2.1 | MIT OR Apache-2.0 |
| [static_assertions](https://crates.io/crates/static_assertions) | 1.1.0 | MIT OR Apache-2.0 |
| [syn](https://crates.io/crates/syn) | 2.0.119 | MIT OR Apache-2.0 |
| [syn](https://crates.io/crates/syn) | 3.0.10 | MIT OR Apache-2.0 |
| [synstructure](https://crates.io/crates/synstructure) | 0.14.0 | MIT |
| [thiserror](https://crates.io/crates/thiserror) | 2.0.24 | MIT OR Apache-2.0 |
| [thiserror-impl](https://crates.io/crates/thiserror-impl) | 2.0.24 | MIT OR Apache-2.0 |
| [tiff](https://crates.io/crates/tiff) | 0.11.3 | MIT |
| [tinystr](https://crates.io/crates/tinystr) | 0.8.5 | Unicode-3.0 |
| [toml](https://crates.io/crates/toml) | 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 |
| [toml_datetime](https://crates.io/crates/toml_datetime) | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 |
| [toml_parser](https://crates.io/crates/toml_parser) | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 |
| [toml_writer](https://crates.io/crates/toml_writer) | 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 |
| [tracing](https://crates.io/crates/tracing) | 0.1.45 | MIT |
| [tracing-core](https://crates.io/crates/tracing-core) | 0.1.37 | MIT |
| [tray-icon](https://crates.io/crates/tray-icon) | 0.21.3 | MIT OR Apache-2.0 |
| [ttf-parser](https://crates.io/crates/ttf-parser) | 0.25.1 | MIT OR Apache-2.0 |
| [typenum](https://crates.io/crates/typenum) | 1.20.1 | MIT OR Apache-2.0 |
| [unicode-ident](https://crates.io/crates/unicode-ident) | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| [unicode-segmentation](https://crates.io/crates/unicode-segmentation) | 1.14.0 | MIT OR Apache-2.0 |
| [url](https://crates.io/crates/url) | 2.5.9 | MIT OR Apache-2.0 |
| [utf8_iter](https://crates.io/crates/utf8_iter) | 1.1.0 | Apache-2.0 OR MIT |
| [utf_types](https://crates.io/crates/utf_types) | 1.0.0 | Apache-2.0 OR MIT |
| [version_check](https://crates.io/crates/version_check) | 0.9.5 | MIT/Apache-2.0 |
| [vswhom](https://crates.io/crates/vswhom) | 0.1.0 | MIT |
| [vswhom-sys](https://crates.io/crates/vswhom-sys) | 0.1.3 | MIT |
| [web-time](https://crates.io/crates/web-time) | 1.1.0 | MIT OR Apache-2.0 |
| [webbrowser](https://crates.io/crates/webbrowser) | 1.2.9 | MIT OR Apache-2.0 |
| [weezl](https://crates.io/crates/weezl) | 0.1.12 | MIT OR Apache-2.0 |
| [windows](https://crates.io/crates/windows) | 0.62.2 | MIT OR Apache-2.0 |
| [windows-collections](https://crates.io/crates/windows-collections) | 0.3.2 | MIT OR Apache-2.0 |
| [windows-core](https://crates.io/crates/windows-core) | 0.62.2 | MIT OR Apache-2.0 |
| [windows-future](https://crates.io/crates/windows-future) | 0.3.2 | MIT OR Apache-2.0 |
| [windows-implement](https://crates.io/crates/windows-implement) | 0.60.2 | MIT OR Apache-2.0 |
| [windows-interface](https://crates.io/crates/windows-interface) | 0.59.3 | MIT OR Apache-2.0 |
| [windows-link](https://crates.io/crates/windows-link) | 0.2.1 | MIT OR Apache-2.0 |
| [windows-numerics](https://crates.io/crates/windows-numerics) | 0.3.1 | MIT OR Apache-2.0 |
| [windows-result](https://crates.io/crates/windows-result) | 0.4.1 | MIT OR Apache-2.0 |
| [windows-strings](https://crates.io/crates/windows-strings) | 0.5.1 | MIT OR Apache-2.0 |
| [windows-sys](https://crates.io/crates/windows-sys) | 0.52.0 | MIT OR Apache-2.0 |
| [windows-sys](https://crates.io/crates/windows-sys) | 0.59.0 | MIT OR Apache-2.0 |
| [windows-sys](https://crates.io/crates/windows-sys) | 0.60.2 | MIT OR Apache-2.0 |
| [windows-sys](https://crates.io/crates/windows-sys) | 0.61.2 | MIT OR Apache-2.0 |
| [windows-targets](https://crates.io/crates/windows-targets) | 0.52.6 | MIT OR Apache-2.0 |
| [windows-targets](https://crates.io/crates/windows-targets) | 0.53.5 | MIT OR Apache-2.0 |
| [windows-threading](https://crates.io/crates/windows-threading) | 0.2.1 | MIT OR Apache-2.0 |
| [windows_x86_64_msvc](https://crates.io/crates/windows_x86_64_msvc) | 0.52.6 | MIT OR Apache-2.0 |
| [windows_x86_64_msvc](https://crates.io/crates/windows_x86_64_msvc) | 0.53.1 | MIT OR Apache-2.0 |
| [winit](https://crates.io/crates/winit) | 0.30.13 | Apache-2.0 |
| [winnow](https://crates.io/crates/winnow) | 1.0.5 | MIT |
| [winreg](https://crates.io/crates/winreg) | 0.56.0 | MIT |
| [writeable](https://crates.io/crates/writeable) | 0.6.4 | Unicode-3.0 |
| [xml-rs](https://crates.io/crates/xml-rs) | 0.8.29 | MIT |
| [yoke](https://crates.io/crates/yoke) | 0.8.4 | Unicode-3.0 |
| [yoke-derive](https://crates.io/crates/yoke-derive) | 0.8.4 | Unicode-3.0 |
| [zerocopy](https://crates.io/crates/zerocopy) | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |
| [zerocopy-derive](https://crates.io/crates/zerocopy-derive) | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |
| [zerofrom](https://crates.io/crates/zerofrom) | 0.1.8 | Unicode-3.0 |
| [zerofrom-derive](https://crates.io/crates/zerofrom-derive) | 0.1.8 | Unicode-3.0 |
| [zerotrie](https://crates.io/crates/zerotrie) | 0.2.5 | Unicode-3.0 |
| [zerovec](https://crates.io/crates/zerovec) | 0.11.9 | Unicode-3.0 |
| [zerovec-derive](https://crates.io/crates/zerovec-derive) | 0.11.7 | Unicode-3.0 |
| [zlib-rs](https://crates.io/crates/zlib-rs) | 0.6.10 | Zlib |
| [zmij](https://crates.io/crates/zmij) | 1.0.23 | MIT |
| [zune-core](https://crates.io/crates/zune-core) | 0.5.6 | MIT OR Apache-2.0 OR Zlib |
| [zune-jpeg](https://crates.io/crates/zune-jpeg) | 0.5.19 | MIT OR Apache-2.0 OR Zlib |

## Logo de GitHub / GitHub logo

The GitHub mark shown on the screen's GitHub pages comes from [Octicons](https://github.com/primer/octicons) (MIT, Copyright (c) GitHub Inc.). It is a trademark of GitHub, Inc., used unmodified, only to show that those pages display data from GitHub. This project is neither made nor endorsed by GitHub.

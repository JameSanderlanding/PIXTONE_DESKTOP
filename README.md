# PIXTONE

<div align="center">
  <img src="docs/readme/hero.svg" width="100%" alt="PIXTONE — a local-first music player for desktop">
</div>

<p align="center">
  <img alt="Rust 2021" src="https://img.shields.io/badge/RUST-2021-0A0A0A?style=flat-square&labelColor=0A0A0A&logo=rust&logoColor=FF3B30">
  <img alt="eframe egui" src="https://img.shields.io/badge/EFRAME-EGUI_0.29-0A0A0A?style=flat-square&labelColor=0A0A0A">
  <img alt="rodio symphonia" src="https://img.shields.io/badge/RODIO-SYMPHONIA-0A0A0A?style=flat-square&labelColor=0A0A0A">
  <img alt="Windows, Linux" src="https://img.shields.io/badge/PLATFORM-WINDOWS_%7C_LINUX-0A0A0A?style=flat-square&labelColor=0A0A0A">
  <img alt="Six languages" src="https://img.shields.io/badge/LANGUAGES-6-0A0A0A?style=flat-square&labelColor=0A0A0A">
  <img alt="No telemetry" src="https://img.shields.io/badge/TELEMETRY-0-0A0A0A?style=flat-square&labelColor=0A0A0A">
  <img alt="MIT License" src="https://img.shields.io/badge/LICENSE-MIT-FF3B30?style=flat-square">
</p>

<p align="center">
  <b>A local-first music player for the desktop — quiet, sharp, and yours.</b><br>
  <sub>No account · no cloud · no ads · no analytics</sub>
</p>

PIXTONE plays the music stored on your computer. Just a folder, a queue and an interface built around dots, segments and pixels. Nothing is uploaded anywhere: network access is used only for optional lyrics, cover lookup and the online catalog.

<p align="center">
  <code>19 RUST FILES</code> · <code>16,425 LINES</code> · <code>6 LANGUAGES</code> · <code>0 TRACKERS</code> · <code>14.3 MB EXE</code>
</p>

<p align="center">
  <a href="https://github.com/JameSanderlanding/PIXTONE/releases/latest"><img alt="Download the latest release" src="https://img.shields.io/badge/DOWNLOAD-RELEASE-FF3B30?style=for-the-badge"></a>
</p>

## 01 — Screenshots

<table>
  <tr>
    <td align="center" width="33%">
      <img src="docs/1.png" alt="Library" width="320"><br>
      <sub><b>01</b> · LIBRARY</sub>
    </td>
    <td align="center" width="33%">
      <img src="docs/2.png" alt="Player" width="320"><br>
      <sub><b>02</b> · PLAYER</sub>
    </td>
    <td align="center" width="33%">
      <img src="docs/3.png" alt="Lyrics" width="320"><br>
      <sub><b>03</b> · LYRICS</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="33%">
      <img src="docs/4.png" alt="Themes" width="320"><br>
      <sub><b>04</b> · THEMES</sub>
    </td>
    <td align="center" width="33%">
      <img src="docs/5.png" alt="Licenses" width="320"><br>
      <sub><b>05</b> · LICENSE</sub>
    </td>
    <td align="center" width="33%">
      <img src="docs/6.png" alt="Settings" width="320"><br>
      <sub><b>06</b> · SETTINGS</sub>
    </td>
  </tr>
</table>


---

## 02 — What's new in 2.1.1
**Quote images.** Saved quotes can be rendered as a 1080×1080 image with the album cover, the quote, the artist and the track title — pick a font and a size, then save the PNG anywhere.

**Readable lyrics.** Scrolling the lyrics no longer fights the follow mode: it pauses while you read and resumes after 10 seconds of idle or when the current line reaches where you stopped.

---

## 03 — Features

| Feature | Details |
| --- | --- |
| **Local-first library** | Music stays on your device |
| **Folder scanning** | MP3, FLAC, OGG, AAC and more |
| **Online catalog** | Search and stream, history kept locally |
| **Playlists and favorites** | Offline SQLite storage; rename, describe, cover |
| **Albums** | Grouped by tags, featured artists merged |
| **Sorting** | Five modes, filter dialog, persistent |
| **Multi-select** | Bulk select, delete |
| **Own images** | Covers from your disk |
| **Lyrics** | Synced LRC, quotes, quote images |
| **Smart cover art** | Genius, Deezer, iTunes, per-track refresh |
| **Themes** | Six presets, custom palettes, text export and import |
| **Custom typography** | Built-in fonts plus your own, three roles |
| **Sound tuning** | EQ, bass, reverb, speed, custom presets |
| **Six languages** | Switch on the fly |
| **Pixel dissolve toasts** | Tap to dismiss |
| **Licenses** | Built-in third-party notices |
| **Lightweight and private** | No trackers, no ads |

---

## 04 — Tech stack

| Layer | Technology |
| --- | --- |
| **Language** | Rust 2021 |
| **UI** | eframe / egui 0.29, custom design system |
| **Playback** | rodio, symphonia decoders, own DSP chain |
| **Async** | std threads + channels |
| **Images** | image crate, ab_glyph for text rendering |
| **Networking** | ureq, rustls |
| **Storage** | rusqlite (bundled SQLite), JSON prefs |
| **Tags** | lofty |
| **Build** | Cargo, release profile `opt-level = 2` |

---

## 05 — Architecture

```
main.rs
  └── PixtonApp (state-driven UI, egui)
        ├── screens    — library, albums, favorites, playlist, player
        ├── player     — playback controls and sound window
        ├── dialogs    — editors, covers, lyrics, quote image, licenses
        ├── settings   — theme, fonts, language, about/licenses
        └── widgets    — design system and reusable UI

PixtonApp ── Db (SQLite) ── tracks, playlists, lyrics, quotes
     ├── metadata  ── Genius / Deezer / iTunes, LRCLIB / lyrics.ovh
     ├── query_text ── query cleaning, scoring, transliteration
     ├── quote_card ── 1080×1080 quote image renderer
     ├── audio/source ── decoder and player
     └── dsp ── equalizer, bass, reverb
```

The app has no backend and no network dependency for local playback. Network access is used only for optional lyrics, cover lookup and the online catalog.

---

## 06 — Project structure

```
src/
├── main.rs         # entry point, diagnostics, font installation
├── app.rs          # app state, actions, preferences
├── screens.rs      # library, albums, favorites, playlist, player screens
├── player.rs       # playback UI and sound window
├── dialogs.rs      # editors, covers, lyrics, quote image
├── settings.rs     # settings pages, themes, fonts, licenses
├── widgets.rs      # design system
├── data.rs         # SQLite database and models
├── metadata.rs     # lyrics and cover providers
├── query_text.rs   # search query building and scoring
├── quote_card.rs   # quote image renderer
├── audio.rs        # player and stream
├── eq_source.rs    # DSP source wrapper
├── dsp.rs          # equalizer, bass, reverb
├── online.rs       # online catalog client
├── i18n.rs         # translations for six languages
└── theme.rs        # palettes and presets
```

---

## 07 — Build

Requirements:

- Rust toolchain (stable)
- Windows or Linux

```
cargo build --release
```

The binary is produced at:

```
target/release/pixton.exe
```

---

## 08 — Diagnostics

Hidden modes for checking things without the GUI:

```
pixton.exe --covers-report [ids]      # cover lookup over the library
pixton.exe --covers-debug "Artist|Title"
pixton.exe --lyrics-report [ids]      # lyrics lookup over the library
pixton.exe --quote-card "quote|Title|Artist|cover.png|out.png"
```

Reports are written to `%APPDATA%\Pixton\`.

---

## 09 — Third-party licenses

Fonts — Doto, Pixelify Sans, Space Grotesk — are licensed under the **SIL Open Font License 1.1**.

Libraries are licensed under **MIT** (eframe/egui, rodio, symphonia, lofty, rusqlite, image, ureq, rustls) and **Apache License 2.0** (ab_glyph).

Full license texts are bundled in `assets/licenses/` and available inside the app under **Settings → About → Licenses**.

---

## 10 — Disclaimer

PIXTONE is a player for music you already own and is intended for **personal, non-commercial use only**. Track metadata, lyrics and cover art fetched from third-party services belong to their respective owners and are used only for local display. The project is not affiliated with any music service or brand.

---

## 11 — License

Released under the **MIT License**. See [LICENSE](LICENSE).

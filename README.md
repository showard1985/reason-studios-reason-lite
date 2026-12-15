<h1 align="center">Reason Studios Reason Lite - Entry-Level DAW and Rack Workstation for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-f59e0b?style=flat" alt="Version 2026"></p>

<p align="center"><i>Reason Studios Reason Lite - Windows DAW, rack workflow, beginner music software, single rack sketching</i></p>

<p align="center"><img src="./assets/cover.png" alt="Reason Studios Reason Lite on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Windows Install Guide</h2>

<p align="center">
  <a href="https://showard1985.github.io/reason-studios-reason-lite/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a compact rack view toggle in the Options menu that keeps the instrument and effect slots visible on 1366x768 displays.
* Fixed a crash when dragging a saved `.reasonpatch` file from Explorer into an empty rack slot.
* Improved audio buffer handling so the default 512-sample setting no longer produces dropouts on USB 2.0 interfaces.
* Removed the deprecated Rewire panel from the Window menu, since Rewire hosting is no longer part of the Lite tier.
* Updated the bundled ReDrum and Subtractor factory presets to the newer patch format used by Reason 13 sessions.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 13.2.1 | 2025-11-18 | Compact rack view, drag-and-drop patch fix, preset refresh |
| 13.2.0 | 2025-09-30 | New browser search field, MIDI clock sync fix, CPU metering |
| 13.1.2 | 2025-07-14 | Fixed export dialog freeze, faster project load, ASIO list refresh |
| 13.1.0 | 2025-05-06 | Undo history depth raised, mixer channel naming, tooltip cleanup |
| 13.0.3 | 2025-03-19 | First Lite build on Reason 13 engine, session compatibility fixes |

## Core features
​
* Single rack with up to eight device slots for instruments and effects.
* Built-in instruments including Subtractor, Malstrom, ReDrum, and Redrum-style pattern sequencing.
* Two effect slots per channel in the Lite mixer, with send routing to two return buses.
* MIDI input from any connected keyboard controller, with on-screen keyboard fallback.
* Audio recording and playback at 44.1, 48, and 96 kHz through Windows Audio or ASIO drivers.
* Export to WAV, AIFF, and MP3 from the File menu, plus stereo mixdown to a single file.
* Loop-based sequencer with quantization, snap-to-grid, and per-clip velocity editing.
* Reason project files saved as `.reason` documents that open in full Reason installations.

## Migration from previous versions

Sessions saved in Reason 12 Lite open directly in 13.x, but the Rewire panel and its associated routing entries are gone, so any project that relied on Rewire to a host DAW will load with those connections dropped. The preference file moved from `%APPDATA%\Propellerhead Software\Reason` to `%APPDATA%\Reason Studios\Reason`, and the older folder is read only once on first launch.
​
Before upgrading, copy your `Reason` folder from the old `Propellerhead Software` path to a backup location, then install 13.2.1 and let it import settings on first run. After the import completes, open each saved project, confirm that instrument patches resolved from the new factory library path, and re-select your audio interface under Edit > Preferences > Audio if the ASIO device list appears empty.

## FAQ

### Can Reason Lite sessions be opened in the full version of Reason?

Yes, `.reason` documents created in Lite open in full Reason without conversion. Devices beyond the eight-slot Lite limit are simply unavailable until you own the full license, and the session is not modified on save.

### Does Reason Lite support third-party VST plugins?

No, the Lite tier loads only the bundled Reason devices and Rack Extensions purchased from the Reason Studios shop. VST and VST3 hosting requires a full Reason license.

### Why does my controller show up but not send notes?
​
Check that the controller is enabled under Edit > Preferences > MIDI, and confirm the correct input port is selected rather than the controller's secondary or virtual port. Some keyboards expose two MIDI ports and only one carries note data.

### Can I keep working on a project while an export is running?

No, mixdown and WAV export block editing until they finish. Export to a temporary folder if you plan to continue editing, then move the rendered file afterward.

## Notes
​
Reason, Reason Lite, Subtractor, Malstrom, and ReDrum are trademarks of Reason Studios AB. Windows is a trademark of Microsoft Corporation. Version numbers and dates shown here reflect published release notes for the Lite tier and may differ by region or distribution channel.

<!-- m:50e47f636c -->


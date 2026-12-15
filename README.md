<h1 align="center">Ohm Studio Pro - Modular Synth Rack for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-f59e0b?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Ohm Studio Pro - modular synth rack, patch matrix routing, step sequencer, macro controls</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ohm Studio Pro on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Grab the Installer</h2>
​
<p align="center">
  <a href="https://bhaveshaslan19.github.io/ohm-studio-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a matrix snapshot browser that stores up to 32 routing states per patch and recalls them from the Patch Matrix toolbar.
* Fixed step sequencer lanes dropping the last step when a pattern was saved and reloaded at 96 kHz.
* Improved macro learn timing so a single MIDI CC sweep now maps without double-triggering on most controller drivers.
* Removed the legacy VST2 scanner from the Plug-in Manager, leaving VST3 and CLAP scanning only.
* Updated the bundled ASIO wrapper to version 2.4.0, which shortens device enumeration when switching audio interfaces.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | Macro learn fixes, matrix snapshot browser, ASIO 2.4.0 |
| 2026.1 | 2026-01-15 | Step sequencer warp lanes, CLAP support, faster patch load |
| 2025.4.1 | 2025-11-06 | Hotfix for matrix feedback loops, MIDI clock drift correction |
| 2025.4 | 2025-10-22 | New filter modules, per-lane swing, VST3 scan rewrite |
| 2025.3 | 2025-08-19 | Patch browser search, undo history depth raised |

## Core features

* Route audio and modulation between modules through a grid-based patch matrix with drag-and-drop cable assignment.
* Program up to 16 step sequencer lanes with per-lane length, swing and direction settings.
* Assign drawable macro knobs to any module parameter, with one MIDI CC per macro.
* Run any module chain as an insert effect or a send return inside the same rack window.
* Save and reload racks as `.ohmrack` patch files with all routing, macros and sequencer state intact.
* Render any lane or module output to WAV via the offline bounce dialog, including tails and loop repeats.
* Host VST3 and CLAP plug-ins alongside native modules, with latency compensation reported to the audio engine.
* Undo and redo history across routing, parameter and sequencer edits in a single session.

## Migration from previous versions

Version 2026.2 drops VST2 scanning and moves persisted patch data from the 2025.x format to the 2026 format. Existing `.ohmrack` files open and are converted on first save, but any rack that depends on a VST2 plug-in will load that slot empty until the plug-in is swapped for a VST3 or CLAP build. The settings folder moved from `%APPDATA%\OhmStudio` to `%APPDATA%\Ohm Studio Pro`, and scan caches are rebuilt automatically on first launch.
​
Before upgrading, open the Patch Browser and use File > Export Backup to write a `.ohmbak` archive of your racks, macros and plugin scan list. Install 2026.2 over the previous version, then run Tools > Import Legacy Settings once and point it at `%APPDATA%\OhmStudio` so your device mappings and macro assignments carry over. Keep the `.ohmbak` file until you have confirmed every rack loads correctly.

## FAQ

### Do patches saved in 2025.4 load in 2026.2 without conversion?

They load directly. Conversion happens on save, and a converted patch will no longer open in 2025.x builds, so keep an untouched copy if you still need the older version.

### What happens to my VST2 plug-in slots after the VST2 scanner was removed?

Each VST2 slot loads empty and is flagged in the rack with a missing-plug-in marker. Route around it, then replace it with the VST3 or CLAP version of the same plug-in.

### Can I recall macro positions as part of a step sequencer pattern?

Yes. Macro positions are stored per snapshot in the matrix snapshot browser, and a lane can be set to fire a snapshot on a given step rather than only recalling from the toolbar.

### What is the `.ohmbak` file and where is it written?
​
It is a single archive of your racks, macro mappings and scan list, written to the location you choose in the Export Backup dialog. Import Legacy Settings reads from it or from an old settings folder.

## Notes

Windows is a trademark of Microsoft Corporation. VST is a trademark of Steinberg Media Technologies GmbH; CLAP is developed by the CLAP audio plug-in association. Ohm Studio Pro is an independent product and is not affiliated with or endorsed by these vendors.

<!-- m:fd57a4d41f -->


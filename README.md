# LarpedChimera

**LarpedChimera** is a personal fork of [LarpCity](https://github.com/larpcity/larp) (`larp`). It follows LarpCity's `main` branch and adds a small set of changes aimed at one kind of setup:

- an **NVIDIA RTX 50-series** card using **DLSS with Streamline frame generation**,
- a **21:9 ultrawide** display,
- **even frame pacing** over peak frame rate,
- mixed **controller and mouse/keyboard** play.

It is a chimera in the plain sense: LarpCity's code, a number of LarpCity pull requests that are still open, a few pieces from other forks, and some work of our own. Everything stays under LarpCity's licence (GPL-3.0-or-later), and every borrowed commit keeps its author.

> **Downloads.** The [Releases page](../../releases) has an update zip with the fork's `larp.exe` and replacement shaders, built for any 64-bit PC. It is not a full package: see [What you need](#what-you-need) for the rest, and extract it over an existing [LarpCity](https://github.com/larpcity/larp/releases) NVIDIA install (see the release notes for the steps). No game files are included; you need your own copy of the game. You can also build it yourself ([Building from Source](#building-from-source)). For setup help, bug reports about the layer itself, and everything not listed below, go to [LarpCity](https://github.com/larpcity/larp).
>
> **Tested on one PC.** These changes are checked on a single Windows 11 machine (RTX 5080, Ryzen 7 5800X3D, 3440x1440; details under [What was measured](#what-was-measured)). Nothing here is tested on AMD or Intel cards, on Linux, or on 16:9 displays beyond what LarpCity already tests.

Current base: LarpCity `main` at [`2ac0e640`](https://github.com/larpcity/larp/commit/2ac0e640) (2026-12-11), which includes LarpCity's v1.3.1 release line. The default branch is `larpedchimera`.

## What you need

The download here is an update, not a full package. It holds `larp.exe` and the `shader-replace` folder only; everything else comes from LarpCity or from you.

### Needed in every case

| What | Where it comes from |
|---|---|
| **A working LarpCity install** (the Windows NVIDIA FULL package). It supplies the launcher scripts and the runtime files this build loads from `bin\`: `D3D12\` (Microsoft's Direct3D 12 runtime), `dlss\`, `streamline\`, `fsr\` and the Visual C++ runtime DLLs. | [LarpCity releases](https://github.com/larpcity/larp/releases) |
| **Your own copy of the game's files**, set up the way LarpCity's guide describes. | you |
| **Windows 10 or 11, 64-bit.** | |
| **Both parts of the update together**: `larp.exe` and `shader-replace` are built as a pair. Replace both, not one. | this fork's release zip |
| **Visual C++ 2015-2022 x64 runtime**, only if Windows reports `MSVCP140.dll` or `VCRUNTIME140.dll` missing. | [Microsoft](https://aka.ms/vs/17/release/vc_redist.x64.exe) |

The first start after the update rebuilds every pipeline. On the test system that took about 46 minutes once; later starts took about a minute.

### Needed for each feature

| Feature | What it needs |
|---|---|
| **DLSS upscaling** | An NVIDIA RTX card and `bin\dlss\nvngx_dlss.dll` (in the LarpCity package). |
| **DLSS frame generation through Streamline** | An RTX 40 or RTX 50 card; the `bin\streamline\` folder (`sl.interposer.dll`, `sl.dlss_g.dll`, `sl.reflex.dll`, `sl.pcl.dll`, `sl.common.dll`, `nvngx_dlssg.dll`); `$env:LARP_FG_BACKEND = 'streamline'` in `bin\launch.ps1`; and *Hardware-accelerated GPU scheduling* switched on in Windows' graphics settings. |
| **Dynamic Multi Frame Generation** | Everything in the row above, an **RTX 50** card and a recent NVIDIA driver (tested with 621.47). Set the target under `F10` → **Frames**, or `fg_dynamic` in `settings.ini`. |
| **Dynamic mode on an RTX 40** (untested) | The same, plus `$env:LARP_MFG_UNLOCKER = '1'` in `bin\launch.ps1`. If NVIDIA's software refuses the dynamic mode, the fixed multiplier is used. |
| **Frame cap and smooth frame pacing** | Nothing extra. |
| **Ultrawide HUD** | A 21:9 or wider display at its native resolution. |
| **HDR** | An HDR display with HDR switched on in Windows (`Win+Alt+B`), and `$env:LARP_HDR = '1'`. |
| **DualSense trigger effects and light bar** | A DualSense over USB or Bluetooth, and **no** `SDL3.dll` in `bin\` (they are sent by larp's own reader, which runs only without it). |
| **Other controllers** (Switch Pro, 8BitDo, generic pads) | `SDL3.dll` in `bin\`, from the [SDL releases](https://github.com/libsdl-org/SDL/releases). Optional; Xbox pads and DualSense work without it. |
| **Keep-awake, raw mouse thread, shadow-caster retention** | Nothing extra; on by default. |

## What this fork adds

### Our own work

| Change | Where to find it |
|---|---|
| **Dynamic Multi Frame Generation.** DLSS frame generation picks its multiplier from moment to moment to reach a target frame rate, instead of a fixed 2x/3x/4x. Needs the Streamline backend, an RTX 50 card and a recent driver; elsewhere the fixed multiplier stays. On an RTX 40 card with LarpCity's frame generation unlocker on (`LARP_MFG_UNLOCKER=1`) the dynamic mode is asked for as well, and the fixed multiplier is used if NVIDIA's software refuses it; this path is untested. | `F10` → **Frames** → *Dynamic frame generation target* (`fg_dynamic`, `LARP_FG_DYNAMIC`) |
| **Menu rows for the frame cap and frame pacing** (see below), changeable while the game runs. | `F10` → **Frames** → *Frame cap*, *Frame pacing*, *Frame pacing hold* |
| **Pacing lets go when a scene gets lighter.** When the map or a menu opens over the world, smooth pacing drops its limit at once instead of over several seconds. | automatic with *Frame pacing* = smooth |
| **A controller keeps the screen awake.** Windows does not count a game controller as the user being there, so the display could go to sleep during controller-only play. While a pad is in use the display and PC are kept awake; two minutes after it is put down, Windows' own timers apply again. | automatic (`LARP_KEEP_AWAKE=0` turns it off) |

### Now part of LarpCity

Earlier versions of this fork carried these ahead of LarpCity's `main`. They are in LarpCity itself now, so they are no longer a difference: the screen-effect switches (vignette, film grain, lens flares), the FOV settings, the weather fix, the v1.3.1 mouse, keyboard and DualSense trigger fixes, a close request ending the game, and pull requests #3431, #3531, #3562, #4409 and #4681.

Three early merges were dropped in favour of LarpCity's own code: #4872 and #3527 (LarpCity now has its own handling for taking the mouse back and for mouse buttons) and #3145 (closed at LarpCity without being merged).

### From other forks

| Change | From |
|---|---|
| **Frame cap and smooth frame pacing.** The game's frames are held to the time they have lately taken, so they arrive at one even rate and frame generation shows less judder. Off by default here. | [RicerBoy/DropItLikeItsHot](https://github.com/RicerBoy/DropItLikeItsHot) (larp-dilih 1.3) |
| **The crosshair stays centred** when the radar sits at the screen edge on an ultrawide display (`LARP_HUD_GROUP=old` restores the old rule). | DropItLikeItsHot |
| **Raw mouse input on its own thread**: mouse reports are taken as they arrive instead of once a frame with the game's window messages, for an even camera turn at a steady frame rate. Written for this fork's own mouse code (`LARP_MOUSE_RAW_THREAD=0` turns it off). | [skuza-oss/vodka](https://github.com/skuza-oss/vodka) v0.5.3 |
| **Shadow-caster pipelines kept ready**: depth-only pipelines stay in memory once made, including ones no earlier session drew, under the existing low-memory guard. Helps PCs that cannot keep every pipeline resident (`LARP_KEEP_SHADOW_CASTERS=0` turns it off). | [skuza-oss/vodka](https://github.com/skuza-oss/vodka) v0.6.0 |
| **DLSS pre-exposure guard**: a pre-exposure that is not finite or not above zero counts as 1. | [skuza-oss/vodka](https://github.com/skuza-oss/vodka) v0.5.2 |

### LarpCity pull requests merged ahead of time

These were open (or closed unmerged) at LarpCity when they were merged here. They are their authors' work; if LarpCity merges them, they simply stop being a difference.

| Area | Pull requests |
|---|---|
| **Ultrawide HUD** | [#3167](https://github.com/larpcity/larp/pull/3167) ultrawide HUD, pause menu, map, loading screens and world markers |
| **Frame generation** | [#3362](https://github.com/larpcity/larp/pull/3362) motion vectors follow the camera through fast turns · [#5193](https://github.com/larpcity/larp/pull/5193) DLSS-G told where the picture is when it has bars |
| **Picture fixes** | [#3096](https://github.com/larpcity/larp/pull/3096) ray-traced local shadow atlas · [#1418](https://github.com/larpcity/larp/pull/1418) purple-outline shader math · [#2018](https://github.com/larpcity/larp/pull/2018) opt-in `LARP_MIP_BIAS` |
| **Performance** | [#1965](https://github.com/larpcity/larp/pull/1965) radix-sort shader replacement · [#1700](https://github.com/larpcity/larp/pull/1700) bytecode decoded once · [#1403](https://github.com/larpcity/larp/pull/1403) idle staging arenas capped · [#3746](https://github.com/larpcity/larp/pull/3746) pager spin-loop backoff · [#3635](https://github.com/larpcity/larp/pull/3635) threaded texture detiling |
| **Audio** | [#2458](https://github.com/larpcity/larp/pull/2458) XMA decoding on two workers · [#3858](https://github.com/larpcity/larp/pull/3858) Opus decode and convolution off the audio thread |

## What was measured

### Test system

| Part | What was used |
|---|---|
| Graphics card | NVIDIA GeForce RTX 5080 (16 GB), driver 621.47 |
| Processor | AMD Ryzen 7 5800X3D (build flag `-C target-cpu=znver3`) |
| Memory | 64 GB |
| Display | 3440x1440 (21:9), HDR on, borderless fullscreen |
| System | Windows 11 (build 26300), hardware GPU scheduling on |

### Game settings during the runs

| Setting | Value |
|---|---|
| Upscaler | DLSS Quality: rendered at 2288x960, shown at 3440x1440 |
| Frame generation | DLSS through the Streamline backend, Dynamic Multi Frame Generation with a target of 75 frames shown a second |
| Reflex | on |
| Game frame rate setting | 60 |

### Method

Each run starts the game, waits until every shader pipeline is loaded at the main menu, loads the same save into the open world, waits 40 seconds, and then records about 150 seconds with no input. The figures are the medians of the layer's own five-second log samples. They time the **game's own frames, before frame generation**: the frame rate shown on screen is higher, and how evenly Streamline places the generated frames is not captured. The scene drew about 10,000 to 11,000 draw calls a frame with the card around 70 to 85 % busy. Each line is one run unless it says otherwise, so differences of a frame a second or so are within run-to-run variation.

### Results

| Setup | Game fps | Median frame | 95th pct | 99th pct | Median frame-to-frame change |
|---|---|---|---|---|---|
| LarpCity `main` plus the pull requests above (before pacing was added) | 28.0 | 35.4 ms | 40.2 ms | 42.4 ms | 2.80 ms |
| This fork, frame pacing off (two runs) | 28.2 and 29.7 | 35.3 and 33.6 ms | 39.2 and 38.0 ms | 41.5 and 40.4 ms | 2.20 and 2.50 ms |
| This fork, smooth pacing, hold 90 | 24.8 | 40.8 ms | 44.0 ms | 45.4 ms | 0.55 ms |
| This fork, smooth pacing, hold 60 (two runs) | 28.6 and 28.9 | 35.0 and 35.2 ms | 38.4 and 37.8 ms | 41.2 and 41.2 ms | 1.10 and 0.65 ms |

**What it shows on this system:** smooth pacing at hold 60 kept the frame rate of unpaced play and cut the median frame-to-frame change from about 2.5 ms to about 1 ms. Hold 90 was the most even but cost about four game frames a second. A different card, processor or scene will give different numbers.

---

*Everything below is LarpCity's own README, unchanged.*

---

# LarpCity (`larp`)

[![CI](https://github.com/larpcity/larp/actions/workflows/ci.yml/badge.svg)](https://github.com/larpcity/larp/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/larpcity/larp?label=latest%20stable)](https://github.com/larpcity/larp/releases/latest)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)

**LarpCity** is a modified version of VIctory, a
compatibility layer that runs an Xbox Series title natively on Windows from
files the user supplies. LarpCity is its own project: it is not CNF's original `larp` ("CNF-Larp", the base it started from, see [Credits](#credits-contributors--license)) and not one of the other forks (`larp-amd`, `VIda-LARP`, `larp-amd-linux`, Darner, ...). A current LarpCity build shows `LarpCity vX.Y.Z` after the game's title in the window's title bar (LarpCity releases before v1.2.4 showed `larp NN fps` with no version; a build you compile yourself shows `LarpCity dev`) and writes a `LarpCity ... larp build vX.Y.Z` line to its log at start. The program and its files keep their names: `larp.exe`, the `Larp\` folder, `settings.ini` and every `LARP_*` variable.

**This repository contains no game files, code or assets.** You need your own
copy of the game. It is not affiliated with or endorsed by the game's
developer or publisher.

> **Questions, Saves & Setup Help:** Use **[GitHub Discussions (Q&A)](https://github.com/larpcity/larp/discussions)** or join **[Fluxer](https://fluxer.gg/AIsq2bg7)** (keep **GitHub Issues** for bug reports with `zip-logs`).
>
> **Want to Help Review or Contribute?** Read **[CONTRIBUTING.md](CONTRIBUTING.md)** and check the **[Maintainer & Triage Call (#909)](https://github.com/larpcity/larp/discussions/909)**.
>
> **Radicle P2P Mirror (backup if GitHub is unavailable):** **`rad:z2nvNqdyYH5xcH1zYiBKDdUS7C2cn`** — browse on **[app.radicle.xyz](https://app.radicle.xyz/nodes/iris.radicle.xyz/rad:z2nvNqdyYH5xcH1zYiBKDdUS7C2cn)** or clone directly via `rad clone rad:z2nvNqdyYH5xcH1zYiBKDdUS7C2cn` / `git clone https://iris.radicle.xyz/z2nvNqdyYH5xcH1zYiBKDdUS7C2cn.git`.

---

## Documentation Hub

| Guide | What It Covers |
|---|---|
| **[Releases — Which One Do I Download?](docs/releases.md)** | Stable vs AMD channels, FULL vs UPDATE zips, updating without recompiling shaders, verifying SHA-256 |
| **[Setup, Quick Start & Save Migration](docs/setup-and-quickstart.md)** | Required `Larp\` folder structure, `nv-profile`, VRAM presets (`series-s` vs `series-x`), laptop iGPU fix, save transfers, AmericasLauncher, larp Launcher, [MFG Unlocker + Streamline](docs/setup-and-quickstart.md#6-mfg-unlocker-and-streamline-dlss-frame-generation) |
| **[Troubleshooting, Exit Codes & Crash Offsets](docs/troubleshooting-and-crashes.md)** | Instant fixes for `-2005270523`, `-1073741819` (AMD), `-1073740791` (`WaterTarget`), `-2147483645` (`+0x3e42541`, `+0x247af2d`, etc.) |
| **[Controls, Mouse & Keyboard, DualSense & Mods](docs/controls-and-input.md)** | Raw Input mouse capture, default PC action-game keys, custom [`controls.example.ini`](docs/controls.example.ini), native DualSense USB/BT, `mods\` loader |
| **[Community FAQ (Q&A)](docs/faq.md)** | Why RAM/FPS is better (UMA), Ray Tracing & resolution defaults, 5–10 min 8 GB crash fix, Profile Inspector `victory.exe` mistake, building from source |
| **[Frame Generation](docs/frame-generation.md)** | Which generator works on which card, and the OptiScaler + MFG Unlocker setup for RTX 20/30 (2x–6x; method by maraciuca and ProcyonVan) |
| **[CLI & Environment Variables Reference](docs/environment-variables.md)** | Every `larp.exe` command and `LARP_*` environment switch |

---

## <a name="original-stock-source-vs-enhanced-fork"></a>Original Stock Source (CNF) vs. LarpCity

Both the **untouched original `larp` release (`1c2a608`)** and **LarpCity** (our enhanced build, the one this README describes) are preserved in this repository:

| Version | Branch / Release | Direct Source ZIP |
|---|---|---|
| **LarpCity (Recommended)** | [`main`](https://github.com/larpcity/larp/tree/main) / [**Latest Release**](https://github.com/larpcity/larp/releases/latest) | [Download LarpCity Source (.zip)](https://github.com/larpcity/larp/archive/refs/heads/main.zip) |
| **Original Stock `larp` by CNF (`1c2a608`)** | [`stock-original`](https://github.com/larpcity/larp/tree/stock-original) branch / `v1c2a608-stock-original` git tag (archive — not on the Releases page) | [Download Stock Source (.zip)](https://github.com/larpcity/larp/archive/refs/tags/v1c2a608-stock-original.zip) |

---

## 5-Step Quick Start

> **Easiest:** Download the **FULL** zip for your platform: **Windows NVIDIA** users should start with the [**latest Stable release**](https://github.com/larpcity/larp/releases/latest); **Windows AMD Radeon** and **Linux/Proton** users should check the [**Releases page**](https://github.com/larpcity/larp/releases) for their platform's latest build, including pre-releases. See [release channels](docs/releases.md#channels) before choosing a package. The FULL zip is the complete ready-to-run `Larp\` folder (`configure.cmd`, `series-s.cmd`, `series-x.cmd`, `bin\larp.exe`, `bin\dlss\`, `bin\fsr\`, `bin\D3D12\`, `bin\shader-replace\`). This is LarpCity's complete package: no CNF base package or files from another fork are needed. Extract it, run `configure.cmd` once (point it at your own game folder), then `series-x.cmd` / `series-s.cmd`. The smaller **UPDATE** zip is only for people who already have a working `Larp\` folder; use the UPDATE package for the same platform and follow that release's update instructions and shader/pipeline cache notes.

1. **Extract the FULL release zip** (or, if updating, extract the UPDATE zip over your existing `Larp\` folder).
2. **Run `configure.cmd`** and select your unpacked game folder (containing `game_scarlett_master.exe` and `.rpf` files).
3. **NVIDIA GPUs — Set Shader Heap once.** In File Explorer, Shift-right-click the extracted folder containing `configure.cmd` and select **Copy as path**. Open **Windows PowerShell as Administrator**, type `cd -LiteralPath ` (including the space), paste the quoted folder path, and press Enter. From that folder run:
   ```powershell
   .\bin\larp.exe nv-profile --mb 2048
   ```
   Use `--mb 1024` for 8–10 GB VRAM cards. Run `.\bin\larp.exe nv-profile` from the same folder to check the setting.
4. **Laptops / CPUs with Integrated Graphics:** Go to **Windows Settings > System > Display > Graphics**, add `Larp\bin\larp.exe`, and set it to **High Performance** (your dedicated GPU).
5. **Launch via `series-s.cmd`** (recommended for 8–12 GB VRAM) or **`series-x.cmd`** (16 GB+ VRAM). **Wait for the shader compilation counter at the top of the window to reach 100%** — keyboard, mouse, and controller input are intentionally held until compilation finishes!

---

## Fast Self-Diagnosis (Most Common Issues)

*(Full details and register/offset tables in **[docs/troubleshooting-and-crashes.md](docs/troubleshooting-and-crashes.md)**.)*

| Symptom / Error | Cause & Fix |
|---|---|
| **`exit -2005270523`** (`0x887A0005` after loading screen) | **GPU Device Removed.** On NVIDIA, run `& "C:\path\to\Larp\bin\larp.exe" nv-profile --mb 2048` (or `1024`) from **Admin PowerShell**. On 8 GB cards, use `series-s.cmd` and leave `stream_budget` unset in `options.ini` and, if you use F10's new look (Menu style = new), Memory → Memory budgets → Streaming budget = default (automatic — see the [setup guide](docs/setup-and-quickstart.md)'s table; a manual value replaces the automatic one and can never raise the title's budget; not yet measured on 8 GB hardware); on 10 GB cards `stream_budget = 2500` remains the manual starting point; on 12 GB cards use the 12 GB row in the [setup guide](docs/setup-and-quickstart.md) (`3000` when using Series X). |
| **`exit -1073741819`** (`0xC0000005` on **AMD RX 9060 XT / 9070 / 9070 XT**) | If the fault is in **`amdxc64.dll`** during shader compilation, update to the newest **Windows AMD** package from the **AMD Radeon [Test]** pre-release and clear `Larp\cache` before relaunching. See [release channels](docs/releases.md#channels). |
| **`exit -1073740791`** (`WaterTarget: no host copy`) | **Wrong GPU or out of VRAM.** Force `Larp\bin\larp.exe` to **High Performance** in Windows Graphics Settings (fixes laptops/iGPUs), launch `series-s.cmd`, and on 8 GB cards leave `stream_budget` unset in `options.ini` and, if you use F10's new look (Menu style = new), Memory → Memory budgets → Streaming budget = default (automatic — see the [setup guide](docs/setup-and-quickstart.md)'s table; a manual value replaces the automatic one and can never raise the title's budget — on cards under 8 GiB a manual lower value may still be needed, below the automatic value for that card). |
| **`exit -2147483645`** (`+0x3e42541` in `crashes.log` after title screen) | **Missing texture DB file.** Verify `<game_dir>\data\ttdb\graphics\ttdb_graphics.ttpf` (`34,411,776` bytes) exists — incomplete game dumps sometimes omit the `graphics\` subfolder. |
| **`exit -2147483645`** (`+0x247af2d` at `System Init`, Frame 0) | **Custom output resolution assert.** **Fixed in [v4+](https://github.com/larpcity/larp/releases/latest)** (`2560x1440`, `1920x1080`, `1664x936`, `1280x720` now launch cleanly via legacy UI layout + 2 MiB-aligned UI pool sizing). On older builds, delete `resolution = ...` from `settings.ini`. |
| **`Error: no replacement shaders: none of these folders exists`** | You ran `larp.exe` outside the full Larp package. Place `larp.exe` inside **`Larp\bin\`** next to `shader-replace\`, `dlss\`, and `fsr\`, and launch via `series-s.cmd` / `series-x.cmd`. |
| **Keyboard / Mouse / Controller doesn't respond at startup** | Wait for the pipeline compilation bar at the top of the screen to finish! For DualSense/controllers, also **close Steam and DS4Windows** so they don't hijack the controller. |
| **Where is `controls.ini`? / How to transfer Darner saves?** | `controls.ini` is optional — copy [`docs/controls.example.ini`](docs/controls.example.ini) to `Larp\controls.ini` to customize keys. For saves, copy **both** `saves\` and `storage\` into `Larp\data\7952987A\` ([guide](docs/setup-and-quickstart.md#4-migrating-game-saves-darner--victory--foxhound--larp)). |
| **Missing voice audio on phone calls** | **Fixed in [`v2026.12.05-enhanced-v5`](https://github.com/larpcity/larp/releases/latest) and later releases** — ported `DECODE_CONVERT_OPUS` + `CONVERT_PCM` sample-rate conversion (`xapu.dll`) and XMA2 overlap carry/resume (`acphal.dll`). Update `Larp\bin\larp.exe` to the latest release. |

---

## Reporting Bugs (`larp zip-logs`)

If you hit an issue not covered above, generate a log archive. Before sharing, check file names and contents for personal information. The tool masks common Windows and Linux profile paths in text.

```powershell
& "C:\path\to\Larp\bin\larp.exe" zip-logs
```

Attach the generated `Larp\logs\larp-logs-*.zip` along with your GPU, driver version, CPU, RAM, and launcher (`series-s` / `series-x`) in **[GitHub Issues](https://github.com/larpcity/larp/issues)** or our **[Fluxer Community Channel](https://fluxer.gg/AIsq2bg7)**.

For security issues, do **not** open a public issue with exploit details; see **[SECURITY.md](SECURITY.md)** for the private reporting path and download verification.

---

## What's Added in LarpCity

For current changes and shader/pipeline cache impact, read the [release notes](https://github.com/larpcity/larp/releases) for your platform. See the [release guide](docs/releases.md) for channel selection and update instructions.

### Core Built-in Features
- **11-Language UI Localisation (`--lang` / `LARP_LANGUAGE` / `F10` Language Menu):** English, Deutsch, Français, Español, Italiano, Polski, Português (Brasil), Русский, Türkçe, 简体中文, and 繁體中文.
- **Full Mouse & Keyboard + Live `F10 → Controls` Editor (`LARP_CONTROLS=auto|mnk|pad`):** Raw Input mouse look, direct 1:1 camera, world-map mouse, full mouse-button bindings, keyboard driving toggle, and custom `controls.ini`.
- **Native DualSense / DualSense Edge / DualShock 4 HID** (USB & Bluetooth) with rumble, lightbar (`LARP_DS_LIGHTBAR`), adaptive triggers (`LARP_DS_TRIGGERS=1`), and PlayStation / PC keycap prompts (`LARP_PROMPTS=auto|playstation|keys|xbox`).
- **Upscalers & Frame Gen:** DLSS, FSR, DittoSR, MVFG, NVIDIA Streamline FG (`LARP_FG_BACKEND=streamline`, or picked automatically when `LARP_MFG_UNLOCKER=1` and the Streamline files are present), Reflex, HDR10 (`LARP_HDR=1`), live Exposure slider, and `LARP_MFG_UNLOCKER=1`. The multiplier is chosen in the MFG Unlocker menu (Backspace by default), not only in `F10`. Setup: [docs/setup-and-quickstart.md](docs/setup-and-quickstart.md#6-mfg-unlocker-and-streamline-dlss-frame-generation).
- **Built-in Tools:** `larp nv-profile` (auto NVIDIA shader heap without Profile Inspector), `larp zip-logs` (sanitized log packager), startup hardware/driver advisor, `mods\` DLL/ASI loader, and `LARP_TRAINER=1`.

---

### Quick-Reference Controls & Hotkeys

| Key | Action |
|---|---|
| `F10` | Open in-game Settings, Language & live Controls editor |
| `F7` | Toggle First-Person camera view |
| `Backspace` | Open MFG Unlocker multiplier menu (when `LARP_MFG_UNLOCKER=1`) |

### Common Issues & Quick Fixes

- **Game fails to launch (`MSVCP140.dll` / `VCRUNTIME140.dll` missing):** Install the [Visual C++ 2015–2022 x64 Redistributable](https://aka.ms/vs/17/release/vc_redist.x64.exe).
- **Black 3D screen on NVIDIA (`series-s`):** Ensure the `dlss\` folder is present next to `larp.exe` (or set `LARP_UPSCALER=dlss` with `LARP_DLSS_PATH`).
- **Slow cold shader compilation / stutter:** Add a Windows Defender exclusion for your pipeline cache directory (`LARP_PIPELINE_CACHE_DIR`), or use the optional Defender cache exclusion `.bat` included in the release.


## Building from Source

Requirements: Windows 10/11 x64, Rust (`stable`), Visual Studio 2022 C++ Build Tools, and Windows 10/11 SDK (`dxc.exe`).

```powershell
$env:RUSTUP_TOOLCHAIN = 'stable'
cargo test --workspace
cargo build --release -p larp
# Then copy target\release\larp.exe into your Larp\bin\ folder!
```

### Running a source build in place

`cargo build --release -p larp` makes `target\release\larp.exe` and compiles the replacement shaders into `target\shader-replace\`, which `target\release\larp.exe` finds on its own. The other runtime files are redistributable SDK files that are not in this repository; they come with the **FULL** release package. Copying `larp.exe` into a FULL package's `Larp\bin\` (above) gives it all of them. To run `target\release\larp.exe` where it was built, give it each piece:

| Runtime piece | Where `larp.exe` looks | For `target\release\larp.exe` |
|---|---|---|
| Replacement shaders | `LARP_SHADER_REPLACE`, else `shader-replace\` beside `larp.exe`, else the build tree's `target\shader-replace` | Nothing to do: `target\release\larp.exe` finds `target\shader-replace` on its own (#1897). With a custom `CARGO_TARGET_DIR`, set `LARP_SHADER_REPLACE` to that folder's `shader-replace`. Do not point it at `shaders\replace\`: those are the HLSL sources, and every file there is refused. |
| Agility SDK (D3D12 runtime) | `D3D12\D3D12Core.dll` beside `larp.exe` | Copy the package's `bin\D3D12\` folder to `target\release\D3D12\`, or take `D3D12Core.dll` and `d3d12SDKLayers.dll` from `build\native\bin\x64\` of the NuGet package [`Microsoft.Direct3D.D3D12` 1.620.2](https://www.nuget.org/packages/Microsoft.Direct3D.D3D12/1.620.2) (the version `apps/larp/src/agility.rs` asks for). Without it, larp runs on Windows' own D3D12 runtime, logs `D3D12 runtime: asking Windows for SDK version ... (no D3D12\D3D12Core.dll beside larp.exe)`, and byte-offset buffer views are off. |
| DLSS | `LARP_DLSS_PATH`, else `dlss\` beside `larp.exe` | Copy the package's `bin\dlss\` to `target\release\dlss\`, or set `LARP_DLSS_PATH` to it. |
| FSR | `LARP_FSR_PATH`, else `fsr\` beside `larp.exe` | Copy the package's `bin\fsr\` to `target\release\fsr\`, or set `LARP_FSR_PATH` to it. With neither, FSR is unavailable. |
| SDL3 (pads, optional) | `LARP_SDL_PATH`'s folder, else `SDL3.dll` beside `larp.exe` | Not in the release package. If you want it (Switch Pro, 8BitDo and generic pads), take `SDL3.dll` from an official SDL 3.4.x or newer Windows x64 release, as in [controls-and-input.md §3](docs/controls-and-input.md#3-other-controllers-via-sdl3-switch-pro-8bitdo-generic-bluetoothusb-pads). Put it in `target\release\`, or set `LARP_SDL_PATH` to its folder. A DualSense read through SDL gets no adaptive triggers or light bar effects. Without it, larp's own backend reads XInput pads and DualSense / DualShock 4 pads over HID. By default it reads the PlayStation pads only while no XInput pad is connected. `LARP_DUALSENSE=1` reads both kinds, and `LARP_DUALSENSE=0` reads no PlayStation pad. |

`larp.exe` links the Visual C++ runtime dynamically (it imports `MSVCP140.dll` and `VCRUNTIME140.dll`). Copied to a PC without the [Visual C++ 2015-2022 x64 Redistributable](https://aka.ms/vs/17/release/vc_redist.x64.exe), it will not start, so install that there first.

With no DLSS or FSR folder, nothing answers the title's upscaler and its own path runs; on NVIDIA with `series-s` that path can leave the 3D scene black (#81). Give larp the `dlss\` folder (or `LARP_UPSCALER=dlss` with `LARP_DLSS_PATH`) before reporting a black picture from a source build.

A launch from the repository root, in PowerShell:

```powershell
$env:LARP_DLSS_PATH = 'C:\path\to\dlss'      # folder with nvngx_dlss.dll
$env:LARP_UPSCALER  = 'dlss'
& .\target\release\larp.exe run "C:\path\to\game_scarlett_master.exe" --execute --console series-s
```

See **[CONTRIBUTING.md](CONTRIBUTING.md)** for PR rules, CI checks, and how to join our triage/reviewer team.

---

## Credits, Contributors & License

### Upstream Foundations
- **CNF (`larp` commit `1c2a608`, `GPL-3.0-or-later`)** — original `larp` base preserved untouched on the [`stock-original`](https://github.com/larpcity/larp/tree/stock-original) branch.
- **VIctory** by Marvisak and contributors (`GPL-3.0-or-later`); the upstream repository currently answers with a DMCA takedown notice (HTTP 451).
- **[Darner](https://github.com/tyr0nsur/Darner)** and contributors (`GPL-3.0-or-later`) for DualSense HID, button prompts, `nv-profile`, HDR10, exposure, AMD `amdxc64` fixes, phone audio, direct mouse camera, and Z-ROX controller hold.
- **XCL** by ivall and contributors (`GPL-2.0-only`) as behavioral reference; the upstream repository currently answers with a DMCA takedown notice (HTTP 451).

### Community Contributors & Maintainers
Huge thanks to everyone whose PRs, debugging, DRED/RGD captures, and hardware testing made LarpCity possible:
- **Core Reviewers, GPU, Shaders, Memory & Stability:** `@vanya890`, `@ZerefDragnee1l`, `@Kal0s-design`, `@weidana678-star`, `@snakeed`, `@erdtreefaithful`, `@yyc160`, `@kadiratesdev`, `@ambrosia-works`, `@Lakanya`, `@smacket-dev`, `@prikhi`, `@SteamEngineAmur`, `@ExzoTikStyle`, `@unluckiestly`, `@mikakod`, `@az1111mb`, `@HolyRoses`, `@DriifterSelf`, `@Logan1h`, `@iws322112`, `@rtho782`, `@kirksw`, `@talfour`, `@Sans0001010`, `@owsware`, `@Bud-Open`, **Mitto** (`drawn-pipelines.txt` hot-PSO residency design).
- **AMD RDNA Debugging, Live-Quads Breakthrough & Community Forks:** `@Dyll-Dot`, `@Skilletz-ttv`, `@Spo7ty`, `@iceboerg00` (`larp-amd`), `@Bov3rs` (`larp-amd`), `@Zelbrad` (`VIda-LARP`), `@StormicK` (`larp-amd-linux`), `@MrStuffnStuff` (`larp-amd-linux`, repository unavailable (HTTP 404)).
- **Linux / SteamOS / Proton:** `@cadae`, `@r32601366`.
- **Controls, Input, Ultrawide, UI & Localisation:** `@greedtv92`, `@IndianStalker`, `@Kassadd`, `@860776819`, `@Logard0`, `@Lynat1k`, `@Wraithstalker90`, `@H-Bole`, `@Magn-coder`, `@SheppardX`, `@Omnicrash`, `@compl3xity1337`.
- **Fluxer Community Moderators:** **Xinsys** (`Xinsys#6772`) and **NotPecunia** (`9soqko#7988`).

Licensed under **GPL-3.0-or-later**. See [LICENSE](LICENSE).


# LarpedChimera

A personal fork of [LarpCity](https://github.com/larpcity/larp). It follows LarpCity's `main` branch and adds a few changes for smoother frame generation, ultrawide displays and controller play.

Current base: LarpCity `main` at [`2ac0e640`](https://github.com/larpcity/larp/commit/2ac0e640) (2026-12-11).

## What it adds

- **Dynamic frame generation**: DLSS picks its multiplier to reach a target frame rate (RTX 50 only).
- **Frame cap and smooth frame pacing**, changeable in the `F10` menu.
- **Ultrawide HUD**, pause menu, map and loading screens.
- **Smoother mouse** (input read on its own thread) and a **controller keeps the screen awake**.
- **Picture, performance and audio fixes** from LarpCity pull requests that are not merged there yet.

The full list, with authors and measurements, is in [docs/larpedchimera-details.md](docs/larpedchimera-details.md).

## Install

1. Install [LarpCity](https://github.com/larpcity/larp/releases) (the Windows NVIDIA FULL package) and set it up with your own copy of the game. No game files are included here.
2. Download the update zip from this fork's [Releases page](../../releases).
3. Extract it over the LarpCity folder, replacing `bin\larp.exe` and `bin\shader-replace` together.
4. Start the game as usual. The first start rebuilds every pipeline, which can take most of an hour; later starts take about a minute.

## What the features need

| Feature | Needs |
|---|---|
| DLSS frame generation | RTX 40 or 50, `$env:LARP_FG_BACKEND = 'streamline'` in `bin\launch.ps1`, and hardware-accelerated GPU scheduling on in Windows |
| Dynamic frame generation | The row above and an RTX 50 card. Set the target under `F10` → **Frames** |
| Ultrawide HUD | A 21:9 or wider display at its native resolution |
| HDR | HDR on in Windows and `$env:LARP_HDR = '1'` |
| DualSense trigger effects | No `SDL3.dll` in `bin\` |

Everything else works without extra setup.

## Tested on

One Windows 11 PC: RTX 5080, Ryzen 7 5800X3D, 3440x1440. Nothing here is tested on AMD or Intel cards or on Linux.

## Help, building and credits

- **Setup help and bug reports** for anything not listed above: [LarpCity](https://github.com/larpcity/larp) and its [documentation](docs/).
- **Building**: the same as LarpCity, `cargo build --release -p larp`.
- **Licence**: GPL-3.0-or-later, as LarpCity. Every borrowed commit keeps its author; credits are in the [details](docs/larpedchimera-details.md) and in LarpCity's README.

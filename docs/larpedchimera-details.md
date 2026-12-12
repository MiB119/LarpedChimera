# LarpedChimera: details

The full list of changes and the measurements behind them. The short version is in the [README](../README.md).

## Every change and where it came from

### Our own work

| Change | Where to find it |
|---|---|
| **Dynamic Multi Frame Generation.** DLSS frame generation picks its multiplier from moment to moment to reach a target frame rate, instead of a fixed 2x/3x/4x. Needs the Streamline backend, an RTX 50 card and a recent driver; elsewhere the fixed multiplier stays. It does not work on RTX 40 cards, with or without the frame generation unlocker. | `F10` → **Frames** → *Dynamic frame generation target* (`fg_dynamic`, `LARP_FG_DYNAMIC`) |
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

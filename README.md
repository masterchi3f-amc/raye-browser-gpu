# raye-browser-gpu
This is for a specific issue for raye linux
"@#Tecnologia:The only issue I’ve run into is that when I install Chrome or Opera as my browser, I have to 
turn off hardware acceleration, because on
my old 2008 MacBook Pro
with an NVIDIA 8300 graphics
card, it conflicts. Is there any way to fix this? Thanks"

i have made this to fix an issue. 

A Rust CLI utility for **Raye Linux** that detects installed **Google Chrome** and **Opera** launchers, checks whether a GPU flag override is already active, and applies or resets launch flags across user `.desktop` entries (`~/.local/share/applications/`) and CLI wrappers (`~/.local/bin/`).

## Why This Exists

Users running older hardware—such as a **2008 MacBook Pro** with legacy NVIDIA graphics—on modern Linux kernels and current Chromium-based browsers often hit rendering glitches, black boxes, or GPU process crashes when hardware acceleration is left on by default.

Instead of manually editing `.desktop` files or re-disabling acceleration after updates, this tool manages user-level launch overrides and lets you switch modes or reset back to defaults anytime.

## Features

- **Automatic Detection:** Checks for Google Chrome and Opera desktop entries and binaries across standard system and Flatpak paths.
- **Status Inspection:** Reports whether each browser is installed and shows any currently applied override (`Disabled`, `OpenGL`, `Vulkan`, or `Default`).
- **Selectable GPU Modes:**
  - **Turn OFF Hardware Acceleration:** Applies `--disable-gpu` (recommended fallback for legacy NVIDIA GPUs).
  - **Force Legacy OpenGL Backend:** Applies `--use-gl=desktop`.
  - **Force Vulkan Backend:** Applies `--use-gl=angle --use-angle=vulkan`.
- **Clean Reset:** Removes custom overrides in `~/.local/share/applications/` and `~/.local/bin/` to restore default browser behavior.

## Repository Layout

raye-nvidia-browser-fix/
├── Cargo.toml
├── README.md
└── src/
    └── main.rs

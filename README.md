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

## BUILD 

### 1. Check That Rust Is Installed

Make sure `rustc` and `cargo` are installed on your system:

```bash
rustc --version
cargo --version
```

If they are not installed, install Rust from [rustup.rs](https://rustup.rs) or via your Linux distribution's package manager.

### 2. Clone the Repository

```bash
git clone https://github.com/masterchi3f-amc/raye-browser-gpu.git
cd raye-browser-gpu
```

### 3. Build the Binary Using `build.sh`

Make the build script executable and run it:

```bash
chmod +x build.sh
./build.sh
```

This compiles the release binary at `./target/release/raye-browser-gpu-fix`.

*(Optional)* If you want to install the binary into `~/.local/bin` so you can run `raye-browser-gpu-fix` from anywhere:

```bash
./build.sh --install
```

### 4. Run the Tool

```bash
./target/release/raye-browser-gpu-fix
```

1. Check the status table to see if **Google Chrome** and **Opera** are detected and which override is currently active.
2. Enter an option (`1`–`5`):
   - `1`: Turn off hardware acceleration (`--disable-gpu`)
   - `2`: Force OpenGL (`--use-gl=desktop`)
   - `3`: Force Vulkan (`--use-gl=angle --use-angle=vulkan`)
   - `4`: Reset all overrides back to default
   - `5`: Exit
3. Select which browser(s) (`1`–`3`) to update.
4. Close all open browser windows completely and reopen Chrome or Opera for the changes to take effect.

> **Note:** If `~/.local/bin` is not in your `PATH`, add `export PATH="$HOME/.local/bin:$PATH"` to your `~/.bashrc` so terminal commands use the wrapper.

## Verification

- **CLI check:** Re-run `./target/release/raye-browser-gpu-fix` after applying a setting to verify the status column updates.
- **Browser check:** Open `chrome://gpu` in Google Chrome or `opera://gpu` in Opera to confirm the active GPU backend or software rendering state.
## Repository Layout

raye-nvidia-browser-fix/
├── Cargo.toml
├── README.md
└── src/
    └── main.rs

<h1 align="center">Gigabyte RGB Fusion 2 - RGB Lighting Control Utility for Windows 10/11</h1>

<p align="center"><i>Gigabyte RGB Fusion 2 controls lighting on AORUS and GIGABYTE motherboards, graphics cards, memory and peripherals. This page documents its configuration paths, effect modes, shortcuts, helper CLI flags and known fixes for Windows 10/11 operators.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-4c9a2a?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Gigabyte RGB Fusion 2 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rockfoxwarm.github.io/gigabyte-rgb-fusion-2/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

RGB Fusion 2 is the lighting control layer shipped with GIGABYTE and AORUS hardware. It enumerates addressable and non-addressable LED zones across the board, DIMM slots, GPU shroud and 5V ARGB headers, then writes effect state to a persistent profile that the service re-applies at boot.

### What It Does
The app maps every detected lighting zone into a single canvas, lets you assign per-zone colors or a synchronized effect, and commits the result to a JSON profile. Profiles can be bound to executables so a game launches its own color scheme.

### Who It Is For
Builders who run multiple ARGB headers off one motherboard, SFF owners tuning fan ring and strip colors, and admins provisioning identical AORUS workstations where lighting must be factory-consistent without manual clicking.

### What Ships in the Build
A WPF control panel, a background Windows service that persists effects at boot, a tray helper for quick profile swaps, and a command helper (`RGBFusion.exe`) used for scripted profile application and zone queries.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 1809 (64-bit) | Windows 11 23H2 or later |
| CPU | Dual-core x64, SSE2 | Quad-core x64 |
| RAM | 4 GB | 8 GB |
| GPU / Display | Any DX11 adapter, 1280x720 | 1920x1080 or higher |
| Storage | 350 MB free | 1 GB free (profile + firmware cache) |
| Hardware | One GIGABYTE/AORUS RGB-capable device | Board with 5V ARGB header plus compatible GPU |

## Key Features

* **Zone Sync** , binds all ARGB headers, DIMM slots and GPU zones into one logical group for a single color or effect.
* **Effect Library** , applies static, breathing, color cycle, wave, ripple, music and game-reactive modes per zone or group.
* **Per-Executable Profiles** , binds a saved profile to a process name so it activates when that game or app launches.
* **Firmware Update Channel** , detects and flashes compatible device firmware from within the app.
* **Music Reactive Mode** , samples the default audio output and maps amplitude to brightness or hue.
* **Tray Profile Switcher** , swaps among saved profiles without opening the main window.
* **SMBus / USB Auto-Detect** , enumerates supported controllers and reports ID codes for support tickets.
* **Import and Export** , writes and reads `.rgbprofile` bundles for cloning builds across machines.

## Configuration

| Path | Purpose |
|---|---|
| `%PROGRAMDATA%\GIGABYTE\RGBFusion\` | Root data directory for installed effects and device maps |
| `%PROGRAMDATA%\GIGABYTE\RGBFusion\Profiles\` | Saved `.rgbprofile` files, including per-executable bindings |
| `%LOCALAPPDATA%\GIGABYTE\RGBFusion\Cache\` | Firmware and device-descriptor cache |
| `%LOCALAPPDATA%\GIGABYTE\RGBFusion\Logs\` | Runtime and service logs, rotated per session |
| `%APPDATA%\GIGABYTE\RGBFusion\config.json` | UI state, tray preferences and effect defaults |
| `%PROGRAMDATA%\GIGABYTE\RGBFusion\Effects\` | Bundled and user-imported effect definitions |

| Setting | Default | Notes |
|---|---|---|
| Launch at startup | On | Registers the background service; toggleable in Settings |
| Start minimized to tray | On | Opens only the tray helper on login |
| Effect on AC loss | Last profile | Fallback effect applied after unclean shutdown |
| Music reactive source | Default output | Can bind to a specific playback device |
| Firmware update channel | Stable | Alternative "Beta" channel pulls pre-release firmware |
| Log level | Info | Verbose adds SMBus transaction dumps |
| Per-game profile switching | On | Watches foreground process names for bindings |

## Mode Comparison

| Mode | Max zones per group | Color depth | CPU usage (idle) | When to pick |
|---|---|---|---|---|
| Static | Unlimited | 24-bit | Under 1% | Uniform color across the whole build |
| Breathing | 32 | 24-bit | 1 to 2% | Subtle ambient look with low overhead |
| Color Cycle | Unlimited | 24-bit | 1 to 2% | Showcase builds, demo units |
| Wave / Ripple | 16 | 24-bit | 2 to 4% | Multi-strip setups with direction control |
| Music Reactive | 8 | 24-bit | 4 to 7% | Streaming backdrops, audio-centric desks |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Open main window from tray | Double-click tray icon |
| Show tray context menu | Right-click tray icon |
| Next profile in tray list | Ctrl+Alt+Right |
| Previous profile in tray list | Ctrl+Alt+Left |
| Toggle lighting on/off | Ctrl+Alt+L |
| Open Settings tab | Ctrl+, (in main window) |
| Save current profile | Ctrl+S |
| Duplicate selected profile | Ctrl+D |
| Delete selected profile | Del |
| Refresh device list | F5 |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--profile` | name | Apply a named profile immediately |
| `--list-zones` | none | Print detected zones and controller IDs |
| `--effect` | effect-id | Force a single effect on all zones |
| `--brightness` | 0-100 | Set global brightness without changing profile |
| `--toggle` | none | Flip lighting state on or off |
| `--silent` | none | Suppress tray notifications for the run |
| `--log-level` | info, verbose | Override log verbosity for this invocation |
| `--import` | file.rgbprofile | Import a profile bundle then exit |

```bash
"%PROGRAMFILES%\GIGABYTE\RGBFusion\RGBFusion.exe" --profile "Night Desk" --brightness 40 --silent
```

| Exit Code | Meaning |
|---|---|
| 0 | Success |
| 1 | Profile not found |
| 2 | No compatible lighting controller detected |
| 3 | Service not running or access denied |
| 4 | Firmware mismatch, update required |

## Troubleshooting

### Zones Missing After Update
Only the motherboard LED shows, and ARGB headers or GPU zones vanish from the canvas.
1. Open Task Manager and confirm the `RGBFusionService` process is running.
2. Stop the service, delete files under `%LOCALAPPDATA%\GIGABYTE\RGBFusion\Cache\`, then start the service.
3. In the app, press F5 to force a device re-enumeration.
4. If a header is still missing, reseat the 5V ARGB connector and check it in BIOS before returning to Windows.

### Effects Revert at Boot
Lighting shows the default rainbow instead of the saved profile after each restart.
1. Verify "Launch at startup" is On in Settings.
2. Confirm the profile is marked as the default rather than a per-executable binding.
3. Check that Fast Startup is disabled, since it can skip service initialization.
4. Re-save the profile with Ctrl+S and reboot to confirm persistence.

### Music Reactive Mode Stays Dark
The effect loads but no color responds to playback.
1. Confirm audio output is the default playback device in Windows Sound settings.
2. In the app, re-select the audio source under the Music Reactive effect.
3. Raise system volume above 5 percent, since low amplitude is thresholded out.
4. Restart the RGBFusion service to reset the audio capture hook.

### SMBus Conflict With Monitoring Tools
Lighting freezes or flickers while another monitoring app is running.
1. Close other SMBus-reading utilities such as fan or voltage monitors.
2. Set the conflicting tool to start after the RGBFusion service.
3. If flicker persists, disable music reactive or per-game switching to reduce bus traffic.
4. Collect `%LOCALAPPDATA%\GIGABYTE\RGBFusion\Logs\` verbose output for support.

## FAQ

### Why does my AORUS GPU stay on default lighting after a profile change?
GPU zones are handled by a separate controller path from the motherboard headers. Applying a profile commits board headers first, then GPU shroud zones a few seconds later. If the GPU shroud still ignores the change, verify the graphics card is listed under detected devices and update its firmware from the same tab.

### Can I copy a lighting profile to an identical build without redoing colors?
Yes. Use Export on the source machine to produce an `.rgbprofile` bundle, then on the target machine run the helper with `--import` or use the Import button. Controller IDs are re-matched by device type, so identical board and GPU models transfer cleanly; mixed models may require per-zone re-assignment.

### Does closing the main window stop lighting effects?
No. Effects are driven by the background service, so closing the window leaves the applied profile running. Only stopping the service or toggling lighting off (Ctrl+Alt+L) halts output. The tray helper can be used to swap profiles while the main window stays closed.

## Notes

GIGABYTE, AORUS and RGB Fusion are trademarks of GIGABYTE Technology Co., Ltd. This page documents configuration behavior on Windows 10 and Windows 11; feature availability depends on motherboard model, firmware revision and connected devices.
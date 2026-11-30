<p align="center"><img src="docs/icon.png" width="96" alt="FogOff icon"></p>

<h1 align="center">FogOff</h1>

<p align="center"><b>Keep the front window clear on macOS.</b><br>Everything behind it is gently dimmed and, if you like, blurred. Keep one front window per monitor, or one for the whole Mac.</p>

<p align="center">
<a href="https://github.com/kacpergorec/fogoff/releases/latest"><b>Download</b></a> ·
<a href="https://kacpergorec.github.io/fogoff/">Website</a>
</p>

<p align="center">
<a href="https://github.com/kacpergorec/fogoff/releases/latest"><img src="https://img.shields.io/github/v/release/kacpergorec/fogoff?style=flat-square" alt="Latest release"></a>
<a href="LICENSE"><img src="https://img.shields.io/github/license/kacpergorec/fogoff?style=flat-square" alt="License"></a>
<img src="https://img.shields.io/badge/built%20with-Rust-dea584?style=flat-square&logo=rust&logoColor=white" alt="Built with Rust">
<img src="https://img.shields.io/badge/telemetry-none-34c759?style=flat-square" alt="No telemetry">
</p>

- **Light.** No screen capture, no polling. The macOS compositor does the work; the app reacts to window events.
- **Private.** No network, no telemetry, no screen recording permission.
- **Small.** Plain Rust and AppKit, menu bar only.

## Features

| Feature | What it does |
| --- | --- |
| **Dim** | Five levels, from 10% to 60%. |
| **Blur** | Four strengths, off by default. |
| **Grayscale** | 25 to 100%, off by default. |
| **Per monitor** | Switch FogOff on or off for each display. |
| **Focus** | One focus spot for the whole Mac, or one per monitor. |
| **Fade** | Dim and blur ease in (off to 1 s); the window you switch to is clear at once. |
| **See the desktop** | Click the desktop and everything clears until you click a window. |
| **Shortcut** | Turn FogOff on and off from anywhere: ⌃⌥⌘F, or record your own. |
| **Click-through** | The overlay never takes your clicks or focus. |

The menu speaks English, Polish, German, Spanish and French: it follows your Mac's language, or pick one in the menu.

## Install

1. Get **FogOff-apple-silicon.zip** (M1 and newer) or **FogOff-intel.zip** from [Releases](https://github.com/kacpergorec/fogoff/releases/latest).
2. Unzip it and drag **FogOff.app** to **Applications**.
3. Open it once. The app is not notarized, so macOS blocks it: go to **System Settings > Privacy & Security** and click **Open Anyway**.
4. Allow FogOff in **Privacy & Security > Accessibility**. It is needed to notice window changes.

If macOS says the app is damaged, run `xattr -dr com.apple.quarantine /Applications/FogOff.app`.

## Build from source

Needs macOS 13+, the Xcode Command Line Tools (`xcode-select --install`) and [Rust](https://rustup.rs).
Developed on macOS 15.7 (Intel); reports from other Macs are welcome.

```bash
git clone https://github.com/kacpergorec/fogoff.git
cd fogoff
./build.sh
open dist/FogOff.app
```

Then allow FogOff in **System Settings > Privacy & Security > Accessibility**. It is needed to notice window changes.
The app is signed ad hoc, so after every rebuild remove the old entry there and add it again.

## Contributing

We are actively working on FogOff. Spotted something or have an idea? [Open an issue](https://github.com/kacpergorec/fogoff/issues), or fork the repo and send a pull request.

## License

[Apache 2.0](LICENSE). See [NOTICE](NOTICE).

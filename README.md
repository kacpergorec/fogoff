<p align="center"><img src="docs/icon.png" width="96" alt="FogOff icon"></p>

<h1 align="center">FogOff</h1>

<p align="center"><b>Keep the front window clear on macOS.</b><br>Everything behind it is gently dimmed and, if you like, blurred. Keep one front window per monitor, or one for the whole Mac.</p>

<p align="center">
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
| **Grayscale** | 25 to 100%, off by default. Uses private Core Animation layers. |
| **Per monitor** | Switch FogOff on or off for each display. |
| **Focus** | One focus spot for the whole Mac, or one per monitor. |
| **Fade** | Dim and blur ease in (off to 1 s); the window you switch to is clear at once. |
| **Click-through** | The overlay never takes your clicks or focus. |

The menu speaks English, Polish, German, Spanish and French: it follows your Mac's language, or pick one in the menu.

## Build and run

Needs macOS, the Xcode Command Line Tools (`xcode-select --install`) and [Rust](https://rustup.rs).
Tested on macOS 15.7 (Intel) so far.

```bash
git clone https://github.com/kacpergorec/fogoff.git
cd fogoff
./build.sh
open dist/FogOff.app
```

Then allow FogOff in **System Settings > Privacy & Security > Accessibility**. It is needed to notice window changes.
The app is signed ad hoc, so after every rebuild remove the old entry there and add it again.

## Limitations

- Blur (`CGSSetWindowBackgroundBlurRadius`) and grayscale (`CABackdropLayer`) use private macOS APIs and may stop working after a system update. Dimming keeps working.
- No start at login yet.

## License

[Apache 2.0](LICENSE). See [NOTICE](NOTICE).

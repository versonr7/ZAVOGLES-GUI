<div align="center">
  <img src="za-app/res/mipmap-xxxhdpi/ic_launcher.png" width="128" height="128" alt="ZAVOGLES-GUI icon" />
  <h1>ZAVOGLES-GUI</h1>
  <p><strong>Zero Allocation, <code>no_std</code> Console Frontend in Rust</strong></p>
  <p>
    <a href="https://github.com/versonr7/ZAVOGLES-GUI/releases/latest">
      <img src="https://img.shields.io/github/v/release/versonr7/ZAVOGLES-GUI?label=release" alt="Latest Release" />
    </a>
    <a href="https://discord.gg/TqpDDKVyB2">
      <img src="https://img.shields.io/badge/Discord-Join%20Server-5865F2?logo=discord&logoColor=white" alt="Discord" />
    </a>
    <img src="https://img.shields.io/badge/Rust-no__std-orange?logo=rust" alt="Rust no_std" />
    <img src="https://img.shields.io/badge/License-GPL--3.0-blue" alt="License GPL-3.0" />
  </p>
</div>

**ZAVOGLES-GUI** is a lightweight, zero-allocation, `#![no_std]` emulator frontend written in Rust. It blends the clean layout of modern console menus with the iconic silky wave and floating particle feel of PS3 XMB—packaged into a ~5 MB Android APK with **zero external audio files**.

## Highlights

- **Pure `no_std` & Zero Heap Allocations:** Built with fixed-size buffers and lock-free atomics across threads.
- **60 FPS Silk Wave & Reactive Particles:** OpenGL ES fragment shader running in `highp` precision with `f64` wrapped time (no drift or blur over long sessions) and accelerometer shake response.
- **Dual Library Views:** Switch instantly between a clean horizontal **Row** and a spacious **3-column Grid**, with a live top-bar **Clock & Battery %**.
- **Pure Procedural UI Audio (`za-audio`):** Real-time `no_std` synthesizer on Android `AAudio` (44.1 kHz) generating the startup chord, subtle ambient pad, and navigation SFX (`Tick`, `Select`, `Confirm`, `Toggle`) with **0 bytes of audio assets**.
- **Crisp SDF Typography:** Sub-pixel anti-aliased SDF atlas generated from **IBM Plex Sans Arabic** paired with the standard `msdfgen` `screenPxRange` shader.
- **Clean Themes & Settings:** Interactive **Frost Gray** / **OLED Black** themes, wave/particle intensity controls, optional live FPS overlay, and built-in Credits.
- **Decoupled Frontend Design:** Actions like `Import ROM`, `PlayGame`, and `Media` / `Save States` are exposed cleanly so emulator developers can plug in their own backend without being locked to a single core or file picker.

## Architecture

```mermaid
flowchart LR
    A["ZavoglesActivity.java\n(Choreographer 60Hz, Touch, Sensors, Clock/Battery)"] --> B["za-app\n(JNI Bridge, Fixed State, Frame Loop)"]
    B --> C["za-xmb\n(Layout, Row/Grid, Settings, TouchAction)"]
    B --> D["za-gles\n(Silk Wave, SDF Rounded Cards, MSDF Text)"]
    B --> E["za-audio\n(Procedural UI Synth -> AAudio 44.1kHz)"]
    C --> D
    C --> F["za-math\n(Vec2, Mat4, Rect, Color)"]
    B --> G["za-sys\n(Android Logging & NativeWindow)"]

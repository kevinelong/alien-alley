# Android status

Started 2026-12-11. The Rust/macroquad target is the Android base; the C/raylib
port remains desktop-first.

## Current result

A debug APK builds successfully:

```text
rust/target/android-artifacts/debug/apk/alien-alley.apk
```

Verified with `aapt dump badging` and `apksigner verify`:

```text
package com.kevinelong.alienalley, versionName 0.7.0
compileSdk 33, targetSdk 33, minSdk 26
native ABI: arm64-v8a
landscape, fullscreen, OpenGL ES 3.0
APK Signature Scheme v2/v3: verified
size: ~12 MB debug
```

No emulator or physical device was attached, so installation/run-on-device is
the next verification step. The APK is debug-signed and has no custom icon.

## What exists in the source

- `rust/Cargo.toml` Android metadata: `com.kevinelong.alienalley`, label
  **Alien Alley**, min 26, compile/target 33, arm64 only, landscape, fullscreen,
  OpenGL ES 3.0.
- Touch input in `rust/src/game.rs`:
  - intro: tap advances;
  - title: tap starts; tap the lower-right prompt for high scores;
  - play: drag to move, tap to fire;
  - scores: tap returns to the title.
  - Name entry still needs a keyboard: the entry screen reads
    `get_char_pressed()`, but Android does not show a soft keyboard
    automatically. A qualifying touch run cannot currently enter initials.
- Assets are embedded by `include_bytes!`, so no Android asset copy is needed.
- `rust/build-android.ps1` performs the compatibility setup and build.

## Build

From the repository root (PowerShell):

```powershell
rust\build-android.ps1
```

Prerequisites:

```powershell
rustup target add aarch64-linux-android
cargo install cargo-quad-apk --locked
# Android SDK: platforms/android-33, build-tools/30.0.3, NDK 28.2
# JDK 8 (cargo-quad-apk needs jre/lib/rt.jar)
```

### Compatibility workarounds (already handled by the script)

The 2022-era `cargo-quad-apk` needs a toolchain older than the installed SDK:

1. **Cargo.lock v3.** The packager embeds an old Cargo parser. `rust/Cargo.lock`
   is kept at format 3; modern Cargo reads it but v4 panics the packager.
2. **NDK 28 wrappers.** NDK 28 removed per-target `ar`, `ranlib`, `ld` and
   `readelf`; the script copies the LLVM tools to the expected
   `aarch64-linux-android-*` names and adds `libunwind.a` to the sysroot.
3. **JDK 8.** JDK 17 has no `rt.jar`; the script locates a local JDK 8.
4. **build-tools 30.0.3 + platform 33.** The old `aapt` cannot parse platform
   36's resource table. Build-tools 30 also supplies `dx`.
5. **dx shim.** Build-tools 30 ships `dx.bat`, but the packager launches a bare
   `dx`. The current SDK has a small `dx.exe` shim that runs `dx.jar`; see the
   environment note below.
6. **Build-tools selection.** The packager always picks the highest version;
   the script hides newer build-tools during the build and restores them in a
   `finally` block.

The `dx.exe` shim in this machine's SDK was compiled from a 20-line Win32
wrapper that runs `%JAVA_HOME%\bin\java.exe -jar build-tools\30.0.3\lib\dx.jar`.
It is a local SDK artifact, not part of this repository.

## Packaging gaps before a public APK

- Add a launcher icon and a release keystore/signing step.
- Run on a device/emulator; verify touch mapping at different display densities.
- Add a soft-keyboard or on-screen keyboard for high-score initials.
- Add `armv7`/`x86_64` ABIs if needed.
- Consider moving to a maintained packager once miniquad/macroquad's Android
  template supports it; the current toolchain is kept for reproducibility.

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
native ABIs: arm64-v8a, x86_64
landscape, fullscreen, OpenGL ES 3.0
APK Signature Scheme v2/v3: verified
size: ~24 MB debug (multi-ABI)
```

Installed and run on an API 33 x86_64 emulator (WHPX, SwiftShader):

![Android title](images/android-title.png)
![Android gameplay](images/android-play.png)

Touch drag moved the ship and tap fired a bolt. The APK is debug-signed and has
no custom icon. High-score initials still need a soft/on-screen keyboard.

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
rustup target add aarch64-linux-android x86_64-linux-android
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
   `aarch64-linux-android-*` and `x86_64-linux-android-*` names and adds
   `libunwind.a` to both sysroots.
3. **JDK 8.** JDK 17 has no `rt.jar`; the script locates a local JDK 8.
4. **build-tools 30.0.3 + platform 33.** The old `aapt` cannot parse platform
   36's resource table. Build-tools 30 also supplies `dx`.
5. **dx shim.** Build-tools 30 ships `dx.bat`, but the packager launches a bare
   `dx`. The current SDK has a small `dx.exe` shim that runs `dx.jar`; see the
   environment note below.
6. **Build-tools selection.** The packager always picks the highest version;
   the script hides newer build-tools during the build and restores them in a
   `finally` block.
7. **Native library name.** `cargo-quad-apk` names the `.so` after the Cargo
   target (`libalien-alley.so`), while generated Java calls
   `System.loadLibrary("alienalley")`. The script renames both ABI entries,
   realigns with `zipalign` and re-signs with `apksigner`.
8. **Android 12+ manifest.** The launcher activity needs
   `android:exported="true"`; this is set in metadata so installation succeeds.

The `dx.exe` shim in this machine's SDK was compiled from a 20-line Win32
wrapper that runs `%JAVA_HOME%\bin\java.exe -jar build-tools\30.0.3\lib\dx.jar`.
It is a local SDK artifact, not part of this repository.

## Install on the emulator

```text
adb install -r rust/target/android-artifacts/debug/apk/alien-alley.apk
adb shell am start -n com.kevinelong.alienalley/.MainActivity
```

## Remaining packaging gaps

- Add a launcher icon and a release keystore/signing step.
- Verify touch mapping on a physical device and at other display densities.
- Add a soft/on-screen keyboard for high-score initials; the rest of the game
  is playable by touch.
- `armv7` is not built; arm64 and x86_64 are.
- Consider moving to a maintained packager once the Android template supports
  it; this toolchain is kept for reproducibility.

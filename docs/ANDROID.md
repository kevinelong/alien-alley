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
package com.kevinelong.alienalley, versionName 0.11.2
compileSdk 33, targetSdk 33, minSdk 26
native ABIs: arm64-v8a, x86_64
landscape, fullscreen, OpenGL ES 3.0
APK Signature Scheme v2/v3: verified
size: ~24 MB debug (multi-ABI)
```

Installed and run on an API 33 x86_64 emulator (WHPX, SwiftShader):

![Android 0.11.2 title](images/android-0.11.2-title.png)
![Android 0.11.2 gameplay](images/android-0.11.2-play.png)

Touch drag moves the ship and tap fires. The Android build carries the same
expanded gameplay as the Rust desktop and web app: four enemy classes,
VEE/PINCER/ESCORT/SWARM formations, shield/rapid-fire/super-bomb drops,
eight-alien waves, a fifth-wave boss with an ENRAGED spread-fire second phase,
combo/wave overlays, hit-stop/sparks/flashes, a distinct Elite command-ship boss and independent
planets. The entry screen has an in-game
touch keyboard, and its score table survives an app restart/reinstall. The APK
is debug-signed and has no custom icon.

![Android high-score keyboard](images/android-keyboard.png)
![Android high scores after restart](images/android-scores.png)

## What exists in the source

- `rust/Cargo.toml` Android metadata: `com.kevinelong.alienalley`, label
  **Alien Alley**, min 26, compile/target 33, arm64-v8a + x86_64, landscape,
  fullscreen, OpenGL ES 3.0.
- Touch input in `rust/src/game.rs`:
  - intro: tap advances;
  - title: tap starts; tap the lower-right prompt for high scores;
  - play: drag to move, tap to fire;
  - scores: tap returns to the title.
  - entry: a 10x4 in-game touch keyboard (A-Z, 0-9, space, delete, OK) opens
    automatically on Android. Physical keyboards still work. Taps are
    debounced so an Android touch that also synthesizes a mouse click does not
    commit and immediately start a game.
- Assets are embedded by `include_bytes!`, so no Android asset copy is needed.
- Android high scores are written to `$TMPDIR/AAHSCORE.DAT` (the app cache),
  not beside the executable; verified across reinstall and restart.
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

1. **Cargo.lock v3.** The packager embeds an old Cargo parser. Modern Cargo
   writes lockfile v4; `build-android.ps1` converts a temporary copy to v3
   before the build and restores the v4 file in `finally`.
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
- `armv7` is not built; arm64 and x86_64 are.
- The first few seconds after launch can be black while the emulator rotates
  portrait to landscape; the intro timer runs during that transition.
- Consider moving to a maintained packager once the Android template supports
  it; this toolchain is kept for reproducibility.

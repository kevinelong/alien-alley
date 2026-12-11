# Build the Android APK for Alien Alley (Rust/macroquad).
#
# This uses the historical cargo-quad-apk/miniquad toolchain, which predates
# Android build-tools 31+, JDK 9+ and the unified NDK wrappers. The script
# installs the small compatibility shims in the local SDK and restores the
# build-tools layout even if the build fails.
#
# Prerequisites:
#   rustup target add aarch64-linux-android x86_64-linux-android
#   cargo install cargo-quad-apk --locked
#   Android SDK: platform 33, build-tools 30.0.3, NDK 28.2
#   JDK 8 (rt.jar); JDK 17 cannot be used by cargo-quad-apk
#   a dx.exe shim in build-tools/30.0.3 (see docs/ANDROID.md)
#   Python 3 on PATH (used by the native-library rename step)
param(
  [string]$AndroidHome = $env:ANDROID_HOME,
  [string]$JavaHome = $env:JAVA_HOME,
  [string]$BuildTools = "30.0.3"
)
$ErrorActionPreference = 'Stop'
$Repo = Split-Path $PSScriptRoot -Parent
if (-not $AndroidHome) {
  $AndroidHome = @(
    "$env:LOCALAPPDATA\Android\Sdk",
    "C:\Users\kevin\tradcomm\.tooling\android-sdk",
    "C:\Android\Sdk"
  ) | Where-Object { Test-Path $_ } | Select-Object -First 1
}
if (-not $AndroidHome) { throw 'Set ANDROID_HOME to the Android SDK.' }
if (-not $JavaHome -or -not (Test-Path (Join-Path $JavaHome 'jre\lib\rt.jar'))) {
  $JavaHome = @(
    "$Repo\.tools\jdk8\jdk8u514-b01",
    "C:\Program Files\Eclipse Adoptium\jdk8u514-b01",
    "C:\Program Files\Java\jdk1.8.0_202"
  ) | Where-Object { Test-Path (Join-Path $_ 'jre\lib\rt.jar') } | Select-Object -First 1
}
if (-not $JavaHome) { throw 'cargo-quad-apk needs JDK 8 (rt.jar); set JAVA_HOME.' }

$ndkRoot = Join-Path $AndroidHome 'ndk'
$ndk = Get-ChildItem $ndkRoot -Directory | Sort-Object Name -Descending | Select-Object -First 1
if (-not $ndk) { throw "No NDK under $ndkRoot" }
$bin = Join-Path $ndk.FullName 'toolchains\llvm\prebuilt\windows-x86_64\bin'
$sys = Join-Path $ndk.FullName 'toolchains\llvm\prebuilt\windows-x86_64\sysroot\usr\lib\aarch64-linux-android'

# NDK 28 removed the per-target binutils wrappers that cargo-quad-apk expects.
foreach ($triple in @('aarch64-linux-android', 'x86_64-linux-android')) {
  $pairs = @{
    'llvm-ar.exe'      = "$triple-ar.exe"
    'llvm-ranlib.exe'  = "$triple-ranlib.exe"
    'ld.lld.exe'       = "$triple-ld.exe"
    'llvm-readelf.exe' = "$triple-readelf.exe"
  }
  foreach ($src in $pairs.Keys) {
    $dst = Join-Path $bin $pairs[$src]
    if (-not (Test-Path $dst)) { Copy-Item (Join-Path $bin $src) $dst }
  }
  $sys = Join-Path $ndk.FullName "toolchains\llvm\prebuilt\windows-x86_64\sysroot\usr\lib\$triple"
  if (-not (Test-Path (Join-Path $sys 'libunwind.a'))) {
    $clangLib = Get-ChildItem (Join-Path $ndk.FullName 'toolchains\llvm\prebuilt\windows-x86_64\lib\clang') -Directory |
      Sort-Object Name -Descending | Select-Object -First 1
    $arch = if ($triple -like 'aarch64*') { 'aarch64' } else { 'x86_64' }
    $unwind = Join-Path $clangLib.FullName "lib\linux\$arch\libunwind.a"
    if (Test-Path $unwind) { Copy-Item $unwind (Join-Path $sys 'libunwind.a') }
  }
}
if (-not (Test-Path (Join-Path $AndroidHome "build-tools\$BuildTools\dx.exe"))) {
  throw "Missing $AndroidHome\build-tools\$BuildTools\dx.exe; see docs/ANDROID.md."
}

# cargo-quad-apk always selects the highest build-tools version. Hide newer
# versions from it, and restore them in a finally block.
$bt = Join-Path $AndroidHome 'build-tools'
$hidden = @()
Get-ChildItem $bt -Directory | Where-Object { $_.Name -ne $BuildTools -and $_.Name -match '^\d' } | ForEach-Object {
  $target = Join-Path $AndroidHome (".disabled-build-tools-" + $_.Name)
  Move-Item $_.FullName $target
  $hidden += [pscustomobject]@{ Original = $_.FullName; Hidden = $target }
}

$env:ANDROID_HOME = $AndroidHome
$env:ANDROID_SDK_ROOT = $AndroidHome
$env:NDK_HOME = $ndk.FullName
$env:JAVA_HOME = $JavaHome
$env:PATH = "$JavaHome\bin;$AndroidHome\platform-tools;$env:PATH"

# cargo-quad-apk embeds a Cargo library that predates lockfile v4. Modern
# Cargo writes v4; use a v3 copy for this build and restore the original.
$lockPath = Join-Path $PSScriptRoot 'Cargo.lock'
$lockOriginal = [System.IO.File]::ReadAllText($lockPath)
$lockChanged = $false
if ($lockOriginal -match 'version = 4') {
  [System.IO.File]::WriteAllText($lockPath, ($lockOriginal -replace 'version = 4', 'version = 3'))
  $lockChanged = $true
}

Push-Location $PSScriptRoot
try {
  cargo quad-apk build @args
  if ($LASTEXITCODE -ne 0) { throw "cargo quad-apk failed ($LASTEXITCODE)" }

  # cargo-quad-apk derives the .so name from the Cargo target name, while the
  # generated Java loads the sanitized package name. Rename the two ABI
  # entries, realign, and re-sign with the debug key. See docs/ANDROID.md.
  $apkDir = Join-Path $PSScriptRoot 'target\android-artifacts\debug\apk'
  $apk = Join-Path $apkDir 'alien-alley.apk'
  $unaligned = Join-Path $apkDir 'alien-alley-renamed-unaligned.apk'
  $aligned = Join-Path $apkDir 'alien-alley-renamed-aligned.apk'
  $signed = Join-Path $apkDir 'alien-alley-renamed.apk'
  python (Join-Path $Repo 'tools\android_rename_libs.py') $apk $unaligned
  if ($LASTEXITCODE -ne 0) { throw 'APK library rename failed' }
  & (Join-Path $AndroidHome "build-tools\$BuildTools\zipalign.exe") -f -p 4 $unaligned $aligned
  if ($LASTEXITCODE -ne 0) { throw 'zipalign failed' }
  $keystore = Join-Path $env:USERPROFILE '.android\debug.keystore'
  if (-not (Test-Path $keystore)) { throw "Debug keystore not found: $keystore" }
  & (Join-Path $AndroidHome "build-tools\$BuildTools\apksigner.bat") sign `
    --ks $keystore --ks-pass pass:android --key-pass pass:android `
    --ks-key-alias androiddebugkey --out $signed $aligned
  if ($LASTEXITCODE -ne 0) { throw 'apksigner failed' }
  Move-Item -Force $signed $apk
  Remove-Item $unaligned, $aligned -ErrorAction SilentlyContinue
  Write-Host "APK: target/android-artifacts/debug/apk/alien-alley.apk"
} finally {
  Pop-Location
  if ($lockChanged) { [System.IO.File]::WriteAllText($lockPath, $lockOriginal) }
  foreach ($h in $hidden) { Move-Item $h.Hidden $h.Original }
}

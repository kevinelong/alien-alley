# Build the Android APK for Alien Alley (Rust/macroquad).
#
# This uses the historical cargo-quad-apk/miniquad toolchain, which predates
# Android build-tools 31+, JDK 9+ and the unified NDK wrappers. The script
# installs the small compatibility shims in the local SDK and restores the
# build-tools layout even if the build fails.
#
# Prerequisites:
#   rustup target add aarch64-linux-android
#   cargo install cargo-quad-apk --locked
#   Android SDK: platform 33, build-tools 30.0.3, NDK 28.2
#   JDK 8 (rt.jar); JDK 17 cannot be used by cargo-quad-apk
#   a dx.exe shim in build-tools/30.0.3 (see docs/ANDROID.md)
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
if (-not $JavaHome) {
  $JavaHome = @(
    "$Repo\.tools\jdk8\jdk8u514-b01",
    "C:\Program Files\Eclipse Adoptium\jdk8u514-b01",
    "C:\Program Files\Java\jdk1.8.0_202"
  ) | Where-Object { Test-Path $_ } | Select-Object -First 1
}
if (-not $JavaHome) { throw 'cargo-quad-apk needs JDK 8 (rt.jar); set JAVA_HOME.' }

$ndkRoot = Join-Path $AndroidHome 'ndk'
$ndk = Get-ChildItem $ndkRoot -Directory | Sort-Object Name -Descending | Select-Object -First 1
if (-not $ndk) { throw "No NDK under $ndkRoot" }
$bin = Join-Path $ndk.FullName 'toolchains\llvm\prebuilt\windows-x86_64\bin'
$sys = Join-Path $ndk.FullName 'toolchains\llvm\prebuilt\windows-x86_64\sysroot\usr\lib\aarch64-linux-android'

# NDK 28 removed the per-target binutils wrappers that cargo-quad-apk expects.
$pairs = @{
  'llvm-ar.exe'      = 'aarch64-linux-android-ar.exe'
  'llvm-ranlib.exe'  = 'aarch64-linux-android-ranlib.exe'
  'ld.lld.exe'       = 'aarch64-linux-android-ld.exe'
  'llvm-readelf.exe' = 'aarch64-linux-android-readelf.exe'
}
foreach ($src in $pairs.Keys) {
  $dst = Join-Path $bin $pairs[$src]
  if (-not (Test-Path $dst)) { Copy-Item (Join-Path $bin $src) $dst }
}
if (-not (Test-Path (Join-Path $sys 'libunwind.a'))) {
  $clangLib = Get-ChildItem (Join-Path $ndk.FullName 'toolchains\llvm\prebuilt\windows-x86_64\lib\clang') -Directory |
    Sort-Object Name -Descending | Select-Object -First 1
  $unwind = Join-Path $clangLib.FullName 'lib\linux\aarch64\libunwind.a'
  if (Test-Path $unwind) { Copy-Item $unwind (Join-Path $sys 'libunwind.a') }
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
Push-Location $PSScriptRoot
try {
  cargo quad-apk build @args
  if ($LASTEXITCODE -ne 0) { throw "cargo quad-apk failed ($LASTEXITCODE)" }
  Write-Host "APK: target/android-artifacts/debug/apk/alien-alley.apk"
} finally {
  Pop-Location
  foreach ($h in $hidden) { Move-Item $h.Hidden $h.Original }
}

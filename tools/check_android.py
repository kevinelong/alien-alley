#!/usr/bin/env python3
"""Verify the built Android APK: version, ABIs, native library names, signature."""
from __future__ import annotations

import os
import re
import subprocess
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
APK = ROOT / "rust/target/android-artifacts/debug/apk/alien-alley.apk"
SDK = Path(os.environ.get("ANDROID_HOME", r"C:\Users\kevin\tradcomm\.tooling\android-sdk"))
BUILD_TOOLS = SDK / "build-tools/30.0.3"


def version() -> str:
    text = (ROOT / "rust/Cargo.toml").read_text(encoding="utf-8")
    m = re.search(r'^version\s*=\s*"([^"]+)"', text, re.M)
    if not m:
        raise SystemExit("Cargo version missing")
    return m.group(1)


def main() -> int:
    if not APK.exists():
        print(f"missing APK: {APK}", file=sys.stderr)
        return 2
    expected = version()
    with zipfile.ZipFile(APK) as z:
        names = set(z.namelist())
    required = {
        "lib/arm64-v8a/libalienalley.so",
        "lib/x86_64/libalienalley.so",
    }
    missing = sorted(required - names)
    if missing:
        print(f"missing native libraries: {missing}", file=sys.stderr)
        return 1

    aapt = BUILD_TOOLS / "aapt.exe"
    if aapt.exists():
        proc = subprocess.run([str(aapt), "dump", "badging", str(APK)],
                              capture_output=True, text=True, errors="replace")
        badging = proc.stdout
        m = re.search(r"versionName='([^']+)'", badging)
        if not m or m.group(1) != expected:
            print(f"APK version mismatch: expected {expected}, got {m.group(1) if m else 'none'}",
                  file=sys.stderr)
            return 1
        if "native-code: 'arm64-v8a' 'x86_64'" not in badging:
            print("APK ABI list mismatch", file=sys.stderr)
            return 1
        if "package: name='com.kevinelong.alienalley'" not in badging:
            print("APK package name mismatch", file=sys.stderr)
            return 1

    signer = BUILD_TOOLS / "apksigner.bat"
    if signer.exists():
        proc = subprocess.run([str(signer), "verify", "--print-certs", str(APK)],
                              capture_output=True, text=True, errors="replace")
        if proc.returncode != 0 or "Android Debug" not in proc.stdout:
            print("APK signature verification failed", file=sys.stderr)
            print(proc.stdout[-1500:], file=sys.stderr)
            print(proc.stderr[-1500:], file=sys.stderr)
            return 1
    print(f"Android APK: PASS version={expected} ABIs=arm64-v8a,x86_64 libs=libalienalley")
    return 0


if __name__ == "__main__":
    sys.exit(main())

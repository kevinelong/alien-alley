#!/usr/bin/env python3
"""Run Rust, HTML and Android package regressions for Alien Alley."""
from __future__ import annotations

import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def run(name: str, cmd: list[str]) -> bool:
    print(f"\n== {name} ==")
    proc = subprocess.run(cmd, cwd=ROOT)
    if proc.returncode != 0:
        print(f"{name}: FAIL ({proc.returncode})", file=sys.stderr)
        return False
    print(f"{name}: PASS")
    return True


def main() -> int:
    checks = [
        ("Rust mechanics", ["cargo", "test", "--manifest-path", "rust/Cargo.toml"]),
        ("HTML build", [sys.executable, "tools/build_html.py"]),
        ("HTML browser regressions", [sys.executable, "tools/html_regression.py"]),
        ("Android APK", [sys.executable, "tools/check_android.py"]),
    ]
    results = [run(name, cmd) for name, cmd in checks]
    print("\n== Summary ==")
    for (name, _), ok in zip(checks, results):
        print(f"{'PASS' if ok else 'FAIL'} {name}")
    return 0 if all(results) else 1


if __name__ == "__main__":
    sys.exit(main())

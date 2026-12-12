#!/usr/bin/env python3
"""Run web/regression.html in headless Chrome against the built game."""
from __future__ import annotations

import html
import http.server
import json
import os
import re
import socket
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CHROME_CANDIDATES = [
    os.environ.get("CHROME_PATH", ""),
    r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
]


def free_port() -> int:
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def main() -> int:
    if not (ROOT / "alien-alley.html").exists():
        print("missing alien-alley.html; run python tools/build_html.py", file=sys.stderr)
        return 2
    chrome = next((Path(p) for p in CHROME_CANDIDATES if p and Path(p).exists()), None)
    if chrome is None:
        print("Chrome not found; set CHROME_PATH", file=sys.stderr)
        return 2

    port = free_port()
    handler = lambda *a, **kw: http.server.SimpleHTTPRequestHandler(  # noqa: E731
        *a, directory=str(ROOT), **kw
    )
    server = http.server.ThreadingHTTPServer(("127.0.0.1", port), handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    url = f"http://127.0.0.1:{port}/web/regression.html"
    with tempfile.TemporaryDirectory(prefix="aa-chrome-") as profile:
        cmd = [
            str(chrome),
            "--headless=new",
            "--disable-gpu",
            "--no-first-run",
            "--no-default-browser-check",
            "--allow-running-insecure-content",
            f"--user-data-dir={profile}",
            "--window-size=1200,1000",
            "--virtual-time-budget=15000",
            "--run-all-compositor-stages-before-draw",
            "--dump-dom",
            url,
        ]
        try:
            proc = subprocess.run(
                cmd, capture_output=True, text=True, encoding="utf-8", errors="replace",
                timeout=60,
            )
        finally:
            server.shutdown()
    dom = proc.stdout
    match = re.search(r"REGRESSION_RESULTS:(.*?)</pre>", dom, re.S)
    if not match:
        print("No regression results in DOM", file=sys.stderr)
        print(dom[-3000:], file=sys.stderr)
        return 1
    raw = html.unescape(match.group(1)).strip()
    try:
        data = json.loads(raw)
    except json.JSONDecodeError:
        print(f"Unparseable regression results: {raw[:1000]}", file=sys.stderr)
        return 1
    for row in data.get("results", []):
        mark = "PASS" if row.get("ok") else "FAIL"
        detail = row.get("detail") if row.get("ok") else row.get("error")
        print(f"[{mark}] {row.get('name')}" + (f" - {detail}" if detail else ""))
    passed = bool(data.get("pass"))
    print(f"HTML regression: {'PASS' if passed else 'FAIL'}")
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main())

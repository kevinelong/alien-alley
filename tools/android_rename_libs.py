#!/usr/bin/env python3
"""Repack an APK with the Java-visible native library name.

cargo-quad-apk names the .so from the Cargo target (`libalien-alley.so`) but
generates `System.loadLibrary("alienalley")`. Rename the two ABI entries
without touching any other zip entry; zipalign/apksigner run afterwards.
"""
import sys
import zipfile


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: android_rename_libs.py SRC.apk DST.apk", file=sys.stderr)
        return 2
    src, dst = sys.argv[1], sys.argv[2]
    renamed = 0
    with zipfile.ZipFile(src) as zi, zipfile.ZipFile(dst, "w") as zo:
        for info in zi.infolist():
            name = info.filename
            if name.endswith("/libalien-alley.so"):
                name = name[:-len("libalien-alley.so")] + "libalienalley.so"
                renamed += 1
            out = zipfile.ZipInfo(name, info.date_time)
            out.compress_type = info.compress_type
            out.external_attr = info.external_attr
            out.internal_attr = info.internal_attr
            out.create_system = info.create_system
            zo.writestr(out, zi.read(info.filename))
    if renamed == 0:
        print("no libalien-alley.so entries found", file=sys.stderr)
        return 1
    print(f"renamed {renamed} native libraries -> {dst}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

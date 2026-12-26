#!/usr/bin/env python3
"""🧊️ Exits 0 while .cache/live-tree/view may be written, else 1 with the reason: python3 view-may-write.py. The view is
frozen once the first line of freeze.md holds "view: frozen"; every script that writes the view asks here first."""
import pathlib, sys

marker = pathlib.Path(__file__).resolve().parent / "freeze.md"
line = marker.read_text(encoding="utf8").split("\n", 1)[0] if marker.exists() else ""
if "view: frozen" in line:
    print("NOT NOW:", line[:200], file=sys.stderr)
    sys.exit(1)

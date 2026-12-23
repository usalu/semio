#!/usr/bin/env python3
"""📢️ Adds the notice of `raster.paint.alpha-locked` to the fault notice table. `--check` writes nothing.

Run from the repository root in an edit phase (the table is Rust); a second run changes nothing."""
import sys, pathlib

TABLE = pathlib.Path("✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📢️fault-notices/🦀️.rs")
ANCHOR = '            ("raster.retouch.pixels-only",'
LINE = '            ("raster.paint.alpha-locked", LocalizedLabel::native("The layer\'s transparent pixels are locked. Unlock them to erase or clear.", "Die transparenten Pixel der Ebene sind gesperrt. Zum Radieren oder Leeren entsperren.")),\n'

text = TABLE.read_text(encoding="utf-8")
if '"raster.paint.alpha-locked"' in text:
    sys.exit(print("0 files would change"))
if text.count(ANCHOR) != 1:
    sys.exit(f"{TABLE}: {text.count(ANCHOR)}× instead of 1× {ANCHOR!r}; nothing written")
if "--check" not in sys.argv:
    TABLE.write_text(text.replace(ANCHOR, LINE + ANCHOR), encoding="utf-8")
print("1 file", "would change" if "--check" in sys.argv else "changed")

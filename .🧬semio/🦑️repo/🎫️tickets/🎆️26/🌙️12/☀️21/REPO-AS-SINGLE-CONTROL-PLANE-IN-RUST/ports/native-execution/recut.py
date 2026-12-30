#!/usr/bin/env python3
"""✂️ Cuts named files of the tested copy anew into one patch: python3 -I recut.py <repository> <tested copy> <patch> <file>… (a file the patch already has is replaced in place, any other is added)."""
import re, subprocess, sys
from pathlib import Path

root, copy, patch = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), Path(sys.argv[3])
parts = [part for part in re.split(r"(?=^diff --git )", patch.read_text("utf-8") if patch.exists() else "", flags=re.M) if part]
for name in sys.argv[4:]:
    known = (root / name).is_file()
    text = subprocess.run(["diff", "-u", "--label", f"a/{name}" if known else "/dev/null", "--label", f"b/{name}", str(root / name) if known else "/dev/null", str(copy / name)], capture_output=True, text=True).stdout
    if not text: sys.exit(f"no difference: {name}")
    section = f"diff --git a/{name} b/{name}\n" + ("" if known else "new file mode 100644\n") + text
    at = [index for index, part in enumerate(parts) if part.startswith(f"diff --git a/{name} b/{name}\n")]
    if at: parts[at[0]] = section
    else: parts.append(section)
patch.write_text("".join(parts), "utf-8")
print(patch.name, len(parts), "files")

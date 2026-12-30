#!/usr/bin/env python3
"""🩹️ Applies the open patches in their order to copies of only the live files they touch: python3 -I chain-check.py <repository> <new scratch folder>"""
import re, shutil, subprocess, sys
from pathlib import Path

here = Path(__file__).resolve().parent
root, work = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
work.mkdir()
order = [here / f"{name}.patch" for name in ("with-outcomes/after-packages", "15-teaching-lock", "9b-remove-nx", "9c-nx-request", "10-default-semio")]
bad = 0
for patch in order:
    text = patch.read_text("utf-8")
    for name in re.findall(r"^(?:\+\+\+|---) [ab]/(\S.*?)(?:\t.*)?$", text, re.M):
        if (root / name).is_file() and not (work / name).exists():
            (work / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(root / name, work / name)
    done = subprocess.run(["patch", "-p1", "-E", "-N", "--verbose", "-i", str(patch)], cwd=work, capture_output=True, text=True)
    wrong = [line for line in done.stdout.splitlines() if re.search(r"offset|fuzz|failed|FAILED|ignored", line)]
    bad += bool(done.returncode or wrong)
    print(patch.name, "exit", done.returncode, "hunks", done.stdout.count("succeeded"), *wrong[:12], sep="  ")
sys.exit(bool(bad))

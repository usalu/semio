#!/usr/bin/env python3
"""🧮️ Says which of the plugin components compile, from every returned round: python3 plugin-state.py [round …]; for the rounds named it prints each error once with its place."""
import glob, os, re, sys

ROOT = next(p for p in __import__("pathlib").Path(__file__).resolve().parents if (p / ".cache").is_dir())
state = {}
for path in sorted(glob.glob(f"{ROOT}/.cache/f/remote-operations/day/*/cargo.log"), key=os.path.getmtime):
    run = path.split("/")[-2]
    if not re.match(r"crates-(r[3-9]|r1\d|plugins)|plugins|component", run):
        continue
    text = re.sub(r"\x1b\[[0-9;]*m", "", open(path, encoding="utf8", errors="replace").read())
    found = {name.replace("_", "-") for name in re.findall(r'"name":"(semio[_-]hub[_-][\w-]*?component)"', text)}
    red = sorted(set(re.findall(r"could not compile `([^`]+)`", text)))
    state.update(dict.fromkeys(found, run))
    if run in sys.argv[1:]:
        print("==", run, len(found), "components, red:", red)
        seen = set()
        for hit in re.finditer(r"^error(?:\[E\d+\])?:.*\n\s*--> [^\n]*", text, re.M):
            line = hit[0].replace(".cache/f/w/0/t/", "")
            if line in seen or len(seen) > 40:
                continue
            seen.add(line)
            head, place = line.split("\n")[:2]
            print("  ", head[:170], "|", place.strip()[-125:])
print(len(state), "compile:", " ".join(sorted(name.replace("semio-hub-", "").replace("-component", "") for name in state)))

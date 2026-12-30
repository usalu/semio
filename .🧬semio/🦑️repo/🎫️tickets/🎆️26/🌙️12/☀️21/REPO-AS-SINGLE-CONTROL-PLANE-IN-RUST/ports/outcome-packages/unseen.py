"""🔦️ Lists sentences that hold both languages in one Rust string, which the law does not see because no print macro holds them: python3 -I unseen.py <tree>"""
import collections, pathlib, re, sys

home = pathlib.Path(sys.argv[1]) / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
STRING = re.compile(r'"((?:[^"\\]|\\.)*)"')
GERMAN = re.compile(r"[äöüßÄÖÜ]|\b(?:ist|nicht|sind|wird|wurde|der|die|das|den|dem|fehlt|kein|keine|und|unbekannte?r?|bereit|entfernt|fehlendes|fehlerhafte|Pfade)\b")
OWNERS = [("sync-ready", ("🤝️shared-worktree/",)), ("not compiled, turn 20", ("📚️library/🏗️build/🩺️doctor/🔎️probes/💾️storage/",)),
          ("interface labels", ("🎛️dashboard/🖥️terminal/🌐️labels/", "🎛️dashboard/🤖️journey-driver/", "🎛️dashboard/🎛️console/⌨️terminal/"))]
found = collections.defaultdict(list)
for path in sorted(home.rglob("*.rs")):
    name = str(path.relative_to(home))
    if any(part in ("target", "node_modules") or "tests" in part for part in path.parts):
        continue
    for number, line in enumerate(path.read_text(encoding="utf8").split("\n"), 1):
        if line.lstrip().startswith("//"):
            continue
        for text in STRING.findall(line):
            left, slash, right = text.partition(" / ")
            if slash and re.search(r"[a-z]{3}", left) and GERMAN.search(right):
                owner = next((owner for owner, starts in OWNERS if name.startswith(starts)), "open")
                found[owner].append(f"{name}:{number}")
for owner, rows in found.items():
    print(f"{owner}: {len(rows)}", *(rows if owner == "open" else []), sep="\n  ")

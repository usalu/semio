"""🧱️ Lists crates of a tree whose library root, declared or default, does not exist. Usage: python3 -I <this file> <tree>"""
import os, re, sys

for base in ("✏️s", "🌎️hub", "🧰️framework"):
    for folder, folders, files in os.walk(os.path.join(sys.argv[1], base)):
        folders[:] = [name for name in folders if name not in ("node_modules", "target")]
        if "Cargo.toml" in files:
            lib = re.search(r'^\[lib\]\n((?:[^\[\n][^\n]*\n?|\n)*)', open(os.path.join(folder, "Cargo.toml"), encoding="utf8").read(), re.M)
            path = lib and re.search(r'^path\s*=\s*"([^"]+)"', lib[1], re.M)
            if path and not os.path.exists(os.path.normpath(os.path.join(folder, path[1]))):
                print(os.path.relpath(os.path.normpath(os.path.join(folder, path[1])), sys.argv[1]))

"""🧾️ Gives every workspace manifest of the frozen copy ~/.lp/src the live tree's version without the members and path dependencies the copy does not hold. Usage: lowpoly-manifests.py"""
import os
import re

LIVE = os.path.realpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../../../.."))
COPY = os.path.expanduser("~/.lp/src")

for folder, folders, files in os.walk(COPY):
    folders[:] = [name for name in folders if name not in {"node_modules", "target", ".git", ".cache", "dist", ".🧬semio"}]
    relative = os.path.relpath(folder, COPY)
    live = os.path.join(LIVE, relative, "Cargo.toml")
    if "Cargo.toml" not in files or not os.path.isfile(live):
        continue
    text = open(live, encoding="utf-8").read()
    if not re.search(r"(?m)^[ \t]*\[workspace[\].]", text):
        continue

    def held(path):
        return "*" in path or os.path.isfile(os.path.join(folder, path, "Cargo.toml"))

    text = re.sub(r'(?m)^[ \t]*"([^"\n]*📦️packages/🦀️rust)",?\n', lambda found: found[0] if held(found[1]) else "", text)
    text = re.sub(r'(?m)^[ \t]*\[workspace\.dependencies\.[\w-]+\]\n[ \t]*path = "([^"]+)"\n(?:[ \t]*[\w-]+ = [^\n]*\n)*', lambda found: found[0] if held(found[1]) else "", text)
    text = re.sub(r'(?m)^[ \t]*[\w-]+ = \{[^\n}]*\bpath = "([^"]+)"[^\n}]*\}\n', lambda found: found[0] if held(found[1]) else "", text)
    target = os.path.join(folder, "Cargo.toml")
    if open(target, encoding="utf-8").read() != text:
        open(target, "w", encoding="utf-8").write(text)
        print(relative)

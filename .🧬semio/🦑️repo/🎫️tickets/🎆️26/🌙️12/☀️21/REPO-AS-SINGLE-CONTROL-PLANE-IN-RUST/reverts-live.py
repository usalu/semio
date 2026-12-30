"""🔙️ Names every line of a patch that removes what another patch of the ticket added: python3 -I reverts-live.py <patch folder>…"""
import os, sys

HOME = os.path.join(os.path.dirname(os.path.abspath(__file__)), "ports")


def rows(path, sign):
    name = None
    with open(path, encoding="utf8", errors="replace") as lines:
        for line in lines:
            if line.startswith("+++ "):
                name = line[4:].split("\t")[0].strip().strip('"')
            elif line.startswith("--- "):
                continue
            elif line[:1] == sign and len(line.strip()) > 25:
                yield name, line[1:].strip()


def patches(folder):
    for home, _, files in os.walk(folder):
        yield from (os.path.join(home, file) for file in files if file.endswith(".patch"))


asked = [os.path.abspath(folder) for folder in sys.argv[1:]]
added = {}
for path in patches(HOME):
    if not any(path.startswith(folder + os.sep) for folder in asked):
        for key in rows(path, "+"):
            added.setdefault(key, set()).add(os.path.relpath(os.path.dirname(path), HOME))
for folder in asked:
    for path in patches(folder):
        put = {(name, text) for name, text in rows(path, "+")}
        for name, text in rows(path, "-"):
            if (name, text) in added and (name, text) not in put:
                print(os.path.basename(folder), "removes a line of", ", ".join(sorted(added[name, text])), "in", name[-70:], "|", text[:110])

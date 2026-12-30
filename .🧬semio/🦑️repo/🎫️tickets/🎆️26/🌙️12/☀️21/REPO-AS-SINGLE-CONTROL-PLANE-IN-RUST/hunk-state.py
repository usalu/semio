"""🧩 Says for every hunk of a patch whether the live tree holds its state after, before or neither. Usage: python3 -I hunk-state.py <tree> <patch>..."""
import os, re, sys

def unquote(name):
    if name.startswith('"'):
        name = re.sub(rb'\\([0-7]{3})', lambda m: bytes([int(m[1], 8)]), name[1:-1].encode()).decode("utf-8", "replace")
    return name

def hunks(text):
    path, new, lines = None, False, text.split("\n")
    i = 0
    while i < len(lines):
        line = lines[i]
        if line.startswith("--- "):
            old = unquote(line[4:].split("\t")[0])
        elif line.startswith("+++ "):
            target = unquote(line[4:].split("\t")[0])
            new = old == "/dev/null"
            path = re.sub(r"^[ab]/", "", old if target == "/dev/null" else target)
        match = re.match(r"@@ -\d+(?:,(\d+))? \+\d+(?:,(\d+))? @@", line)
        if match:
            before, after = int(match[1] or 1), int(match[2] or 1)
            pre, post = [], []
            while (before > 0 or after > 0) and i + 1 < len(lines):
                i += 1
                mark, body = lines[i][:1], lines[i][1:]
                if mark in (" ", ""):
                    pre.append(body); post.append(body); before -= 1; after -= 1
                elif mark == "-":
                    pre.append(body); before -= 1
                elif mark == "+":
                    post.append(body); after -= 1
            yield path, new, pre, post
        i += 1

def holds(live, block):
    return ("\n" + "\n".join(block) + "\n") in live if block else False

def state(live, pre, post):
    if live is None:
        return "no file"
    added = [line for line in post if line.strip() and line not in pre]
    if holds(live, post):
        return "in"
    if holds(live, pre):
        return "before"
    present = sum(("\n" + line + "\n") in live for line in added)
    return "lines in" if added and present == len(added) else "changed since"

def main(tree, *patches):
    for patch in patches:
        counts, open_files = {}, {}
        for path, new, pre, post in hunks(open(patch, encoding="utf-8", errors="replace").read()):
            file = os.path.join(tree, path)
            live = "\n" + open(file, encoding="utf-8", errors="replace").read() + "\n" if os.path.isfile(file) else None
            found = state(live, pre, post)
            if found == "no file" and not new and not post:
                found = "in"
            counts[found] = counts.get(found, 0) + 1
            if found not in ("in", "lines in"):
                open_files.setdefault(path, []).append(found)
        print(os.path.relpath(patch, os.path.dirname(os.path.abspath(__file__))), counts)
        for path, found in sorted(open_files.items(), key=lambda item: -len(item[1]))[:6]:
            print("   ", "/".join(path.split("/")[-4:]), {name: found.count(name) for name in set(found)})

main(*sys.argv[1:])

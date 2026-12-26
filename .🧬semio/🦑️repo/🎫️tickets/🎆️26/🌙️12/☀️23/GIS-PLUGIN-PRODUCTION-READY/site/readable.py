"""🔤️ Shortens the v0-mangled names of an open-profile.mjs table to their identifiers. Usage: python3 -I readable.py <table.txt> <minimum ms>"""
import re, sys
def short(name):
    out, at = [], 0
    while at < len(name):
        found = re.compile(r"(\d+)_?").match(name, at)
        if found and int(found[1]) and at + len(found[0]) + int(found[1]) <= len(name) and re.match(r"[A-Za-z_]", name[found.end():] or " "):
            stop = found.end() + int(found[1]); word = name[found.end():stop]; at = stop
            if not re.match(r"semio_|core$|alloc$|component$", word) and word not in out[-3:]: out.append(word)
        else: at += 1
    return "::".join(out[:7]) or name[:90]
for line in open(sys.argv[1], encoding="utf8"):
    found = re.match(r" *(\d+) (.*)", line)
    if not found: print(line.strip()[:90])
    elif int(found[1]) >= int(sys.argv[2]): print(f"{found[1]:>6} {short(found[2]) if found[2].startswith('_R') else found[2][:90]}")

import re, sys, io
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf8")
sites = [l.split(":", 2) for l in open(sys.argv[1], encoding="utf8").read().splitlines()]
files = sorted({s[0].replace("\\", "/") for s in sites})
SKIP = ("pub struct", "impl ", "scene_pack_wire")
changed = 0
for f in files:
    s = open(f, encoding="utf8", newline="").read()
    out, i, n = [], 0, 0
    for m in re.finditer(r"Canvas2dScene \{", s):
        line_start = s.rfind("\n", 0, m.start()) + 1
        line = s[line_start:s.find("\n", m.start())]
        if any(k in line for k in SKIP) or m.start() < i:
            continue
        j, depth = m.end(), 1
        while depth:
            c = s[j]
            depth += (c == "{") - (c == "}")
            j += 1
        body = s[m.end():j - 1]
        if "overlay_layers_json" in body or ".." in body.replace("..=", ""):
            continue
        stripped = body.rstrip()
        tail = body[len(stripped):]
        add = " overlay_layers_json: None" if stripped.endswith(",") else ", overlay_layers_json: None"
        if tail.count("\n"):
            add = add.lstrip() if stripped.endswith(",") else add
            add = ("\n" + re.search(r"\n([ \t]*)\S[^\n]*$", stripped).group(1) if False else "") + add
        out.append(s[i:m.end()] + stripped + add + (tail if not stripped.endswith(",") or True else ""))
        i = j - 1
        n += 1
    if n:
        out.append(s[i:])
        open(f, "w", encoding="utf8", newline="").write("".join(out))
        changed += n
        print(n, f[-70:])
print("sites", changed)

#!/usr/bin/env python3
# 🔁️ Replaces the icon of one operator row per `extension operator emoji` entry, refusing a glyph already used in that extension or missing from the outline face.
import glob, subprocess, struct, sys
base = "✏️s/🔌️plugins/🌊️flow/🧩️extensions"
T = __file__.rsplit("/", 1)[0]
face = open("🧰️framework/🔨️modules/🖼️assets/🔤️fonts/😀️noto-emoji/🌐️complete/📖️regular/🔤️outline.ttf", "rb").read()
tables = {face[12+16*i:16+16*i]: struct.unpack(">I", face[20+16*i:24+16*i])[0] for i in range(struct.unpack(">H", face[4:6])[0])}
o, points = tables[b"cmap"], set()
for i in range(struct.unpack(">H", face[o+2:o+4])[0]):
    s = o + struct.unpack(">I", face[o+8+8*i:o+12+8*i])[0]
    if struct.unpack(">H", face[s:s+2])[0] == 12:
        for g in range(struct.unpack(">I", face[s+12:s+16])[0]):
            a, b, _ = struct.unpack(">III", face[s+16+12*g:s+28+12*g]); points |= set(range(a, b+1))
rows = [l.split("\t") for l in subprocess.run(["python3", "-I", f"{T}/operator-icons.py"], capture_output=True, text=True).stdout.splitlines()]
bare = lambda icon: icon.replace("\ufe0f", "")
files = glob.glob(f"{base}/**/*.rs", recursive=True) + glob.glob(f"{base}/**/🏷️catalogue/🔣️.json", recursive=True) + glob.glob(f"{T}/brep/generate-metadata.py")
for entry in sys.argv[1:]:
    name, operator, new = entry.split()
    old = next(icon for n, op, icon in rows if n == name and op == f"{name}.{operator}")
    used = {bare(icon) for n, _, icon in rows if n == name}
    if bare(new) in used or any(ord(c) not in points for c in bare(new)):
        print("REFUSED", entry, "used" if bare(new) in used else "no glyph"); continue
    short = operator.split(".")[-1]
    keys = [f'"{name}.{operator}"', f"{name}.{operator}|", f'row("{short}",', f'element_definition!("{short}"']
    hits = 0
    for path in files:
        folder = "📐️brep" if name == "brep" else name
        if folder not in path and "generate-metadata" not in path: continue
        lines = open(path).read().split("\n")
        for i, line in enumerate(lines):
            if any(k in line for k in keys) and old in line:
                lines[i] = line.replace(old, new + "\ufe0f", 1); hits += 1
        open(path, "w").write("\n".join(lines))
    rows = [[n, op, new if (n, op) == (name, f"{name}.{operator}") else icon] for n, op, icon in rows]
    print(name, operator, old, new, hits)

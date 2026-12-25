exec(open("apply.py", encoding="utf-8").read())
import subprocess, shutil
HEAD = '<svg\n  xmlns="http://www.w3.org/2000/svg"\n  viewBox="0 0 24 24"\n  fill="none"\n  stroke="currentColor"\n  stroke-width="2"\n  stroke-linecap="round"\n  stroke-linejoin="round"\n>\n'
def svg(*paths):
    return HEAD + "".join(f'  <path d="{d}" />\n' for d in paths) + "</svg>\n"
ICONS = {
    "✍️editing/🅱️bold.svg": svg("M7 5h6a3.5 3.5 0 0 1 0 7H7z", "M7 12h7a3.5 3.5 0 0 1 0 7H7z"),
    "✍️editing/🖋️italic.svg": svg("M19 4h-9", "M14 20H5", "M15 4 9 20"),
    "✍️editing/〰️underline.svg": svg("M6 4v6a6 6 0 0 0 12 0V4", "M4 20h16"),
    "✍️editing/➖️strikethrough.svg": svg("M16 4H9a3 3 0 0 0-2.8 4", "M14 12a4 4 0 0 1 0 8H6", "M4 12h16"),
    "📊️data/↔️align-center.svg": svg("M17 12H7", "M19 18H5", "M21 6H3"),
    "📊️data/➡️align-right.svg": svg("M21 12H9", "M21 18H7", "M21 6H3"),
    "📊️data/🔝️align-top.svg": svg("M4 4h16", "M12 20V9", "m7 14 5-5 5 5"),
    "📊️data/↕️align-middle.svg": svg("M4 12h16", "M12 2v6", "m9 5 3 3 3-3", "M12 22v-6", "m9 19 3-3 3 3"),
    "📊️data/🔚️align-bottom.svg": svg("M4 20h16", "M12 4v11", "m7 10 5 5 5-5"),
    "📊️data/🔄️wrap-text.svg": svg("M3 6h18", "M3 12h15a3 3 0 1 1 0 6h-4", "m16 16-2 2 2 2", "M3 18h7"),
    "📊️data/👈️indent-decrease.svg": svg("M21 12H11", "M21 18H11", "M21 6H3", "m7 9-4 3 4 3"),
    "📊️data/👉️indent-increase.svg": svg("M21 12H11", "M21 18H11", "M21 6H3", "m3 9 4 3-4 3"),
    "📊️data/➕️decimals-increase.svg": svg("M3 19h.01", "M10 5a3 3 0 0 0-3 3v8a3 3 0 0 0 6 0V8a3 3 0 0 0-3-3z", "M18 9v8", "M14.5 13h7"),
    "📊️data/➖️decimals-decrease.svg": svg("M3 19h.01", "M10 5a3 3 0 0 0-3 3v8a3 3 0 0 0 6 0V8a3 3 0 0 0-3-3z", "M15 13h7"),
    "📊️data/🔼️sort-ascending.svg": svg("m3 16 4 4 4-4", "M7 20V4", "M15 4h5l-5 6h5", "M15 20l2.5-6 2.5 6", "M16 18h3"),
    "📊️data/🔽️sort-descending.svg": svg("m3 16 4 4 4-4", "M7 20V4", "M15 14h5l-5 6h5", "M15 10l2.5-6 2.5 6", "M16 8h3"),
}
A = "🧰️framework/🔨️modules/🖼️assets/"
B = "/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
def generated(tree, write):
    out = subprocess.run([B, "gen-icons.ts", tree] + (["write"] if write else []), capture_output=True, text=True, check=True).stdout
    return [line for line in out.splitlines() if line]
for name, body in ICONS.items():
    rel = A + "🔣️icons/" + name
    for p in (f"{N}/{rel}", f"{R}/{rel}"):
        open(p, "w", encoding="utf-8").write(body)
    held = stage(rel)
    open(held, "w", encoding="utf-8").write(body)
changed = generated(N, False)
for rel in changed:
    stage(rel)
assert generated(N, True) == changed
assert generated(R, True) == changed, "trees differ"
for rel in changed:
    os.makedirs(os.path.dirname(f"{F}/tree/{rel}"), exist_ok=True)
    shutil.copyfile(f"{N}/{rel}", f"{F}/tree/{rel}")
    assert open(f"{N}/{rel}", "rb").read() == open(f"{R}/{rel}", "rb").read(), rel
print(len(changed)); print("\n".join(c[-70:] for c in changed))

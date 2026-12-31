"""🔎️ What live changed under a laid source folder, without reading any crate anew: changed files, files that came NEW in the folder of a crate that lies there whole (crate-folder.py takes everything below such a folder), files that are gone, and manifests whose dependencies changed. Only the last asks for a new reading by whole-source.py. Reads only; with --take it lays the changed and the new files into the folder and removes nothing. Files that the overlay, the generators or the release profile wrote are told apart. Usage: python3 -I what-moved.py <laid folder> [--take]"""
import json, os, re, shutil, sys, time

LIVE = "/Users/ueli/Documents/semio/"
folder = os.path.abspath(sys.argv[1])
if (os.path.realpath(folder) + "/").startswith(LIVE):
    raise SystemExit("this is the checkout")
began = time.time()
whole = set(json.load(open(folder + ".json", encoding="utf8"))["crates"])
overlay = set(json.load(open(folder + ".overlay.json", encoding="utf8"))) if os.path.exists(folder + ".overlay.json") else set()
made = "🌎️hub/🧩️compositions/🗄️stdio/🤖️generated/"
mark = "\n# 🎚️ release profile of wasm components"
text = lambda path: open(path, encoding="utf8", errors="replace").read()
links = lambda manifest: sorted(re.findall(r'(?m)^\s*"?([\w-]+)"?(?:\.workspace)?\s*=.*$', "\n".join(part for head, part in re.findall(r"(?ms)^\s*\[([^\]]*)\]\s*$(.*?)(?=^\s*\[|\Z)", manifest) if "dependencies" in head))) + re.findall(r"(?m)^\s*\[(?:.*\.)?dependencies\.([\w-]+)\]", manifest)
laid, places = {}, []
for base, _, names in os.walk(folder):
    for name in names:
        path = os.path.join(base, name)
        laid[os.path.relpath(path, folder)] = os.stat(path)
    if "Cargo.toml" in names:
        named = re.search(r'(?ms)^\[package\][^\[]*?^name\s*=\s*"([^"]+)"', text(os.path.join(base, "Cargo.toml")))
        if named and named[1] in whole:
            places.append(os.path.relpath(base, folder))
changed, gone, anew, reread = [], [], set(), []
for path, held in laid.items():
    if path in overlay or path.startswith(made):
        continue
    try:
        live = os.stat(LIVE + path)
    except FileNotFoundError:
        gone.append(path)
        continue
    if (live.st_size, live.st_mtime_ns) == (held.st_size, held.st_mtime_ns):
        continue
    if path.endswith("Cargo.toml"):
        ours = text(os.path.join(folder, path)).split(mark)[0].rstrip()
        theirs = text(LIVE + path).rstrip()
        if ours == theirs:
            continue
        if links(ours) != links(theirs):
            reread.append(path)
        changed.append(path)
    elif open(LIVE + path, "rb").read() != open(os.path.join(folder, path), "rb").read():
        changed.append(path)
for place in places:
    for base, inner, names in os.walk(LIVE + place):
        inner[:] = [name for name in inner if name not in ("target", ".cache")]
        anew |= {path for path in (os.path.relpath(os.path.join(base, name), LIVE) for name in names) if path not in laid and not path.startswith(made)}
for title, rows in (("changed", changed), ("new", sorted(anew)), ("gone", gone), ("dependencies changed, read anew", reread)):
    print(f"{title}: {len(rows)}", *(f"  {row[-150:]}" for row in rows[:8]), sep="\n")
if "--take" in sys.argv:
    if reread:
        raise SystemExit("nothing taken: run whole-source.py again, the crates needed may be others")
    for path in [*changed, *sorted(anew)]:
        target = os.path.join(folder, path)
        os.makedirs(os.path.dirname(target), exist_ok=True)
        shutil.copy2(LIVE + path, target + ".new")
        os.replace(target + ".new", target)
    print("taken:", len(changed) + len(anew), "- manifests need release-profile-in-source.ts again:", sum(path.endswith("Cargo.toml") for path in changed))
print(f"{len(laid)} files, {len(places)} of {len(whole)} crates found, {time.time() - began:.0f} s")

"""🪶️ Turns link-time optimisation off for release builds in a LAID source folder, never in the checkout: adds `[profile.release] lto = "off"` to the manifest of every play workspace named in <folder>.json (written by whole-source.py), not to the root workspace, whose describing tool is built for the machine itself. A manifest that has a release profile already is refused, before anything is written. Usage: python3 -I lto-off-in-source.py <laid folder> [--check: only tells]"""
import json, os, re, sys

folder = os.path.abspath(sys.argv[1])
if (os.path.realpath(folder) + "/").startswith("/Users/ueli/Documents/semio/"):
    raise SystemExit("this is the checkout, not a laid source")
places = [workspace for workspace, _ in json.load(open(folder + ".json", encoding="utf8"))["plan"] if workspace != "."]
held = {place: open(os.path.join(folder, place, "Cargo.toml"), encoding="utf8").read() for place in places}
done = [place for place, text in held.items() if text.endswith('\n[profile.release]\nlto = "off"\n')]
strange = [place for place, text in held.items() if place not in done and re.search(r"(?m)^\s*\[profile\.release\b", text)]
if strange:
    raise SystemExit(f"a release profile of its own: {strange}")
print(len(places), "workspaces,", len(done), "already without LTO")
if "--check" not in sys.argv:
    for place in places:
        if place in done:
            continue
        path = os.path.join(folder, place, "Cargo.toml")
        with open(path + ".new", "w", encoding="utf8") as file:
            file.write(held[place].rstrip("\n") + '\n\n[profile.release]\nlto = "off"\n')
        os.replace(path + ".new", path)
    print("written:", len(places) - len(done))

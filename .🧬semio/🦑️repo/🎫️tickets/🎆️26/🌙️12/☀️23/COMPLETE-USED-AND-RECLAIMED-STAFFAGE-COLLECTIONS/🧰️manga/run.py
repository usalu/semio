"""🖋️ Runs the manga serialiser of the roll-out ticket, unchanged, on the sheets `<slug>.py` beside this file.

`T2/🧰️manga/author.py` reads its sheets only from its own folder. This runner loads that tool without starting it, points its sheet folder here and starts it
with the program path of the original, so `ink-sections.py`, `b-kit.py` and the rig facts keep resolving in `T2` exactly as the published sheets expect.
A slug of `assign.json` is written to the catalog (or to `--draft <dir>/<slug>.json`); any other slug (a published sibling, for study or proof) needs `--draft`.
The rig facts of an asset are cached by the tool in `T2/🗑️generated/manga/eval/<slug>.json` and rebuilt whenever the realistic asset is newer.

Usage: python3 run.py [--draft <dir>] <slug> ...
       python3 run.py --facts <slug>   (prints the rig and the realistic envelopes per scale; needs no sheet)

@see ../style-notes-manga.md
"""
import glob
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
TICKET = os.path.dirname(HERE)
TOOL = os.path.normpath(os.path.join(TICKET, "../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️manga/author.py"))
CATALOG = os.path.normpath(os.path.join(TICKET, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"))


def folder_of(slug, assigned):
    if slug in assigned:
        return assigned[slug]
    found = glob.glob(os.path.join(glob.escape(CATALOG), "*", slug, "🔣️.json"))
    if len(found) != 1:
        raise SystemExit(f"{slug}: {len(found)} assets of that name in the catalog")
    return os.path.basename(os.path.dirname(os.path.dirname(found[0])))


def tool():
    """📚️ The definitions of the serialiser without its run, started as if from its own folder."""
    source = open(TOOL, encoding="utf-8").read()
    scope = {"__file__": TOOL, "__name__": "manga_author"}
    exec(compile(source[: source.rindex("\nmain()")], TOOL, "exec"), scope)
    return scope


def show(fact):
    """🦴️ The facts a sheet is typed against: view boxes are [min ahead|left, min up|left, max, max] in rest-pose metres."""
    print(f"{fact['slug']}: default pose {fact['defaultPose']}; poses {', '.join(fact['poses'])}; clips {', '.join(fact['clips'])}")
    print("materials:", ", ".join(fact["materials"]))
    for bone in fact["bones"]:
        frame = fact["frames"][bone["id"]]
        print(f"bone {bone['id']} <- {bone['parent']}: origin {frame['o']}, along {frame['u']}, length {bone['lengthM']}")
    for scale, entry in fact["scales"].items():
        print(f"1:{scale}: drawing {entry['representation']}, body {entry['volume']}, lift {entry.get('lift')}, validRange {entry.get('validRange')}")
        for view, box in entry.get("boxRest", {}).items():
            print(f"   {view} rest {box}, default pose {entry['boxDefault'][view]}, realistic shapes {entry['shapes'][view]}")
        if "body" in entry:
            print(f"   body rest (left, up, ahead) {entry['body']['min']} .. {entry['body']['max']}, realistic solids {entry['body']['solids']}, bones {', '.join(entry['body']['bones'])}")


def main():
    args = sys.argv[1:]
    assigned = {row["slug"]: row["folder"] for row in json.load(open(os.path.join(TICKET, "assign.json"), encoding="utf-8"))}
    if args[:1] == ["--facts"]:
        sys.argv = [TOOL]
        scope = tool()
        for slug in args[1:]:
            show(scope["facts"](f"{folder_of(slug, assigned)}/{slug}"))
        return
    draft = []
    if "--draft" in args:
        at = args.index("--draft")
        draft = ["--draft", os.path.abspath(args[at + 1])]
        args = args[:at] + args[at + 2:]
    if not args:
        raise SystemExit(__doc__)
    paths = []
    for slug in args:
        if not os.path.isfile(os.path.join(HERE, slug + ".py")):
            raise SystemExit(f"{slug}: no sheet {os.path.join(HERE, slug + '.py')}")
        if slug not in assigned and not draft:
            raise SystemExit(f"{slug}: not a row of assign.json, so it is only serialised with --draft <dir>")
        folder = folder_of(slug, assigned)
        if not os.path.isfile(os.path.join(CATALOG, folder, slug, "🔣️.json")):
            raise SystemExit(f"{slug}: the realistic asset is not published yet ({folder}/{slug})")
        paths.append(f"{folder}/{slug}")
    sys.argv = [TOOL, *draft, *paths]
    scope = tool()
    scope["HERE"] = HERE
    scope["main"]()


main()

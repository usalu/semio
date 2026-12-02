"""🖋️ Writes manga renditions at any scale from the hand-typed sheets `<slug>.py` beside this file.

A sheet holds `SCALES` (the scales it draws, e.g. `["100", "200", "500"]`), `NOTES` (provenance, used when the rendition file is new), `DECISIONS[scale]`,
`VOLUME_DECISIONS[scale]`, optional `PENS[scale]`, `draw(a, scale)` (2D: every vertex typed in rest-pose metres of its view) and `model(m, scale)` (3D: every
solid typed in grounded rest-pose metres, x ahead, y up, z left). This tool only changes frames (view metres to bone-local, as `T1/🧰️manga-author.py` and
`T1/🧰️manga-volumes-author.py`, whose helpers it loads), rounds and serialises. Scales of the rendition file that the sheet does not list stay untouched;
a scale the realistic asset does not draw is skipped (a rendition never offers it), unless the sheet lists it in `VOLUME_ONLY`: then only its body is written (the engine allows `volumes[k]` without `representations[k]` exactly there).

Usage: python3 author.py [--draft <dir>] <category>/<slug> ...   (`--draft` writes `<dir>/<slug>.json` instead of the catalog)
"""
import glob
import json
import math
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
T2 = os.path.dirname(HERE)
T1 = os.path.normpath(os.path.join(T2, "../../☀️29/STAFFAGE-STYLES-REALISTIC-GOOFY-AQUARELL-MANGA-FUTURISTIC-RETRO"))
STAFFAGE = os.path.normpath(os.path.join(T2, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage"))
CREATED = "2026-11-30"


def helpers(name):
    """📚️ The definitions of a T1 author tool without its `main()` run."""
    source = open(os.path.join(T1, name)).read()
    scope = {"__file__": os.path.join(T1, name)}
    exec(compile(source[: source.rindex("\nmain()")], name, "exec"), scope)
    return scope


FLAT, SOLID = helpers("🧰️manga-author.py"), helpers("🧰️manga-volumes-author.py")


def facts(path):
    slug = path.split("/")[1]
    cache = os.path.join(T2, "🗑️generated/manga/eval", slug + ".json")
    if not os.path.exists(cache):
        bun = sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")) + glob.glob(os.path.join(STAFFAGE, "../../../.cache/b/t/m/bun/*/bun")))
        subprocess.run([bun[0], os.path.join(HERE, "eval.ts"), path], check=True, capture_output=True)
    return json.load(open(cache))


def main():
    args = sys.argv[1:]
    draft = None
    if "--draft" in args:
        draft = args[args.index("--draft") + 1]
        args = [a for i, a in enumerate(args) if a != "--draft" and args[i - 1] != "--draft"]
    for path in args:
        category, slug = path.split("/")
        fact = facts(path)
        scope = {**{k: FLAT[k] for k in ("P", "G", "S", "R", "L", "KL", "E", "K", "mx", "my", "text")}, "math": math}
        sheet_file = os.path.join(HERE, slug + ".py")
        exec(compile(open(sheet_file).read(), sheet_file, "exec"), scope)
        target = os.path.join(STAFFAGE, "🗂️catalog", category, slug, "🎭️styles/manga/🔣️.json")
        if os.path.exists(target):
            document = json.load(open(target))
        else:
            document = {"$schema": "../../../../../🧬️schema/🎭️style/🔣️.json", "version": "semio.staffage-style/v1", "rendition": {"asset": slug, "style": "manga", "provenance": {"author": scope.get("AUTHOR", "semio manga atelier (Claude)"), "method": "handcrafted", "created": scope.get("CREATED", CREATED), "notes": scope["NOTES"]}, "representations": {}, "volumes": {}}}
        rendition = document["rendition"]
        for scale in scope["SCALES"]:
            real = fact["scales"][scale]
            if real["representation"] != "authored" and real["volume"] == "authored" and scale in scope.get("VOLUME_ONLY", ()):
                model = SOLID["Model"](slug, fact["frames"], fact["scales"]["50"]["lift"], fact["materials"])
                scope["model"](model, scale)
                rendition["volumes"][scale] = {"status": "authored", "denominator": int(scale), "body": model.serialise(), "decisions": scope["VOLUME_DECISIONS"][scale]}
                print(f"{slug} 1:{scale}: no drawing in the realistic asset, body only, solids {len(model.solids)}")
                continue
            if real["representation"] != "authored" or real["volume"] != "authored":
                print(f"{slug} 1:{scale}: skipped, the realistic asset has no authored drawing and body there")
                continue
            sheet = FLAT["Sheet"].__new__(FLAT["Sheet"])
            sheet.slug, sheet.affines, sheet.lift, sheet.views, sheet.pens = slug, fact["affines"], real["lift"], {"elevation": [], "front": [], "plan": []}, scope.get("PENS", {}).get(scale, {})
            scope["draw"](sheet, scale)
            model = SOLID["Model"](slug, fact["frames"], real["lift"], fact["materials"])
            scope["model"](model, scale)
            rendition["representations"][scale] = {"status": "authored", "denominator": int(scale), "validRange": real["validRange"], "geometry": sheet.views, "decisions": scope["DECISIONS"][scale]}
            rendition["volumes"][scale] = {"status": "authored", "denominator": int(scale), "body": model.serialise(), "decisions": scope["VOLUME_DECISIONS"][scale]}
            print(f"{slug} 1:{scale}: shapes {'/'.join(str(len(v)) for v in sheet.views.values())}, solids {len(model.solids)}")
        for member in ("representations", "volumes"):
            rendition[member] = {key: rendition[member][key] for key in sorted(rendition[member], key=int)}
        out = target if draft is None else os.path.join(draft, slug + ".json")
        os.makedirs(os.path.dirname(out), exist_ok=True)
        open(out, "w").write(FLAT["dump"](document) + "\n")
        print("->", out)


main()

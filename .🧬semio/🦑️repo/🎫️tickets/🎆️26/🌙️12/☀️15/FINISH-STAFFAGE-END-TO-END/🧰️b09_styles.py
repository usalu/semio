"""🎭️ Styled drawings of batch b09 at a scale the realistic asset newly draws.

Every rendition of the batch was hand-set by its style worker in a per-asset sheet of the roll-out ticket (`T2/🧰️<style>/<slug>.py`), with its own column of numbers for 1:500;
those sheets wrote only the 1:500 body because the realistic asset drew nothing there. Now that it does, this runner lets each sheet state its own drawing of that scale
(the same hand-set parts as its body, in the same hand as its finer scales), takes `representations[k]` from what the sheet wrote, puts the rendition file back byte for byte
and inserts only that one object as text. It refuses a sheet whose body no longer equals the body in the catalog. No geometry lives here.

Usage: python3 🧰️b09_styles.py <scale> <slug> [style …]     (needs the input sheets of the kits: see 🧾️b09.md)
"""
import json
import os
import re
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "../../../../../../.."))
T2 = os.path.join(ROOT, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES")
CATALOG = os.path.join(ROOT, "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog")
WORK = os.environ.get("B09_WORK", os.path.join(HERE, "🗑️generated", "b09", "work"))  # backups, drafts and `fut/<slug>.json` (the output of `🔎️inspect-c.ts <category/slug> --json`)
CATEGORY = "🔌️appliances"
STYLES = ("goofy", "aquarell", "manga", "futuristic", "retro")
DECODER = json.JSONDecoder()


def span(source, member, key):
    """(key start, value end) of `"key": {…}` inside the object of `"member"` of the rendition text."""
    at = source.index('"%s"' % member)
    match = re.compile(r'"%s"\s*:\s*\{' % key).search(source, at)
    if match is None:
        return None
    _, end = DECODER.raw_decode(source, match.end() - 1)
    return match.start(), end


def run_kit(style, slug, scale, target):
    """Lets the sheet of the style write; returns the path of the file it wrote."""
    kit = os.path.join(T2, "🧰️" + style)
    sheet = os.path.join(kit, slug + ".py")
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    if style == "goofy":
        subprocess.run([sys.executable, sheet, str(scale)], cwd=kit, check=True, env=env)
    elif style == "aquarell":
        subprocess.run([sys.executable, sheet], cwd=kit, check=True, env=env)
    elif style == "manga":
        draft = os.path.join(WORK, "manga-draft")
        subprocess.run([sys.executable, os.path.join(kit, "author.py"), "--draft", draft, f"{CATEGORY}/{slug}"], cwd=kit, check=True, env=env)
        return os.path.join(draft, slug + ".json")
    elif style == "futuristic":
        # the bench asks the engine for rest frames on every run; hand it the sheet made under the capacity grant instead
        code = "import subprocess,sys,runpy\nsys.path.insert(0,%r)\nreal=subprocess.check_output\ndef sheet(args,**kw):\n    return open(%r).read() if any('inspect-c.ts' in str(a) for a in args) else real(args,**kw)\nsubprocess.check_output=sheet\nrunpy.run_path(%r,run_name='__main__')\n" % (kit, os.path.join(WORK, "fut", slug + ".json"), sheet)
        subprocess.run([sys.executable, "-c", code], cwd=kit, check=True, env=env)
    elif style == "retro":
        # the sheet states `None` for the drawing of 1:500 (nothing was drawn there); the same decisions text now stands for the drawing as for the body
        source = open(sheet, encoding="utf8").read()
        assert "ch if s!=500 else None" in source, "retro sheet without the 1:500 switch"
        copy = os.path.join(WORK, "retro-sheets", slug + ".py")
        os.makedirs(os.path.dirname(copy), exist_ok=True)
        open(copy, "w", encoding="utf8").write(source.replace("ch if s!=500 else None", "ch"))
        subprocess.run([sys.executable, copy], cwd=kit, check=True, env=dict(env, PYTHONPATH=kit))
    return target


def one(scale, slug, style):
    key = str(scale)
    target = os.path.join(CATALOG, CATEGORY, slug, "🎭️styles", style, "🔣️.json")
    keep = os.path.join(WORK, "keep", f"{slug}.{style}.json")
    os.makedirs(os.path.dirname(keep), exist_ok=True)
    original = open(target, encoding="utf8").read()
    before = json.loads(original)
    if key in before["rendition"]["representations"]:
        # a second run: take the drawing out again first, so the sheet starts from the file as it was
        start, end = span(original, "representations", key)
        comma = original.rfind(",", 0, start)
        original = original[:comma] + original[end:]
        before = json.loads(original)
        assert key not in before["rendition"]["representations"]
    open(keep, "w", encoding="utf8").write(original)
    try:
        written = run_kit(style, slug, scale, target)
        text = open(written, encoding="utf8").read()
    finally:
        open(target, "w", encoding="utf8").write(original)
    after = json.loads(text)
    drawing = after["rendition"]["representations"].get(key)
    if drawing is None:
        return f"{slug} {style}: the sheet wrote no drawing at 1:{scale}"
    notes = []
    if after["rendition"]["volumes"][key] != before["rendition"]["volumes"][key]:
        a, c = after["rendition"]["volumes"][key]["body"], before["rendition"]["volumes"][key]["body"]
        notes.append(f"BODY DIFFERS (sheet {len(a)} solids, catalog {len(c)}; {sum(1 for x, y in zip(a, c) if x != y)} unequal)")
    for member in ("representations", "volumes"):
        for other in before["rendition"][member]:
            if other != key and after["rendition"][member].get(other) != before["rendition"][member][other]:
                notes.append(f"sheet would change {member}[{other}] (not taken)")
    start, end = span(text, "representations", key)
    block = text[start:end]
    _, finer_end = span(original, "representations", "200")
    indent = " " * (start - (text.rfind("\n", 0, start) + 1))
    result = original[:finer_end] + ",\n" + indent + block + original[finer_end:]
    document = json.loads(result)
    before["rendition"]["representations"][key] = drawing
    assert document == before, "the insertion changed something else"
    assert list(document["rendition"]["representations"]) == sorted(document["rendition"]["representations"], key=int)
    if any(n.startswith("BODY") for n in notes):
        return f"{slug} {style}: NOT WRITTEN, " + "; ".join(notes)
    open(target, "w", encoding="utf8").write(result)
    counts = "/".join(str(len(drawing["geometry"][v])) for v in ("elevation", "front", "plan"))
    return f"{slug} {style}: 1:{scale} drawing written, shapes {counts}, body {len(document['rendition']['volumes'][key]['body'])} solids" + ("; " + "; ".join(notes) if notes else "")


if __name__ == "__main__":
    scale, slug, *styles = sys.argv[1:]
    for style in styles or STYLES:
        try:
            print(one(int(scale), slug, style))
        except Exception as error:  # a sheet that fails leaves its rendition file as it was
            print(f"{slug} {style}: FAILED {type(error).__name__}: {str(error)[:300]}")

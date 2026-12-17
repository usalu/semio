"""🎭️ Batch b02: draws the missing styled scales of pigeon, red-fox and red-squirrel with the per-asset sheets of the style roll-out (`T2/🧰️<style>/<slug>.py`, the
hand-typed figure of each rendition: every part typed once, standing as the solid of `volumes[k]` and as the shape of `representations[k]`), which stopped at the
scales the realistic asset did not draw. The sheet runs against a scratch copy of the catalog; this tool then checks that the body it models is still the body in
the catalog (so drawing and body are one figure), and inserts the text of the new `representations[k]` into the rendition file, every other line untouched.

Usage: python3 🧰️b02_styles.py <style> <slug> <scale>[,<scale>] [--dry]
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
SCRATCH = os.path.join(HERE, "🗑️generated/b02")
CATEGORY = "🐕️animals"

BOOT = {
    "goofy": """
import re, sys, board
board.CATALOG = {scratch!r}
source = re.sub(r"if scale ?<= ?\\d+:", "if True:", open({sheet!r}, encoding="utf8").read())
sys.argv = [{sheet!r}, *{scales!r}]
exec(compile(source, {sheet!r}, "exec"), {{"__name__": "__main__"}})
""",
    "aquarell": """
import sys, runpy, board
board.CATALOG = {scratch!r}
sys.argv = [{sheet!r}]
runpy.run_path({sheet!r}, run_name="__main__")
""",
    "manga": """
import sys, runpy
sys.argv = ["author.py", "--draft", {draft!r}, {path!r}]
runpy.run_path("author.py", run_name="__main__")
""",
    "futuristic": """
import sys, runpy, pathlib, bench_c, repo_figure
bench_c.CATALOG = repo_figure.CATALOG = pathlib.Path({scratch!r})
repo_figure.subprocess.check_output = lambda *a, **k: open({inspect!r}, encoding="utf8").read()
sys.argv = [{sheet!r}]
runpy.run_path({sheet!r}, run_name="__main__")
""",
    "retro": """
import re, sys, pathlib, retro_c_kit
retro_c_kit.CATALOG = pathlib.Path({scratch!r})
source = re.sub(r"ch if s ?(!=|<=) ?\\d+ else None", "ch", open({sheet!r}, encoding="utf8").read())
sys.argv = [{sheet!r}]
exec(compile(source, {sheet!r}, "exec"), {{"__name__": "__main__"}})
""",
}


def block(lines, key, scale):
    """The lines of `"<scale>": {...}` inside the member `key` of the rendition: (first, last) or None."""
    start = lines.index('    "%s": {' % key)
    end = next(i for i in range(start + 1, len(lines)) if lines[i] in ("    }", "    },"))
    first = next((i for i in range(start, end) if lines[i] == '      "%s": {' % scale), None)
    if first is None:
        return None
    last = next(i for i in range(first, end + 1) if lines[i] in ("      }", "      },"))
    return first, last


def main():
    style, slug, scales = sys.argv[1], sys.argv[2], sys.argv[3].split(",")
    dry = "--dry" in sys.argv
    scratch = os.path.join(SCRATCH, "catalog")
    real = os.path.join(CATALOG, CATEGORY, slug, "🎭️styles", style, "🔣️.json")
    folder = os.path.join(scratch, CATEGORY, slug)
    copy = os.path.join(folder, "🎭️styles", style, "🔣️.json")
    os.makedirs(os.path.dirname(copy), exist_ok=True)
    shutil.copyfile(real, copy)
    asset = os.path.join(folder, "🔣️.json")
    if os.path.lexists(asset):
        os.remove(asset)
    os.symlink(os.path.join(CATALOG, CATEGORY, slug, "🔣️.json"), asset)
    bench = os.path.join(T2, "🧰️" + style)
    draft = os.path.join(SCRATCH, "draft-manga")
    boot = BOOT[style].format(scratch=scratch, sheet=os.path.join(bench, slug + ".py"), scales=scales, draft=draft, path=CATEGORY + "/" + slug, inspect=os.path.join(SCRATCH, "inspect", slug + ".json"))
    run = subprocess.run([sys.executable, "-c", boot], cwd=bench, capture_output=True, text=True)
    print(run.stdout[-1500:])
    if run.returncode != 0:
        print(run.stderr[-3000:])
        raise SystemExit("the sheet of %s/%s failed" % (style, slug))
    if style == "manga":
        copy = os.path.join(draft, slug + ".json")
    new_text = open(copy, encoding="utf8").read()
    new, old_text = json.loads(new_text)["rendition"], open(real, encoding="utf8").read()
    old = json.loads(old_text)["rendition"]
    for scale in sorted(set(old["volumes"]) | set(new["volumes"]), key=int):
        same_body = old["volumes"].get(scale, {}).get("body") == new["volumes"].get(scale, {}).get("body")
        same_drawing = scale not in old["representations"] or old["representations"][scale] == new["representations"].get(scale)
        print("  1:%s body %s, drawing %s" % (scale, "as in the catalog" if same_body else "DIFFERS from the catalog", ("as in the catalog" if same_drawing else "DIFFERS from the catalog") if scale in old["representations"] else ("new" if scale in new["representations"] else "none")))
    source, target = new_text.split("\n"), old_text.split("\n")
    for scale in scales:
        found = block(source, "representations", scale)
        if found is None:
            raise SystemExit("the sheet drew nothing at 1:%s" % scale)
        if old["volumes"][scale]["body"] != new["volumes"][scale]["body"]:
            print("  !! 1:%s: the sheet models another body than the catalog holds; the drawing is inserted and must be measured against the catalog body" % scale)
        text = source[found[0]:found[1] + 1]
        text[-1] = "      }"
        if block(target, "representations", scale) is not None:
            first, last = block(target, "representations", scale)
            text[-1] = target[last]
            target[first:last + 1] = text
        else:
            start = target.index('    "representations": {')
            end = next(i for i in range(start + 1, len(target)) if target[i] in ("    }", "    },"))
            later = next((i for i in range(start, end) if re.fullmatch(r'      "(\d+)": \{', target[i]) and int(re.fullmatch(r'      "(\d+)": \{', target[i]).group(1)) > int(scale)), None)
            if later is None:
                target[end - 1] = "      },"
                target[end:end] = text
            else:
                text[-1] = "      },"
                target[later:later] = text
        print("  1:%s drawing: %s" % (scale, {view: len(shapes) for view, shapes in new["representations"][scale]["geometry"].items()}))
    result = "\n".join(target)
    check = json.loads(result)["rendition"]
    assert check["volumes"] == old["volumes"] and all(check["representations"][s] == old["representations"][s] for s in old["representations"] if s not in scales)
    assert list(check["representations"]) == sorted(check["representations"], key=int)
    if not dry:
        if open(real, encoding="utf8").read() != old_text:
            raise SystemExit("the rendition file changed while the sheet ran; run again")
        open(real, "w", encoding="utf8").write(result)
        print("  written", os.path.relpath(real, ROOT))


main()

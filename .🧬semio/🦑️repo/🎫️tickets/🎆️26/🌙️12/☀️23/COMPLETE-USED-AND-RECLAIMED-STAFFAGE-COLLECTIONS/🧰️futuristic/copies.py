"""🪞️ Share of futuristic solids whose geometry equals a solid of the realistic body of the same scale on the same bone: `python3 copies.py [slug…]` (default: every script in this folder)."""
import json, pathlib, sys

HERE = pathlib.Path(__file__).resolve().parent
CATALOG = next(p for p in HERE.parents if (p / "CLAUDE.md").is_file()) / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
MARKS = {"id", "material", "role", "tone", "swatch", "slender", "ambient"}


def shape(value, name=""):
    if isinstance(value, dict):
        return tuple(sorted((k, shape(v, k)) for k, v in value.items() if k not in MARKS))
    if isinstance(value, list):
        items = [shape(v) for v in value]
        return tuple(sorted(items)) if name == "profile" else tuple(items)
    return round(value, 3) + 0.0 if isinstance(value, (int, float)) else value


for slug in sys.argv[1:] or sorted(p.stem for p in HERE.glob("*.py")):
    for file in CATALOG.glob(f"*/{slug}/🎭️styles/futuristic/🔣️.json"):
        styled = json.loads(file.read_text())["rendition"]["volumes"]
        real = json.loads((file.parents[2] / "🔣️.json").read_text())["asset"]["volumes"]
        report = []
        for scale in ("50", "100", "200", "500"):
            known = {shape(s) for s in real[scale]["body"]}
            same = [s["id"] for s in styled[scale]["body"] if shape(s) in known]
            if same:
                report.append(f"1:{scale} {len(same)}/{len(styled[scale]['body'])} {' '.join(same)}")
        print(slug, "|", " || ".join(report) or "none")

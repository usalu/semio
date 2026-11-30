"""🖼️ Paints the manga approval drawings from the evaluator dump of `🧰️manga-eval.ts` to SVG and PNG sheets (side elevation, front elevation, plan).

Usage: python3 🧰️manga-preview.py [--variant manga|realistic] [--pose default|rest|<id>] [--theme light|dark] [--px <pixels per paper mm>] [slug ...]
Output: 🗑️generated/manga/<slug>-<variant>-<pose>-<theme>.svg and .png (headless Chrome rasteriser, no rsvg-convert on this host).
"""
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
STAFFAGE = os.path.normpath(os.path.join(HERE, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage"))
ASSETS = {"standing-adult": "👤️humans", "apple-tree": "🌳️vegetation", "domestic-cat": "🐕️animals", "cafe-chair": "🛋️furniture", "city-car": "🚜️vehicles", "street-lamp": "🪑️objects"}
PX = {"standing-adult": 30, "apple-tree": 4, "domestic-cat": 40, "cafe-chair": 28, "city-car": 9, "street-lamp": 10}
VIEWS = ["elevation", "front", "plan"]


def style():
    path = os.path.join(STAFFAGE, "🗂️catalog/🎭️styles/manga/🔣️.json")
    return json.load(open(path))["style"] if os.path.exists(path) else None


def box(shapes):
    points = [p for s in shapes if s["role"] != "ground" for r in s["rings"] for p in r]
    xs, ys = [p[0] for p in points], [p[1] for p in points]
    return min(xs), min(ys), max(xs), max(ys)


def luminance(colour):
    channels = [int(colour[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    linear = [c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4 for c in channels]
    return 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]


def sheet(slug, variant, pose, theme, px):
    data = json.load(open(os.path.join(HERE, "🗑️generated/manga-eval", slug + ".json")))
    pose = data["poses"][1] if pose == "default" else pose
    views = data[variant][pose]
    st = style()
    swatches = {}
    if variant == "manga":
        rendition = json.load(open(os.path.join(STAFFAGE, "🗂️catalog", ASSETS[slug], slug, "🎭️styles/manga/🔣️.json")))["rendition"]
        for view in VIEWS:
            for shape in rendition["representations"]["50"]["geometry"][view]:
                swatches[(view, shape["id"])] = (shape["swatch"], shape.get("hatch"))
    paper = st["paper"][theme] if variant == "manga" else "#f7f3e3"
    ink = st["ink"][theme] if variant == "manga" else "#001117"
    pens = st["pens"]["50"] if variant == "manga" else {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.3}
    k = 1000 / 50 * px
    margin = 3 * px
    boxes = {view: box(views[view]) for view in VIEWS}
    widths = [(boxes[v][2] - boxes[v][0]) * k for v in VIEWS]
    heights = [(boxes[v][3] - boxes[v][1]) * k for v in VIEWS]
    total_w = sum(widths) + margin * 4
    total_h = max(heights) + margin * 2
    out = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{total_w:.0f}" height="{total_h:.0f}" viewBox="0 0 {total_w:.1f} {total_h:.1f}">', f'<rect width="100%" height="100%" fill="{paper}"/>']
    defs = []
    if variant == "manga":
        tone = st["paint"]["fill"]
        spacing = tone["spacingMm"] * px
        for name, swatch in st["swatches"].items():
            lum = luminance(swatch[theme])
            base = luminance(st["swatches"]["white"][theme])
            dark = luminance(st["swatches"]["black"][theme])
            coverage = max(0.0, min(1.0, (base - lum) / (base - dark))) if base != dark else 0
            radius = spacing * (coverage / 3.14159265) ** 0.5
            defs.append(f'<pattern id="t-{name}" width="{spacing:.3f}" height="{spacing:.3f}" patternUnits="userSpaceOnUse" patternTransform="rotate({-tone["angleDeg"]})"><rect width="{spacing:.3f}" height="{spacing:.3f}" fill="{st["swatches"]["white"][theme]}"/><circle cx="{spacing / 2:.3f}" cy="{spacing / 2:.3f}" r="{radius:.3f}" fill="{st["swatches"]["black"][theme]}"/></pattern>')
        for hatch in st["hatches"]:
            s = hatch["spacingMm"] * px
            lines = f'<path d="M0 {s / 2:.3f}H{s:.3f}" stroke="{ink}" stroke-width="{hatch["penMm"] * px:.3f}"/>' + (f'<path d="M{s / 2:.3f} 0V{s:.3f}" stroke="{ink}" stroke-width="{hatch["penMm"] * px:.3f}"/>' if hatch["pattern"] == "cross" else "")
            defs.append(f'<pattern id="h-{hatch["id"]}" width="{s:.3f}" height="{s:.3f}" patternUnits="userSpaceOnUse" patternTransform="rotate({-hatch["angleDeg"]})">{lines}</pattern>')
    out.append("<defs>" + "".join(defs) + "</defs>")
    x = margin
    for view, width in zip(VIEWS, widths):
        x0, y0, x1, y1 = boxes[view]
        ox, oy = x - x0 * k, total_h - margin + y0 * k - (max(heights) - (y1 - y0) * k) / 2 * (view == "plan")
        shapes = sorted(enumerate(views[view]), key=lambda item: (item[1]["z"], item[0]))
        drawn = []
        for _, shape in shapes:
            pen = shape.get("penMm") or pens.get(shape["role"])
            if pen is None:
                continue
            d = "".join("M" + "L".join(f"{ox + p[0] * k:.2f} {oy - p[1] * k:.2f}" for p in ring) + ("Z" if shape["closed"] else "") for ring in shape["rings"] if ring)
            fill = "none"
            extra = ""
            if shape["closed"] and shape["filled"]:
                if variant == "manga":
                    swatch, hatch = swatches[(view, shape["id"])]
                    colour = st["swatches"][swatch][theme]
                    solid = swatch in ("black", "white")
                    fill = colour if solid else f"url(#t-{swatch})"
                    if hatch:
                        extra = f'<path d="{d}" fill="url(#h-{hatch})" fill-rule="evenodd"/>'
                else:
                    grey = round(36 + (211 - 36) * shape["tone"])
                    fill = f"rgb({grey},{grey + 8},{grey + 4})"
                if shape["role"] == "glazing" and variant != "manga":
                    extra += ""
            merged = shape.get("region") is not None and shape["closed"] and shape["filled"]
            fill_item = f'<path d="{d}" fill="{fill}" fill-rule="evenodd" stroke="none"/>{extra}'
            stroke_item = f'<path d="{d}" fill="none" stroke="{ink}" stroke-width="{pen * px * (2 if merged else 1):.2f}" stroke-linejoin="round" stroke-linecap="round"/>'
            if variant == "manga" and shape["closed"] and shape["filled"] and shape["role"] not in st["paint"]["outline"].get("roles", [shape["role"]]):
                stroke_item = ""
            if not merged:
                out.append(fill_item + stroke_item)
                continue
            out.append(stroke_item + fill_item)
            parents = data["parents"]
            for other, item in drawn:
                if other["region"] == shape["region"] and (other["bone"] == shape["bone"] or parents[other["bone"]] == shape["bone"] or parents[shape["bone"]] == other["bone"]):
                    out.append(item)
            drawn.append((shape, fill_item))
        x += width + margin
    out.append("</svg>")
    folder = os.path.join(HERE, "🗑️generated/manga")
    os.makedirs(folder, exist_ok=True)
    name = f"{slug}-{variant}-{pose}-{theme}"
    svg = os.path.join(folder, name + ".svg")
    open(svg, "w").write("\n".join(out))
    subprocess.run(["/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1", f"--window-size={total_w:.0f},{total_h:.0f}", "--screenshot=" + os.path.join(folder, name + ".png"), "file://" + svg], capture_output=True)
    print(os.path.join(folder, name + ".png"), f"{total_w:.0f}x{total_h:.0f}")
    if variant == "manga":
        for view in VIEWS:
            real, mine = box(data["realistic"][pose][view]), boxes[view]
            extent = (real[2] - real[0], real[3] - real[1])
            deviation = [(mine[i] - real[i]) / extent[i % 2] for i in range(4)]
            print(f"  envelope {view:9s} " + " ".join(f"{edge} {value:+.3f}" for edge, value in zip(("minX", "minY", "maxX", "maxY"), deviation)) + ("  EXCEEDS" if max(abs(v) for v in deviation) > st["envelope"]["tolerance"] else ""))


def main():
    args = sys.argv[1:]
    options = {"--variant": "manga", "--pose": "default", "--theme": "light", "--px": None}
    slugs = []
    i = 0
    while i < len(args):
        if args[i] in options:
            options[args[i]] = args[i + 1]
            i += 2
        else:
            slugs.append(args[i])
            i += 1
    for slug in slugs or ASSETS:
        sheet(slug, options["--variant"], options["--pose"], options["--theme"], float(options["--px"] or PX[slug]))


main()

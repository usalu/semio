"""🧍️ Turns the isometric light-line SVG exports of the staffage catalogue (cover-staffage-export.sh) into compact TikZ macros.

Coordinates are metres on the picture plane relative to the asset origin (x right, y up), so a macro is placed with
`\\begin{scope}[shift={(x,y)}]` at the projected position inside the picture of `model.tex` (cover-model.py does that).
Usage (from the repo root): python <ticket>/cover-staffage-tikz.py [contact]
Writes `🗑️generated/staffage/staffage.tex` (macros) and `staffage.json` (bounding box per macro in metres: x0, y0, x1, y1),
with `contact` instead `🗑️generated/staffage/contact.tex` (one cell per export).
"""
import json
import re
import sys
from pathlib import Path

ticket = Path(__file__).resolve().parent
cover = ticket / "🗑️generated" / "staffage"

# macro name, export folder, line tolerance in m, fill tolerance in m, smallest kept path extent in m, page-coloured occluder behind the lines
CHOSEN = [
    ("Coffee", "person-drinking-coffee", 0.025, 0.05, 0.05, True),
    ("Walker", "person-in-winter-coat", 0.025, 0.05, 0.05, True),
    ("Child", "schoolchild-with-backpack", 0.022, 0.05, 0.05, True),
    ("Dog", "labrador-dog", 0.022, 0.04, 0.05, True),
    ("Deer", "roe-deer", 0.022, 0.04, 0.05, True),
    ("Spruce", "norway-spruce", 0.18, 0.3, 0.5, True),
    ("Pine", "scots-pine", 0.16, 0.3, 0.5, True),
]


def write(file, text):
    with open(file, "r+" if file.exists() else "x", encoding="utf8", newline="\n") as handle:
        handle.write(text)
        handle.truncate()


def simplify(points, tolerance):
    if len(points) < 3:
        return points
    (ax, ay), (bx, by) = points[0], points[-1]
    dx, dy = bx - ax, by - ay
    norm = (dx * dx + dy * dy) ** 0.5
    worst, index = 0.0, 0
    for i in range(1, len(points) - 1):
        px, py = points[i]
        distance = abs(dy * (px - ax) - dx * (py - ay)) / norm if norm else ((px - ax) ** 2 + (py - ay) ** 2) ** 0.5
        if distance > worst:
            worst, index = distance, i
    if worst <= tolerance:
        return [points[0], points[-1]]
    return simplify(points[: index + 1], tolerance)[:-1] + simplify(points[index:], tolerance)


def number(value):
    text = f"{value:.2f}".rstrip("0").rstrip(".")
    text = text.replace("0.", ".", 1) if text.startswith(("0.", "-0.")) else text
    return "0" if text in ("", "-", "-0") else text


def subpaths(d, origin, per_metre):
    for chunk in re.findall(r"M[^M]*", d):
        closed = "Z" in chunk
        values = [float(v) for v in re.findall(r"-?\d+(?:\.\d+)?", chunk)]
        yield [((values[i] - origin[0]) / per_metre, (origin[1] - values[i + 1]) / per_metre) for i in range(0, len(values) - 1, 2)], closed


def emit(points, closed, tolerance, smallest=0):
    if max(p[0] for p in points) - min(p[0] for p in points) + max(p[1] for p in points) - min(p[1] for p in points) < smallest:
        return ""
    if closed and points[0] != points[-1]:
        points = points + [points[0]]
    points = simplify(points, tolerance)
    out = []
    for point in points:
        text = "(" + number(point[0]) + "," + number(point[1]) + ")"
        if not out or out[-1] != text:
            out.append(text)
    if closed:
        if out[0] == out[-1]:
            out.pop()
        return "--".join(out) + "--cycle" if len(out) > 2 else ""
    return "--".join(out) if len(out) > 1 else ""


def layer(svg, name):
    match = re.search(r'<g id="staffage-' + name + r'".*?(?=<g id="staffage-|</svg>)', svg, re.S)
    return match.group(0) if match else ""


def convert(folder, line_tolerance, fill_tolerance, smallest, occlude):
    svg = next((cover / folder).glob("*.svg")).read_text(encoding="utf8")
    origin = (float(re.search(r'origin-x-mm="([^"]+)"', svg).group(1)), float(re.search(r'origin-y-mm="([^"]+)"', svg).group(1)))
    per_metre = float(re.search(r'mm-per-metre="([^"]+)"', svg).group(1))
    fills = [] if not occlude else [emit(p, True, fill_tolerance, smallest) for d in re.findall(r' d="([^"]*)"', layer(svg, "fill")) for p, _ in subpaths(d, origin, per_metre)]
    strong, fine = [], []
    for name in ("body", "detail"):
        for path in re.findall(r"<path[^>]*>", layer(svg, name)):
            width = float(re.search(r'stroke-width="([^"]+)"', path).group(1))
            for points, closed in subpaths(re.search(r' d="([^"]*)"', path).group(1), origin, per_metre):
                (strong if width >= 0.2 else fine).append(emit(points, closed, line_tolerance, smallest))
    parts = []
    for option, paths in (("\\fill[semio-light]", fills), ("\\draw[line width=.3pt]", strong), ("\\draw[line width=.15pt]", fine)):
        paths = list(dict.fromkeys(p for p in paths if p))
        if paths:
            parts.append(option + " " + " ".join(paths) + ";")
    return "\n".join(parts)


def macro(name, body):
    return "\\newcommand{\\LlmStaffage" + name + "}{%\n" + body + "}\n"


if len(sys.argv) > 1 and sys.argv[1] == "contact":
    cells = []
    for folder in sorted(p.name for p in cover.iterdir() if p.is_dir() and any(p.glob("*.svg"))):
        body = convert(folder, 0.01, 0.03, 0, True)
        cells.append("\\begin{tikzpicture}[scale=1.2,line join=round,line cap=round]\\draw[red] (0,0)--(.866,-.5) node[right]{\\tiny x} (0,0)--(.866,.5) node[right]{\\tiny y};" + body + "\\node[below] at (0,-.6){\\tiny " + folder + " " + str(len(body) // 1000) + "k};\\end{tikzpicture}")
    write(cover / "contact.tex", "\\documentclass{article}\\usepackage[margin=1cm]{geometry}\\usepackage{tikz}\\definecolor{semio-light}{HTML}{f7f3e3}\\begin{document}\\noindent\n" + "\n".join(cells) + "\n\\end{document}\n")
else:
    macros = [macro(name, convert(folder, line, fill, smallest, occlude)) for name, folder, line, fill, smallest, occlude in CHOSEN]
    for (name, *_), body in zip(CHOSEN, macros):
        print("[DEBUG]", name, len(body), "bytes")
    text = "".join(macros)
    write(cover / "staffage.tex", text)
    boxes = {}
    for (name, *_), body in zip(CHOSEN, macros):
        points = [(float(x), float(y)) for x, y in re.findall(r"\((-?[\d.]+),(-?[\d.]+)\)", body)]
        boxes[name] = [min(p[0] for p in points), min(p[1] for p in points), max(p[0] for p in points), max(p[1] for p in points)]
    write(cover / "staffage.json", json.dumps(boxes))
    print("[DEBUG] staffage.tex", len(text), "bytes")

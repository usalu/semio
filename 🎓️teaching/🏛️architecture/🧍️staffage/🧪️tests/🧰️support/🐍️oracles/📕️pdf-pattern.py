"""📕️ Reads the tiling pattern of a screen out of a PDF with pikepdf, independent of any renderer: where the pattern matrix puts the corner of the tile, the first disc and the step of the tiles, in pixels at the given density with the page corner at the top left (usage: `📕️pdf-pattern.py <file.pdf> <pixels per mm> <disc radius in mm>`).

@see https://pikepdf.readthedocs.io/en/latest/
@see ../../🎭️style-paint/🥒️.feature
"""
import json
import re
import sys

import pikepdf

pdf = pikepdf.open(sys.argv[1])
per_mm = float(sys.argv[2])
radius = float(sys.argv[3])
page = pdf.pages[0]
height = float(page.MediaBox[3])
k = per_mm * 25.4 / 72
patterns = list(page.Resources.Pattern.values())
pattern = patterns[0]
m = [float(v) for v in pattern.Matrix]
x_step, y_step = float(pattern.XStep), float(pattern.YStep)
bbox = [float(v) for v in pattern.BBox]
starts = [(float(a), float(b)) for a, b in re.findall(r"(-?[\d.]+) (-?[\d.]+) m", pattern.read_bytes().decode())]


def device(x, y):
    return [(m[0] * x + m[2] * y + m[4]) * k, (height - (m[1] * x + m[3] * y + m[5])) * k]


print(json.dumps({
    "patterns": len(patterns),
    "discs": len(starts),
    "corner": device(bbox[0], bbox[1]),
    "firstCentre": device(starts[0][0] - radius, starts[0][1]),
    "stepX": [(device(x_step, 0)[i] - device(0, 0)[i]) for i in (0, 1)],
    "stepY": [(device(0, y_step)[i] - device(0, 0)[i]) for i in (0, 1)],
    "bboxSize": [bbox[2] - bbox[0], bbox[3] - bbox[1]],
}))

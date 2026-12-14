"""[DEBUG] Reads the tiling pattern of a PDF with pikepdf and prints where it puts the first disc, the tile step and the pitch of the discs, in pixels at 20 px/mm (page corner top left), independent of any renderer."""
import re, sys
import pikepdf
pdf = pikepdf.open(sys.argv[1])
page = pdf.pages[0]
height = float(page.MediaBox[3])
k = 20 * 25.4 / 72
for name, pattern in page.Resources.Pattern.items():
    m = [float(v) for v in pattern.Matrix]
    xstep, ystep = float(pattern.XStep), float(pattern.YStep)
    bbox = [float(v) for v in pattern.BBox]
    text = pattern.read_bytes().decode()
    first = re.search(r"(-?[\d.]+) (-?[\d.]+) m", text)
    nums = [(float(a), float(b)) for a, b in re.findall(r"(-?[\d.]+) (-?[\d.]+) m", text)]
    cx = [p[0] for p in nums]
    def dev(x, y):
        return ((m[0] * x + m[2] * y + m[4]) * k, (height - (m[1] * x + m[3] * y + m[5])) * k)
    xs = sorted({round(p[0], 6) for p in nums})
    print(name, "matrix", m, "bbox", bbox, "step", xstep, ystep)
    print("first disc start (device px)", dev(*nums[0]), "tile step px", xstep * m[0] * k, "bbox corner px", dev(bbox[0], bbox[1]), "mediabox", [float(v) for v in page.MediaBox])

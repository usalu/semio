"""🖋️ Fine lines for small figures: sets the 3D ink hull (`outlineMm`) and the 2D pens (`penMm`) of chosen scales in a rendition that `Plant.finish` has just written, so that the outline does not swallow the plates."""
import re
import engine


def fine_lines(plant, hulls, pens={}):
    """🖋️ `hulls` and `pens` map a scale denominator to paper millimetres; call it as the last line of an asset script."""
    file = engine.rendition(plant.fig.folder, "futuristic")[1]
    drawings, volumes = file.read_text(encoding="utf-8").split('    "volumes": {', 1)
    for scale, width in hulls.items():
        volumes, count = re.subn(rf'("denominator": {scale},)(\s*"outlineMm": [\d.]+,)?', rf'\1\n        "outlineMm": {width},', volumes)
        assert count == 1, scale
    for scale, width in pens.items():
        head, tail = drawings.split(f'"denominator": {scale},', 1)
        end = tail.find('"denominator":')
        block, rest = (tail, "") if end < 0 else (tail[:end], tail[end:])
        drawings = head + f'"denominator": {scale},' + re.sub(r'"penMm": [\d.]+', f'"penMm": {width}', block) + rest
    file.write_text(drawings + '    "volumes": {' + volumes, encoding="utf-8")

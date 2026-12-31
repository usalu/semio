"""📐 Verify the daytime visitor outlines by reopening the exported DXF files with ezdxf."""

import json
import sys
from collections import Counter
from pathlib import Path

import ezdxf

root = Path(sys.argv[1])
checks = json.loads((root / "checks.json").read_text(encoding="utf-8"))

def outlines(path):
    """🔍 Count narrow, closed 24-point outlines in model space."""
    document = ezdxf.readfile(path)
    assert document.dxfversion == "AC1015", path
    assert not document.audit().errors, path
    return Counter(
        (outline.dxf.layer, tuple((round(x, 6), round(y, 6)) for x, y in outline.get_points("xy")))
        for outline in document.modelspace().query("LWPOLYLINE")
        if outline.closed and len(outline) == 24
    )

for check in checks:
    name = f"{check['id']}/{check['drawing']}"
    day = outlines(root / check["active"])
    night = outlines(root / check["quiet"])
    delta = day - night
    assert not night - day, (name, "outline missing at noon")
    assert delta.total() == 1, (name, check["purpose"], delta.total())
    (layer, points), = delta
    width = max(x for x, _ in points) - min(x for x, _ in points)
    depth = max(y for _, y in points) - min(y for _, y in points)
    limit = (0.25, 0.9) if check["purpose"] == "covered person" else (0.8, 1.5)
    assert limit[0] <= width <= limit[1], (name, layer, width, depth)
    assert limit[0] <= depth <= limit[1], (name, layer, width, depth)
    print(name, check["purpose"], layer)
print(len(checks), "daytime/midnight DXF pairs verified")

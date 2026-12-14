"""📐️ ezdxf reads a DXF file, audits it and reports the audit errors and every polyline with its points.

@see https://ezdxf.readthedocs.io/en/stable/drawing/drawing.html#ezdxf.document.Drawing.audit
"""
import json
import sys

import ezdxf

document = ezdxf.readfile(sys.argv[1])
auditor = document.audit()
print(json.dumps({
    "errors": [str(error.message) for error in auditor.errors],
    "lwpolylines": [{"points": [[float(x), float(y)] for x, y in line.get_points("xy")]} for line in document.modelspace().query("LWPOLYLINE")],
}))

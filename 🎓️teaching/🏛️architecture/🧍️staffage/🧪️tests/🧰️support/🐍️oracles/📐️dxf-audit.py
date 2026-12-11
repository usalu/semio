"""📐️ ezdxf reads a DXF file, audits it and reports what it found (errors, fixes, polylines, project name).

@see https://ezdxf.readthedocs.io/en/stable/drawing/drawing.html#ezdxf.document.Drawing.audit
"""
import json
import sys

import ezdxf

document = ezdxf.readfile(sys.argv[1])
auditor = document.audit()
print(json.dumps({
    "errors": [str(error.message) for error in auditor.errors],
    "fixes": [str(fix.message) for fix in auditor.fixes],
    "lwpolylines": len(list(document.modelspace().query("LWPOLYLINE"))),
    "projectname": document.header.get("$PROJECTNAME"),
}))

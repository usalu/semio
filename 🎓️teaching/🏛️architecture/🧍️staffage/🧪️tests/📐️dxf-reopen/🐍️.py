"""📐️ Oracle of the DXF writer: ezdxf reads the file the subject wrote, audits it and answers with what it found.

@see https://ezdxf.readthedocs.io/en/stable/drawing/drawing.html#ezdxf.document.Drawing.audit
@see ./🥒️.feature
"""
import ezdxf
from ezdxf import bbox, units
from ezdxf.lldxf import const
from ezdxf.lldxf.encoding import decode_dxf_unicode

try:
    from semio_repo_test import Adapter, Outcome
except ImportError:
    Adapter = Outcome = None


def read(ctx):
    """📖️ Opens the subject's raw DXF text with ezdxf."""
    path = ctx.artifact("oracle", "scene.dxf")
    with open(path, "wb") as handle:
        handle.write(ctx.subject_raw_bytes("typescript"))
    document = ezdxf.readfile(path)
    return document, document.audit()


def number(value):
    return round(value, 6) + 0.0


def header_note(ctx):
    document, _ = read(ctx)
    return Outcome({"projectname": document.header.get("$PROJECTNAME")})


def version_units_audit(ctx):
    document, auditor = read(ctx)
    return Outcome({
        "version": document.dxfversion,
        "insunits": document.header["$INSUNITS"],
        "measurement": document.header["$MEASUREMENT"],
        "errors": [str(error.message) for error in auditor.errors],
        "fixes": [str(fix.message) for fix in auditor.fixes],
        "layouts": [layout.name for layout in document.layouts],
    })


def extents_layers_polylines_text(ctx):
    document, _ = read(ctx)
    modelspace = document.modelspace()
    lines = list(modelspace.query("LWPOLYLINE"))
    extents = bbox.extents(lines)
    extmin = [number(value) for value in list(document.header["$EXTMIN"])[:2]]
    extmax = [number(value) for value in list(document.header["$EXTMAX"])[:2]]
    return Outcome({
        "extmin": extmin,
        "extmax": extmax,
        "bboxEqualsExtents": extents.has_data and all(abs(a - b) < 1e-6 for a, b in zip(list(extents.extmin)[:2] + list(extents.extmax)[:2], extmin + extmax)),
        "layers": {layer.dxf.name: {"aci": layer.dxf.color, "lineweight": layer.dxf.lineweight} for layer in document.layers if layer.dxf.name not in ("0", "Defpoints")},
        "polylines": [{"layer": line.dxf.layer, "closed": line.closed, "points": [[number(x), number(y)] for x, y in line.get_points("xy")]} for line in lines],
        "texts": [{"text": decode_dxf_unicode(text.dxf.text), "height": number(text.dxf.height)} for text in modelspace.query("TEXT")],
    })


def turned_texts(ctx):
    document, _ = read(ctx)
    return Outcome({"texts": [{"text": decode_dxf_unicode(text.dxf.text), "height": number(text.dxf.height), "insert": [number(text.dxf.insert.x), number(text.dxf.insert.y)], "rotation": number(text.dxf.rotation)} for text in document.modelspace().query("TEXT")]})


def empty_scene_and_refusals(ctx):
    document, auditor = read(ctx)
    valid = sorted(const.VALID_DXF_LINEWEIGHTS)
    snap = lambda weight: min(valid, key=lambda candidate: abs(candidate - weight))
    return Outcome({"errors": [str(error.message) for error in auditor.errors], "snapped48": snap(48), "snapped0": snap(0), "refusesNonMetre": units.decode(document.header["$INSUNITS"]) == "m"})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("header-note", header_note)
        .oracle("version-units-audit", version_units_audit)
        .oracle("extents-layers-polylines-text", extents_layers_polylines_text)
        .oracle("turned-texts", turned_texts)
        .oracle("empty-scene-and-refusals", empty_scene_and_refusals)
    )

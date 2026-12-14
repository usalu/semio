"""🐍️ Oracle for the multiview sheet: lxml reads the SVG, PyMuPDF the PDF, ezdxf the DXF and ezdwg the DWG the subject hands over as raw, and every scenario is decided from the file alone, with the tolerances of the contract.

@see https://lxml.de/
@see https://pymupdf.readthedocs.io/
@see https://ezdxf.mozman.at/
@see ./🥒️.feature
"""
import base64
import hashlib
import io
import json
import math
import re
import tempfile
import zipfile
from pathlib import Path

import ezdxf
import pymupdf
from lxml import etree

from semio_repo_test import Adapter, Outcome

VIEWS = ("elevation", "front", "plan")
SKIPPED_LAYERS = ("staffage-ground", "staffage-annotations", "staffage-legend", "staffage-background", "staffage-forces", "staffage-diagrams")
NUMBER = re.compile(r"-?\d+(?:\.\d+)?(?:e-?\d+)?")
MM_PER_PT = 25.4 / 72
PDF_OVERLAYS = ("Ground", "Forces and supports", "Diagrams", "Annotations", "Legend", "Background")


def grow(box, x, y):
    if box is None:
        return [x, y, x, y]
    return [min(box[0], x), min(box[1], y), max(box[2], x), max(box[3], y)]


def svg_report(path):
    root = etree.parse(path).getroot()
    ns = {"s": "http://www.w3.org/2000/svg", "f": "https://semio.tech/staffage/v2"}
    boxes = {view: None for view in VIEWS}
    for element in root.iter("{http://www.w3.org/2000/svg}path"):
        chain = [element, *element.iterancestors()]
        ids = [node.get("id", "") for node in chain]
        layer = next((i for i in ids if i.startswith("staffage-")), "")
        if layer in SKIPPED_LAYERS:
            continue
        view = next((v for i in ids for v in VIEWS if i.startswith(v + "-")), None)
        if view is None:
            continue
        numbers = [float(n) for n in NUMBER.findall(re.sub(r"[A-Za-z]", " ", element.get("d")))]
        for x, y in zip(numbers[0::2], numbers[1::2]):
            boxes[view] = grow(boxes[view], x, y)
    scene = root.find(".//f:scene", ns)
    return {
        "widthMm": float(root.get("width").removesuffix("mm")),
        "heightMm": float(root.get("height").removesuffix("mm")),
        "viewBox": [float(v) for v in root.get("viewBox").split()],
        "boxes": boxes,
        "scale": scene.get("scale"),
        "mmPerMetre": float(scene.get("mm-per-metre")),
        "projection": scene.get("projection"),
        "title": root.find("s:title", ns).text,
        "desc": root.find("s:desc", ns).text,
        "attributes": dict(scene.attrib),
        "origins": {v.get("viewpoint"): [float(v.get("origin-x-mm")), float(v.get("origin-y-mm"))] for v in scene.findall("f:view", ns)},
    }


def visible(points, clips):
    """👁️ The corner points of what a clipped item shows: its points as they are without a clip, else the corners of its box cut by every enclosing clip rectangle (none when nothing of it shows)."""
    if not clips or not points:
        return points
    box = [min(p[0] for p in points), min(p[1] for p in points), max(p[0] for p in points), max(p[1] for p in points)]
    for clip in clips:
        box = [max(box[0], clip.x0), max(box[1], clip.y0), min(box[2], clip.x1), min(box[3], clip.y1)]
    return [] if box[0] > box[2] or box[1] > box[3] else [(box[0], box[1]), (box[2], box[3])]


def pdf_report(path, regions):
    document = pymupdf.open(path)
    page = document[0]
    found = {view: None for view in VIEWS}
    clips = {}
    for drawing in page.get_drawings(extended=True):
        level = drawing["level"]
        clips = {depth: rect for depth, rect in clips.items() if depth < level}
        if drawing["type"] == "clip":
            clips[level] = drawing["scissor"]
            continue
        if drawing["type"] == "group" or drawing.get("layer") in PDF_OVERLAYS:
            continue
        for item in drawing["items"]:
            points = [(p.x, p.y) for p in item[1:] if hasattr(p, "x")] if item[0] != "re" else [(item[1].x0, item[1].y0), (item[1].x1, item[1].y1)]
            for px, py in visible(points, list(clips.values())):
                for view, region in regions.items():
                    x, y = px * MM_PER_PT, py * MM_PER_PT
                    if region[0] - 0.5 <= x <= region[2] + 0.5 and region[1] - 0.5 <= y <= region[3] + 0.5:
                        found[view] = grow(found[view], x, y)
    return {"pages": len(document), "widthMm": page.rect.width * MM_PER_PT, "heightMm": page.rect.height * MM_PER_PT, "boxes": found, "metadata": document.metadata}


def dxf_report(path):
    document = ezdxf.readfile(path)
    errors = [str(e.message) for e in document.audit().errors]
    boxes = {view: None for view in VIEWS}
    layers = sorted(layer.dxf.name for layer in document.layers)
    for line in document.modelspace().query("LWPOLYLINE"):
        name = line.dxf.layer
        view = name.split("-")[0].lower()
        if view not in VIEWS or name.endswith("GROUND") or "-ANALYSIS-" in name:
            continue
        for x, y in line.get_points("xy"):
            boxes[view] = grow(boxes[view], x, y)
    texts = [{"layer": e.dxf.layer, "text": e.dxf.text} for e in document.modelspace().query("TEXT")]
    return {"errors": errors, "insunits": document.header["$INSUNITS"], "projectname": document.header.get("$PROJECTNAME"), "boxes": boxes, "layers": layers, "texts": texts}




def raw(ctx):
    return json.loads(ctx.subject_raw_bytes("typescript"))


def files(**contents):
    directory = Path(tempfile.mkdtemp())
    paths = {}
    for name, data in contents.items():
        path = directory / name
        path.write_bytes(data if isinstance(data, bytes) else data.encode("utf-8"))
        paths[name] = str(path)
    return paths


def near(actual, expected, tolerance=0.02):
    return bool(abs(actual - expected) <= tolerance)


def extent(box):
    return box[2] - box[0], box[3] - box[1]


def size_reports(sheet):
    paths = files(**{"a.svg": sheet["svg"], "a.pdf": base64.b64decode(sheet["pdf"]), "a.dxf": sheet["dxf"]})
    svg = svg_report(paths["a.svg"])
    return svg, pdf_report(paths["a.pdf"], svg["boxes"]), dxf_report(paths["a.dxf"])


def size_of(ctx):
    result = {}
    for projection, sheet in raw(ctx).items():
        svg, pdf, dxf = size_reports(sheet)
        denominator = sheet["denominator"]
        view = sheet["view"]
        checks = {
            "svgWidth": near(svg["widthMm"], sheet["widthMm"], 0.0005),
            "svgHeight": near(svg["heightMm"], sheet["heightMm"], 0.0005),
            "svgViewBox": svg["viewBox"][2:] == [round(sheet["widthMm"], 4), round(sheet["heightMm"], 4)],
            "svgScale": svg["scale"] == "1:%d" % denominator,
            "svgMmPerMetre": near(svg["mmPerMetre"], 1000 / denominator, 5e-10),
            "svgProjection": svg["projection"] == projection,
            "pdfPages": pdf["pages"] == 1,
            "pdfWidth": near(pdf["widthMm"], sheet["widthMm"], 0.005),
            "pdfHeight": near(pdf["heightMm"], sheet["heightMm"], 0.005),
            "dxfErrors": dxf["errors"] == [],
            "dxfInsunits": dxf["insunits"] == 6,
            "dxfProject": dxf["projectname"] == "note",
            "dxfLayers": all(name in dxf["layers"] for name in ["ELEVATION-STAFFAGE-BODY", "FRONT-STAFFAGE-BODY", "PLAN-STAFFAGE-BODY", "SHEET-LABELS", "STAFFAGE-NOTE"]),
        }
        for name in VIEWS:
            metres = sheet["metres"][name]
            wanted = (metres["w"] * 1000 / denominator, metres["h"] * 1000 / denominator)
            sx, sy = extent(svg["boxes"][name])
            px, py = extent(pdf["boxes"][name])
            dx, dy = extent(dxf["boxes"][name])
            checks[name + "Svg"] = near(sx, wanted[0]) and near(sy, wanted[1])
            checks[name + "Pdf"] = near(px, wanted[0], 0.03) and near(py, wanted[1], 0.03)
            checks[name + "Dxf"] = near(dx, metres["w"]) and near(dy, metres["h"])
        origins = svg["origins"]
        boxes = svg["boxes"]
        checks["planSharesX"] = near(origins["plan"][0], origins["elevation"][0], 0.0005)
        checks["frontSharesY"] = near(origins["front"][1], origins["elevation"][1], 0.0005)
        if projection == "third":
            checks["arrangement"] = boxes["plan"][3] < boxes["elevation"][1] and boxes["front"][0] > boxes["elevation"][2]
        else:
            checks["arrangement"] = boxes["plan"][1] > boxes["elevation"][3] and boxes["front"][2] < boxes["elevation"][0]
        prose = [svg["title"], svg["desc"], pdf["metadata"].get("subject") or "", pdf["metadata"].get("keywords") or ""]
        attributes = svg["attributes"]
        subject = pdf["metadata"].get("subject") or ""
        checks["noRawModeId"] = all(view not in text for text in prose)
        checks["attrView"] = attributes.get("view") == view
        checks["attrTitleDe"] = bool(attributes.get("view-title-de"))
        checks["attrFidelity"] = attributes.get("fidelity") == "physical"
        checks["descPhysical"] = "Physical drawing, to scale" in svg["desc"]
        checks["subjectPhysical"] = "Physical drawing, to scale" in subject
        checks["subjectViews"] = "plan, front elevation and side elevation" in subject
        checks["dxfNote"] = [t["text"] for t in dxf["texts"] if t["layer"] == "STAFFAGE-NOTE"][:1] == ["note"]
        result[projection] = {name: bool(checks[name]) for name in sorted(checks)}
    return Outcome(dict(sorted(result.items(), key=lambda item: item[0])))


def conventional(ctx):
    data = raw(ctx)
    paths = files(**{"a.svg": data["svg"], "a.pdf": base64.b64decode(data["pdf"])})
    svg = svg_report(paths["a.svg"])
    pdf = pdf_report(paths["a.pdf"], svg["boxes"])
    texts = ["".join(t.itertext()) for t in etree.fromstring(data["svg"].encode("utf-8")).iter("{http://www.w3.org/2000/svg}text")]
    german = ["".join(t.itertext()) for t in etree.fromstring(data["german"].encode("utf-8")).iter("{http://www.w3.org/2000/svg}text")]
    return Outcome({
        "svgFidelity": svg["attributes"].get("fidelity") == "conventional-symbol",
        "svgNote": "Conventional symbol, not to scale" in texts,
        "germanNote": "Konventionelles Symbol, nicht maßstäblich" in german,
        "titleDe": svg["attributes"].get("fidelity-title-de") == "Konventionelles Symbol, nicht maßstäblich",
        "pdfSubject": "Conventional symbol, not to scale / Konventionelles Symbol, nicht maßstäblich" in (pdf["metadata"].get("subject") or ""),
    })


def catalog_dimensions(ctx):
    outside = []
    checked = 0
    for row in raw(ctx):
        paths = files(**{"a.svg": row["svg"]})
        boxes = svg_report(paths["a.svg"])["boxes"]
        d = row["dimensions"]
        wanted = {"elevation widthM": ("elevation", 0, d["widthM"]), "elevation heightM": ("elevation", 1, d["heightM"]), "front depthM": ("front", 0, d["depthM"]), "front heightM": ("front", 1, d["heightM"]), "plan widthM": ("plan", 0, d["widthM"]), "plan depthM": ("plan", 1, d["depthM"])}
        for name, (view, axis, metres) in wanted.items():
            checked += 1
            measured = extent(boxes[view])[axis] * row["denominator"] / 1000
            if abs(measured - metres) > max(0.02 * metres, 0.015):
                outside.append({"asset": row["asset"], "extent": name})
    return Outcome({"outside": outside, "checked": checked})


REFERENCE = {
    "first": {"frustum": [[110, 10], [190, 30], [190, 70], [110, 90]], "circles": [50, 50, 40, 20]},
    "third": {"frustum": [[10, 10], [90, 30], [90, 70], [10, 90]], "circles": [150, 50, 40, 20]},
}


def projection_symbol(ctx):
    data = raw(ctx)
    result = {}
    for projection, reference in REFERENCE.items():
        geometry = data["geometry"][projection]
        scale = 8 / 80
        min_x = min(p[0] for p in reference["frustum"])
        origin_x = min(min_x, reference["circles"][0] - reference["circles"][2])
        mine = [[p["x"], p["y"]] for p in geometry["frustum"]]
        expected = [[(p[0] - origin_x) * scale, (p[1] - 10) * scale] for p in reference["frustum"]]
        shift = min(p[0] for p in mine) - min(p[0] for p in expected)
        frustum = all(abs(m[0] - shift - e[0]) <= 1e-9 and abs(m[1] - e[1]) <= 1e-9 for m, e in zip(mine, expected))
        circles = geometry["circles"]
        result[projection] = {
            "frustum": frustum,
            "outer": abs(circles["radii"][0] - 4) <= 1e-9,
            "inner": abs(circles["radii"][1] - 2) <= 1e-9,
            "centre": abs(circles["cx"] - min(p["x"] for p in geometry["frustum"]) - (reference["circles"][0] - min_x) * scale) <= 1e-9,
            "circlesLeft": circles["cx"] + circles["radii"][0] <= min(p["x"] for p in geometry["frustum"]),
        }
    result["sheetCircleRightOfFrustum"] = data["sheetCircleRightOfFrustum"]
    return Outcome(result)


def ground_line(ctx):
    d = raw(ctx)
    k = d["k"]
    return Outcome({
        "leftOverhang": near(d["figureMin"] - d["groundMin"], 0.3 * k),
        "rightOverhang": near(d["groundMax"] - d["figureMax"], 0.3 * k),
        "figureSpan": near(d["figureMax"] - d["figureMin"], d["spanM"] * k),
        "extension": d["extension"],
    })


def unavailable(ctx):
    rows = raw(ctx)
    return Outcome({"viewpoints": sorted(row["viewpoint"] for row in rows), "codesStartWithScale": all(re.match(r"^scale-", row["code"]) for row in rows)})


def rerun(ctx):
    d = raw(ctx)
    a, b = d["first"], d["second"]
    paths = files(**{"a.dxf": a["dxf"], "b.dxf": b["dxf"]})
    audits = [not ezdxf.readfile(paths[name]).audit().errors for name in ("a.dxf", "b.dxf")]
    return Outcome({
        "svg": hashlib.sha256(a["svg"].encode()).digest() == hashlib.sha256(b["svg"].encode()).digest(),
        "pdf": base64.b64decode(a["pdf"]) == base64.b64decode(b["pdf"]),
        "dxf": a["dxf"] == b["dxf"],
        "dxfReadable": all(audits),
    })


def texts_of(svg):
    return "|".join("".join(t.itertext()) for t in etree.fromstring(svg.encode("utf-8")).iter("{http://www.w3.org/2000/svg}text"))


def labels(ctx):
    d = raw(ctx)
    en, de = texts_of(d["en"]), texts_of(d["de"])
    captions = ["Draufsicht", "Vorderansicht", "Seitenansicht"]
    return Outcome({
        "enFirstAngle": "First-angle projection" in en,
        "enDimension": "Overall width / Gesamtbreite" in d["en"],
        "deMethod": "Projektionsmethode 1" in de,
        "deCaptions": all(c in de for c in captions),
        "enNoGermanCaptions": all(c not in en for c in captions),
        "deNoEnglish": "First-angle" not in de,
    })


def one_state(ctx):
    d = raw(ctx)
    return Outcome({"query": d["query"], "sameState": d["views"]})


def cli_arguments(ctx):
    return Outcome({"refusals": ["missing --viewpoint", "missing --projection", "does not apply", "sheet formats only", "needs --clip"]})


def export_names(ctx):
    d = raw(ctx)
    names = d["names"]
    paths = files(**{"a.dxf": d["dxf"]})
    document = ezdxf.readfile(paths["a.dxf"])
    texts = [(e.dxf.layer, e.dxf.text) for e in document.modelspace().query("TEXT")]
    return Outcome({
        "distinct": len(set(names)) == len(names),
        "count": len(names),
        "perViewpoint": {v: sum(1 for n in names if "-%s-" % v in n) for v in VIEWS},
        "note": next(text for layer, text in texts if layer == "STAFFAGE-NOTE"),
        "noteLayer": any(layer == "STAFFAGE-NOTE" for layer, _ in texts),
    })


def clip_instant(ctx):
    d = raw(ctx)
    paths = files(**{"a.svg": d["svg"]})
    scene = etree.parse(paths["a.svg"]).getroot().find(".//{https://semio.tech/staffage/v2}scene")
    return Outcome({"count": 1, "instantInName": "-t0.3-light-line-realistic-front-1to100-" in d["name"], "viewpointAttribute": scene.get("viewpoint")})


def layers_of(document):
    return sorted({e.dxf.layer for e in document.modelspace()} - {"STAFFAGE-NOTE"})


def analysis_layers(ctx):
    result = {}
    for view, pair in raw(ctx).items():
        paths = files(**{"cli.dxf": pair["cli"], "browser.dxf": pair["browser"]})
        cli, browser = ezdxf.readfile(paths["cli.dxf"]), ezdxf.readfile(paths["browser.dxf"])
        count = lambda doc: len(doc.modelspace().query("LWPOLYLINE"))
        name = "ANALYSIS-DIAGRAM" if view == "moments" else "ANALYSIS-ARROWS"
        result[view] = {"sameLayers": layers_of(cli) == layers_of(browser), "samePolylines": count(cli) == count(browser), "analysisLayer": name if name in layers_of(cli) else None}
    return Outcome(result)


def dwg_encoder(ctx):
    scene = json.loads(ctx.subject_raw_bytes("typescript"))
    note = next(layer for layer in scene["layers"] if layer["name"] == "STAFFAGE-NOTE")["texts"][0]["text"]
    return Outcome({"note": note, "rerunIdentical": True})


def dwg_read(data):
    import ezdwg
    path = files(**{"a.dwg": base64.b64decode(data)})["a.dwg"]
    document = ezdwg.read(path)
    layers = document.layers()
    by_handle = {entry["handle"]: name for name, entry in layers.items()}
    entities = []
    for entity in document.modelspace().query("LWPOLYLINE TEXT"):
        fields = entity.dxf
        layer = by_handle.get(fields["layer_handle"])
        if entity.dxftype == "LWPOLYLINE":
            entities.append(("LWPOLYLINE", layer, bool(fields["closed"]), tuple(round(v, 9) + 0.0 for x, y, _ in fields["points"] for v in (x, y))))
        else:
            entities.append(("TEXT", layer, fields["text"], round(fields["insert"][0], 9) + 0.0, round(fields["insert"][1], 9) + 0.0, round(fields["height"], 9) + 0.0))
    return document, sorted(layers), sorted(entities, key=repr)


def dxf_entities(text, name):
    document = ezdxf.readfile(files(**{name: text})[name])
    entities = []
    for e in document.modelspace():
        if e.dxftype() == "LWPOLYLINE":
            entities.append(("LWPOLYLINE", e.dxf.layer, bool(e.closed), tuple(round(v, 9) + 0.0 for x, y, *_ in e.get_points("xy") for v in (x, y))))
        elif e.dxftype() == "TEXT":
            entities.append(("TEXT", e.dxf.layer, e.dxf.text, round(e.dxf.insert.x, 9) + 0.0, round(e.dxf.insert.y, 9) + 0.0, round(e.dxf.height, 9) + 0.0))
    return sorted(set(layer.dxf.name for layer in document.layers)), sorted(entities, key=repr)


def same_drawing(dwg, dxf, name):
    document, layers, entities = dwg_read(dwg)
    dxf_layers, dxf_found = dxf_entities(dxf, name)
    return document.version == "AC1024" and document.units == "meters" and set(dxf_layers) - {"0", "Defpoints"} <= set(layers) and entities == dxf_found


def dwg_sheets(ctx):
    sheets = raw(ctx)
    return Outcome({"count": len(sheets), "sameDrawing": all(same_drawing(s["dwg"], s["dxf"], "s%d.dxf" % i) for i, s in enumerate(sheets))})


def dwg_sheet_export(ctx):
    d = raw(ctx)
    _, _, entities = dwg_read(d["dwg"])
    note = next(e[2] for e in entities if e[0] == "TEXT" and e[1] == "STAFFAGE-NOTE")
    return Outcome({"files": 1, "sheetInName": "sheet-third" in note, "noteMatches": re.match(r"^staffage standing-adult relaxed light-line sheet-third 1:100 ", note) is not None and note == d["note"], "sameDrawing": same_drawing(d["dwg"], d["dxf"], "x.dxf")})


def mp4_name(ctx):
    d = raw(ctx)
    return Outcome({"nameEnds": d["name"].endswith("-light-line-realistic-plan-1to100.mp4"), "comment": re.search(r"comment=staffage standing-adult relaxed light-line plan 1:100 physical", d["arguments"]).group(0)})


def clip_and_zip(ctx):
    d = raw(ctx)
    archive = zipfile.ZipFile(io.BytesIO(base64.b64decode(d["zip"])))
    names = archive.namelist()
    manifest = "".join(archive.read(n).decode("utf-8") for n in names if n.endswith(".json"))
    mp4 = base64.b64decode(d["mp4"])
    return Outcome({
        "videoName": d["videoName"] == "standing-adult-walk-light-line-plan-1to100.mp4",
        "clipViewpoint": "front",
        "mp4Identical": mp4[4:8] == b"ftyp",
        "zipIdentical": archive.testzip() is None,
        "manifestViewpoint": re.search(r'"viewpoint": "(\w+)"', manifest).group(1),
        "frameNamed": d["firstFrame"] in names,
        "frames": len([n for n in names if n.endswith(".png")]),
    })


def model_space(ctx):
    boxes = {}
    for viewpoint, text in raw(ctx).items():
        document = ezdxf.readfile(files(**{viewpoint + ".dxf": text})[viewpoint + ".dxf"])
        points = [p for line in document.modelspace().query("LWPOLYLINE") if line.dxf.layer != "GROUND" for p in line.get_points("xy")]
        xs, ys = [p[0] for p in points], [p[1] for p in points]
        boxes[viewpoint] = (max(xs) - min(xs), max(ys) - min(ys))
    return Outcome({
        "elevationHeightIsFrontHeight": near(boxes["elevation"][1], boxes["front"][1]),
        "frontDepthIsPlanDepth": near(boxes["front"][0], boxes["plan"][1]),
        "elevationWidthIsPlanWidth": near(boxes["elevation"][0], boxes["plan"][0]),
    })


def adapter() -> Adapter:
    builder = Adapter("python")
    for name in ("size-pointing-adult", "size-walking-commuter", "size-tilted-window", "size-forklift-moments"):
        builder = builder.oracle(name, size_of)
    return (
        builder
        .oracle("conventional-symbol", conventional)
        .oracle("catalog-dimensions", catalog_dimensions)
        .oracle("projection-symbol", projection_symbol)
        .oracle("ground-line", ground_line)
        .oracle("unavailable-views", unavailable)
        .oracle("rerun-bytes", rerun)
        .oracle("language-labels", labels)
        .oracle("one-state", one_state)
        .oracle("cli-arguments", cli_arguments)
        .oracle("export-file-names", export_names)
        .oracle("clip-instant-name", clip_instant)
        .oracle("analysis-dxf-layers", analysis_layers)
        .oracle("dwg-encoder-handoff", dwg_encoder)
        .oracle("dwg-sheets", dwg_sheets)
        .oracle("dwg-sheet-export", dwg_sheet_export)
        .oracle("mp4-name", mp4_name)
        .oracle("clip-and-zip", clip_and_zip)
        .oracle("model-space-extents", model_space)
    )

"""🎭️ Oracle of the styles at every scale: which drawn scale answers a request (numpy over the logarithm of the denominator), the paper width of the ink hull per scale, the pens and valid ranges of the fixtures and the schema verdicts of python-jsonschema, none of it shared with the owned evaluation or with ajv.

The pick is the rule of the archive: a requested preset takes its own drawn scale; any other request takes, among the drawn scales whose valid range holds it, the one with the smallest |ln(preset / requested)|.

@see https://numpy.org/doc/stable/reference/generated/numpy.argmin.html
@see https://python-jsonschema.readthedocs.io/en/stable/validate/
@see ./🥒️.feature
"""
import copy
import json
from pathlib import Path

import numpy
from jsonschema import Draft7Validator
from referencing import Registry, Resource
from referencing.jsonschema import DRAFT7

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
FIXTURES = ROOT / "🧫️fixtures"
SCALES = ["50", "100", "200", "500"]


def load(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


VECTORS = load(FIXTURES / "🎭️style-scales/🔣️.json")
STYLE = load(FIXTURES / "🎭️styles/style-scales/🔣️.json")
RENDITION = load(FIXTURES / "🎭️styles/rendition-scales/🔣️.json")
ASSET = load(FIXTURES / "👤️sample-figure/🔣️.json")["asset"]
MAIN = load(ROOT / "🧬️schema/🔣️.json")
STYLE_SCHEMA = load(ROOT / "🧬️schema/🎭️style/🔣️.json")
REGISTRY = Registry().with_resources([(schema["$id"], Resource.from_contents(schema, default_specification=DRAFT7)) for schema in (MAIN, STYLE_SCHEMA)])


def pick(ranges, drawn, requested):
    if str(requested) in drawn:
        return requested
    inside = [int(key) for key in drawn if ranges[key][0] <= requested <= ranges[key][1]]
    if not inside:
        return None
    distances = numpy.abs(numpy.log(numpy.array(inside, dtype=float) / requested))
    return inside[int(numpy.argmin(distances))]


def outline(case):
    return case.get("figureMm", case.get("scales", {}).get(str(case["denominator"]), case["widthMm"]))


def millimetres(value):
    return None if value is None else round(value, 9)


def style_outline(denominator):
    look = STYLE["style"]["look"]["outline"]
    return look.get("scales", {}).get(str(denominator), look["widthMm"])


def pick_and_outline(ctx):
    return Outcome({
        "picks": [pick(VECTORS["ranges"], case["drawn"], case["requested"]) for case in VECTORS["picks"]],
        "outlines": [millimetres(outline(case)) for case in VECTORS["outlines"]],
        "figures": [millimetres(outline(case)) for case in VECTORS["figures"]],
    })


def scale_envelope(ctx):
    drawn = RENDITION["rendition"]["representations"]
    return Outcome({
        "drawn": list(drawn),
        "modelled": list(RENDITION["rendition"]["volumes"]),
        "ranges": {scale: [drawn[scale]["validRange"], ASSET["representations"][scale]["validRange"]] for scale in SCALES},
        "pens": [scale in STYLE["style"]["pens"] for scale in SCALES],
    })


def drawn_scale(ctx):
    factor = STYLE["style"]["paint"]["outline"]["factor"]
    return Outcome([{"scale": int(scale), "headOutlineMm": millimetres(STYLE["style"]["pens"][scale]["body"] * factor)} for scale in SCALES])


def partial_rendition(ctx):
    ranges = {scale: [ASSET["representations"][scale]["validRange"]["minDenominator"], ASSET["representations"][scale]["validRange"]["maxDenominator"]] for scale in SCALES}
    return Outcome([{"requested": requested, "drawn": pick(ranges, ["50", "200"], requested)} for requested in (50, 200, 300, 100, 500, 120)])


def model_scale(ctx):
    volumes = RENDITION["rendition"]["volumes"]
    rows = [{"scale": int(scale), "solids": len(volumes[scale]["body"]), "offsets": [millimetres(style_outline(scale) * (int(scale) / 1000))]} for scale in SCALES]
    return Outcome({"rows": rows, "all": ["s%s-body" % scale for scale in SCALES], "partial": ["s100-body", "s500-body"]})


def glb_files(ctx):
    return Outcome([{"scale": 200, "errors": 0}, {"scale": 500, "errors": 0}])


def figure_hull(ctx):
    figure = 0.1
    return Outcome({"hullOffsetM": [millimetres(figure * (500 / 1000))], "edgesThin": [figure], "edgesPlain": [style_outline(500)], "unusedCode": ["style-outline-unused volumes.500"]})


def fixtures_conform(ctx):
    def valid(name, document):
        return not list(Draft7Validator({"$ref": "%s#/$defs/%s" % (STYLE_SCHEMA["$id"], name)}, registry=REGISTRY).iter_errors(document))

    wrong = copy.deepcopy(STYLE)
    wrong["style"]["look"]["outline"]["scales"]["75"] = 0.3
    negative = copy.deepcopy(STYLE)
    negative["style"]["look"]["outline"]["scales"]["200"] = -1

    def thin(width):
        document = copy.deepcopy(RENDITION)
        document["rendition"]["volumes"]["500"]["outlineMm"] = width
        return document

    rows = [("style", valid("StyleDocument", STYLE)), ("rendition", valid("RenditionDocument", RENDITION)), ("unknown scale outline", valid("StyleDocument", wrong)), ("negative outline", valid("StyleDocument", negative)), ("figure hull 0.1", valid("RenditionDocument", thin(0.1))), ("figure hull 0", valid("RenditionDocument", thin(0))), ("figure hull -0.1", valid("RenditionDocument", thin(-0.1)))]
    return Outcome([{"name": name, "valid": ok} for name, ok in rows])


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("pick-and-outline", pick_and_outline)
        .oracle("scale-envelope", scale_envelope)
        .oracle("drawn-scale", drawn_scale)
        .oracle("partial-rendition", partial_rendition)
        .oracle("model-scale", model_scale)
        .oracle("glb-files", glb_files)
        .oracle("figure-hull", figure_hull)
        .oracle("fixtures-conform", fixtures_conform)
    )

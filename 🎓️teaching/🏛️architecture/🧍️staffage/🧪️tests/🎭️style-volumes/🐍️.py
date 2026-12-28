"""🎭️ Oracle of the styled 3D body: python-jsonschema judges the schema variants, and the colours, looks, edges, names and scenes of the body are derived from the fixture style and rendition with an own sRGB transfer function, without sharing code with three, the Khronos validator or the owned model builder.

@see https://python-jsonschema.readthedocs.io/en/stable/validate/
@see ./🥒️.feature
"""
import copy
import json
from pathlib import Path

from jsonschema import Draft7Validator
from referencing import Registry, Resource
from referencing.jsonschema import DRAFT7

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
FIXTURES = ROOT / "🧫️fixtures"


def load(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


BASE = load(FIXTURES / "🎭️styles/style/🔣️.json")["style"]
DOCUMENT = load(FIXTURES / "🎭️styles/rendition/🔣️.json")
RENDITION = DOCUMENT["rendition"]
VOLUME = RENDITION["volumes"]["50"]
BODY = VOLUME["body"]
MAIN = load(ROOT / "🧬️schema/🔣️.json")
STYLE = load(ROOT / "🧬️schema/🎭️style/🔣️.json")
REGISTRY = Registry().with_resources([(schema["$id"], Resource.from_contents(schema, default_specification=DRAFT7)) for schema in (MAIN, STYLE)])


def linear(colour):
    channels = [int(colour[i : i + 2], 16) / 255 for i in (1, 3, 5)]
    return [round(c * 0.0773993808 if c < 0.04045 else ((c + 0.055) / 1.055) ** 2.4, 5) for c in channels]


def rows(builder):
    return sorted(({"id": solid["id"], **builder(solid)} for solid in BODY), key=lambda row: row["id"])


def round5(values):
    return [round(value, 5) for value in values]


def styled_body(ctx):
    swatches = BASE["swatches"]
    look = {"roughness": 0.8, "metallic": 0.1}
    return Outcome(rows(lambda solid: {
        "light": linear(swatches[solid["swatch"]]["light"]),
        "dark": linear(swatches[solid["swatch"]]["dark"]),
        "paper": [linear(BASE["paper"]["light"]), linear(BASE["paper"]["dark"])],
        **look,
    }))


def edges_flat(ctx):
    plain = "outline" not in {"shading": "unlit", "roughness": 1, "metallic": 0}
    return Outcome({"solidEdgeAlpha": [0, 0] if plain else [1, 1], "lineEdgeAlpha": 1, "unlit": [True]})


def emissive(ctx):
    swatches = BASE["swatches"]
    return Outcome(rows(lambda solid: {"emissive": linear(swatches[solid["swatch"]]["light"]) if solid["swatch"] == "cloth" else [0.0, 0.0, 0.0], "metallic": 0.9}))


def scenes_poses(ctx):
    scenes = [name for scale in RENDITION["volumes"] for name in ("s%s-body" % scale, "s%s-thermal" % scale, "s%s-structure" % scale)]
    return Outcome({"scenes": scenes, "bodySolids": sorted(solid["id"] for solid in BODY), "riddenBones": sorted({solid["bone"] for solid in BODY}), "animations": 1})


def refusals(ctx):
    modelled = list(RENDITION["volumes"])
    return Outcome({"modelled": modelled, "codes": ["model-style-missing", "model-style-mismatch", "model-style-mismatch", "model-style-scale-unavailable" if "100" not in modelled else "none", "model-scale-unknown", "model-style-scale-unavailable"]})


def file_names(ctx):
    def glb(asset, pose, style):
        return "%s.%s.glb" % (asset, pose) if style == "realistic" else "%s.%s.%s.glb" % (asset, pose, style)

    def model(asset, kind, name, style):
        return "%s.%s.%s.json" % (asset, name, kind) if style == "realistic" else "%s.%s.%s.%s.json" % (asset, name, kind, style)

    return Outcome({
        "names": [glb("a", "stand", "realistic"), glb("a", "stand", "goofy"), model("a", "clip", "walk", "retro"), model("a", "pose", "stand", "realistic"), "a.walk.s50.light-solid.manga.fbx", "a.futuristic.zip", "a.zip"],
        "fbxBodyScales": [int(scale) for scale in RENDITION["volumes"]],
    })


def glb_materials(ctx):
    swatches = BASE["swatches"]
    used = sorted({solid["swatch"] for solid in BODY})
    return Outcome({"swatches": [{"id": name, "baseColor": linear(swatches[name]["light"]), "emissive": linear(swatches[name]["light"]) if name == "cloth" else [0.0, 0.0, 0.0]} for name in used], "unlitExtension": True})


def outline_shell(ctx):
    width = BASE["look"]["outline"]["widthMm"]
    return Outcome({
        "offsetM": [width * (50 / 1000)],
        "hullSolids": sorted(solid["id"] for solid in BODY),
        "hullInk": {"light-solid": linear(BASE["ink"]["light"]), "dark-solid": linear(BASE["ink"]["dark"]), "light-line": linear(BASE["ink"]["light"]), "dark-line": linear(BASE["ink"]["dark"])},
    })


def cli_batch(ctx):
    return Outcome({"styles": ["goofy", "retro", "manga", "realistic"], "unstyled": ["lone-figure"], "folder": "goofy"})


def axonometric(ctx):
    return Outcome({"edgeInk": [BASE["ink"]["light"]], "edgeWidthMm": [BASE["look"]["outline"]["widthMm"]], "paper": BASE["paper"]["light"]})


def styled_roles(ctx):
    solids = sorted(solid["id"] for solid in BODY)
    return Outcome({"withoutRealisticPen": solids, "withoutStylePen": solids})


def mutated(change):
    copied = copy.deepcopy(DOCUMENT)
    change(copied)
    return copied


def schema_verdicts(ctx):
    cases = [
        ("the fixture rendition", DOCUMENT),
        ("a solid without swatch", mutated(lambda d: d["rendition"]["volumes"]["50"]["body"][0].pop("swatch"))),
        ("a thermal list in a styled body", mutated(lambda d: d["rendition"]["volumes"]["50"].update(thermal=[]))),
        ("volumes missing", mutated(lambda d: d["rendition"].pop("volumes"))),
        ("a styled body of another scale key", mutated(lambda d: d["rendition"]["volumes"].update({"75": d["rendition"]["volumes"]["50"]}))),
        ("a solid of an unknown kind", mutated(lambda d: d["rendition"]["volumes"]["50"]["body"][0].update(kind="torus"))),
    ]
    validator = Draft7Validator({"$ref": "%s#/$defs/RenditionDocument" % STYLE["$id"]}, registry=REGISTRY)
    return Outcome([{"name": name, "valid": not list(validator.iter_errors(document))} for name, document in cases])


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("styled-body", styled_body)
        .oracle("edges-flat", edges_flat)
        .oracle("emissive", emissive)
        .oracle("scenes-poses", scenes_poses)
        .oracle("refusals", refusals)
        .oracle("file-names", file_names)
        .oracle("glb-materials", glb_materials)
        .oracle("outline-shell", outline_shell)
        .oracle("cli-batch", cli_batch)
        .oracle("axonometric", axonometric)
        .oracle("styled-roles", styled_roles)
        .oracle("schema-verdicts", schema_verdicts)
    )

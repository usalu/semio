"""🎭️ Oracle of the style schema: python-jsonschema validates the vectors, the style registry, the rendition files and the manifest against `semio.staffage-style/v1` and `semio.staffage/v2` without sharing code with ajv or with the owned validator.

The patches of the vectors are applied here with their own code, the structure of the schemas is read here and the files of the catalog are walked here.

@see https://python-jsonschema.readthedocs.io/en/stable/validate/
@see ./🥒️.feature
"""
import copy
import json
import multiprocessing
from functools import lru_cache
import math
import os
import tempfile
from pathlib import Path

from jsonschema import Draft7Validator
from referencing import Registry, Resource
from referencing.jsonschema import DRAFT7

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
CATALOG = ROOT / "🗂️catalog"
MAIN = json.loads((ROOT / "🧬️schema/🔣️.json").read_text(encoding="utf-8"))
STYLE = json.loads((ROOT / "🧬️schema/🎭️style/🔣️.json").read_text(encoding="utf-8"))
VECTOR_DIR = ROOT / "🧫️fixtures/🎭️style-schema"
VECTORS = json.loads((VECTOR_DIR / "🔣️.json").read_text(encoding="utf-8"))
REGISTRY = Registry().with_resources([(schema["$id"], Resource.from_contents(schema, default_specification=DRAFT7)) for schema in (MAIN, STYLE)])
TARGETS = {"style": (STYLE, "StyleDocument"), "rendition": (STYLE, "RenditionDocument"), "asset": (MAIN, "AssetDocument"), "manifest": (MAIN, "Manifest")}


@lru_cache(maxsize=None)
def validator(target):
    schema, name = TARGETS[target]
    return Draft7Validator({"$ref": "%s#/$defs/%s" % (schema["$id"], name)}, registry=REGISTRY)


def valid(target, document):
    return validator(target).is_valid(document)


def step(node, segment):
    if not isinstance(node, list):
        return segment
    if segment == "-":
        return len(node)
    if segment.startswith("id="):
        for index, item in enumerate(node):
            if item["id"] == segment[3:]:
                return index
        raise KeyError(segment)
    return int(segment)


def patched(document, operations):
    root = copy.deepcopy(document)
    for operation in operations:
        segments = operation["path"].split("/")[1:]
        node = root
        for segment in segments[:-1]:
            node = node[step(node, segment)]
        key = step(node, segments[-1])
        value = copy.deepcopy(operation.get("value"))
        if operation["op"] == "remove":
            node.pop(key) if isinstance(node, list) else node.pop(key, None)
        elif operation["op"] == "add" and isinstance(node, list):
            node.insert(key, value)
        else:
            node[key] = value
    return root


def load(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


def catalog_files():
    styles = sorted(folder.name for folder in (CATALOG / "🎭️styles").iterdir() if folder.is_dir())
    renditions = []
    for category in sorted(CATALOG.iterdir()):
        if not category.is_dir() or category.name == "🎭️styles":
            continue
        for asset in sorted(category.iterdir()):
            folder = asset / "🎭️styles"
            if asset.is_dir() and folder.is_dir():
                renditions += [(asset.name, style.name, style / "🔣️.json") for style in sorted(folder.iterdir()) if style.is_dir()]
    return styles, renditions


def by_name(rows):
    return sorted(rows, key=lambda row: row["name"])


def schema_contract(ctx):
    defs = STYLE["$defs"]
    shapes = MAIN["$defs"]["Shape"]["oneOf"]
    solids = MAIN["$defs"]["VolumeSolid"]["oneOf"]
    optional = lambda branches: all(branch["properties"].get("swatch", {}).get("$ref") == "#/$defs/Slug" and "swatch" not in branch["required"] for branch in branches)
    return Outcome({
        "sameDraft": STYLE["$schema"] == MAIN["$schema"],
        "versionOfId": STYLE["$id"] + "/v1",
        "styleIds": MAIN["$defs"]["StyleId"]["enum"],
        "fileStyleIds": defs["FileStyle"]["properties"]["id"]["enum"],
        "renditionStyleIds": defs["Rendition"]["properties"]["style"]["enum"],
        "documentVersions": [defs["StyleDocument"]["properties"]["version"]["const"], defs["RenditionDocument"]["properties"]["version"]["const"]],
        "allObjectsClosed": all(not (d.get("type") == "object" and "properties" in d) or d.get("additionalProperties") is False for d in defs.values()),
        "shapeKinds": [branch["properties"]["kind"]["const"] for branch in shapes],
        "shapeSwatchOptional": optional(shapes),
        "solidKinds": [branch["properties"]["kind"]["const"] for branch in solids],
        "solidSwatchOptional": optional(solids),
        "bodySwatchRequired": defs["StyleVolumeSolid"]["allOf"][1]["required"],
        "looksRequired": "look" in defs["FileStyle"]["required"],
        "volumesRequired": "volumes" in defs["Rendition"]["required"],
        "volumeScales": list(defs["Rendition"]["properties"]["volumes"]["properties"]),
        "representationScales": list(defs["Rendition"]["properties"]["representations"]["properties"]),
        "volumeOptionalFacets": ["thermal" in defs["StyleVolume"]["required"], "structure" in defs["StyleVolume"]["required"]],
        "manifestStylesRequired": "styles" in MAIN["$defs"]["ManifestEntry"]["required"],
    })


def vector_verdicts(ctx):
    bases = {target: load(VECTOR_DIR / path) for target, path in VECTORS["bases"].items()}
    rows = []
    for target in ("style", "rendition", "asset", "manifest"):
        for vector in VECTORS.get(target, []):
            document = patched(bases[target], vector["patch"])
            rows.append({"name": "%s: %s" % (target, vector["name"]), "schemaValid": valid(target, document["manifest"] if target == "manifest" else document)})
    styles, _ = catalog_files()
    rows += [{"name": "style file %s" % style, "schemaValid": valid("style", load(CATALOG / "🎭️styles" / style / "🔣️.json"))} for style in styles]
    return Outcome(by_name(rows))


def rendition_row(entry):
    asset, style, path = entry
    document = load(path)
    return {"name": "%s/%s" % (asset, style), "asset": document["rendition"]["asset"], "style": document["rendition"]["style"], "valid": valid("rendition", document)}


def fanned(work, entries):
    """🧵️ Maps `work` over `entries` on up to four forked workers (the validators are built before the fork), one slice of the entries each, results in the order of the entries; sequentially where the platform cannot fork. The children inherit `work` through the fork, so nothing is pickled but the plain result rows.

    @see https://docs.python.org/3/library/multiprocessing.html#contexts-and-start-methods
    """
    if "fork" not in multiprocessing.get_all_start_methods() or len(entries) < 16:
        return [work(entry) for entry in entries]
    context = multiprocessing.get_context("fork")
    count = max(1, min(os.cpu_count() or 1, 4))

    def child(sender, indices):
        try:
            sender.send(("rows", [work(entries[index]) for index in indices]))
        except BaseException as error:
            sender.send(("error", repr(error)))
        finally:
            sender.close()

    slices = [list(range(start, len(entries), count)) for start in range(count)]
    running = []
    for indices in slices:
        receiver, sender = context.Pipe(False)
        process = context.Process(target=child, args=(sender, indices))
        process.start()
        sender.close()
        running.append((process, receiver, indices))
    rows = [None] * len(entries)
    for process, receiver, indices in running:
        kind, payload = receiver.recv()
        process.join()
        if kind == "error":
            raise RuntimeError(payload)
        for index, row in zip(indices, payload):
            rows[index] = row
    return rows


def catalog_documents(ctx):
    styles, renditions = catalog_files()
    rows = []
    for style in styles:
        document = load(CATALOG / "🎭️styles" / style / "🔣️.json")
        rows.append({"folder": style, "id": document["style"]["id"], "rendition": document["style"]["rendition"], "valid": valid("style", document)})
    validator("rendition")
    drawn = fanned(rendition_row, renditions)
    return Outcome({"styles": sorted(rows, key=lambda row: row["folder"]), "renditions": sorted(drawn, key=lambda row: row["name"])})


def manifest_styles(ctx):
    manifest = load(CATALOG / "🔣️.json")
    _, renditions = catalog_files()
    on_disk = {}
    for asset, style, _ in renditions:
        on_disk.setdefault(asset, []).append(style)
    rows = [{"id": entry["id"], "styles": sorted(["realistic"] + on_disk.get(entry["id"], []))} for entry in manifest["entries"]]
    return Outcome({"valid": valid("manifest", manifest), "rows": sorted(rows, key=lambda row: row["id"])})


def loader_envelope(ctx):
    realistic = {"x0": 0, "x1": 2, "y0": 0, "y1": 4}

    def deviation(box):
        extents = {"x": realistic["x1"] - realistic["x0"], "y": realistic["y1"] - realistic["y0"]}
        edges = [abs(box["x0"] - realistic["x0"]) / extents["x"], abs(box["x1"] - realistic["x1"]) / extents["x"], abs(box["y0"] - realistic["y0"]) / extents["y"], abs(box["y1"] - realistic["y1"]) / extents["y"]]
        return max(edges)

    bases = {target: load(VECTOR_DIR / path) for target, path in VECTORS["bases"].items()}
    with tempfile.TemporaryDirectory() as root:
        styles = Path(root, "🎭️styles", "goofy")
        styles.mkdir(parents=True)
        (styles / "🔣️.json").write_text(json.dumps(bases["style"]), encoding="utf-8")
        folder = Path(root, "👤️humans", "sample-figure", "🎭️styles", "goofy")
        folder.mkdir(parents=True)
        (folder / "🔣️.json").write_text(json.dumps(bases["rendition"]), encoding="utf-8")

        def listed(category, asset):
            base = Path(root, category, asset, "🎭️styles")
            return ["realistic"] + (sorted(item.name for item in base.iterdir() if (item / "🔣️.json").is_file()) if base.is_dir() else [])

        rendition = Path(root, "👤️humans", "sample-figure", "🎭️styles", "manga", "🔣️.json")
        result = {
            "styles": sorted(item.name for item in Path(root, "🎭️styles").iterdir()),
            "rendition": json.loads(Path(folder, "🔣️.json").read_text(encoding="utf-8"))["rendition"]["asset"],
            "missingRendition": json.loads(rendition.read_text(encoding="utf-8")) if rendition.is_file() else None,
            "available": listed("👤️humans", "sample-figure"),
            "unknownAsset": listed("👤️humans", "nobody"),
            "emptyRegistry": sorted(item.name for item in Path(root, "nowhere", "🎭️styles").iterdir()) if Path(root, "nowhere", "🎭️styles").is_dir() else [],
        }
    return Outcome({"deviations": [round(deviation(realistic), 12), round(deviation({"x0": -0.5, "x1": 2, "y0": 0, "y1": 4}), 12), round(deviation({"x0": 0, "x1": 2, "y0": 0, "y1": 5}), 12)], "loader": result})


def complete_matrix(ctx):
    manifest = load(CATALOG / "🔣️.json")
    folders = {category["id"]: category["folder"] for category in manifest["categories"]}
    scales = ["50", "100", "200", "500"]
    missing = []
    shapes = {"type": "array", "minItems": 1}
    views = {name: shapes for name in ("elevation", "front", "plan")}
    geometry = {"type": "object", "properties": views, "required": list(views)}
    validators = {}
    for field, part, schema in (("representations", "geometry", geometry), ("volumes", "body", shapes)):
        validators[field] = Draft7Validator({"type": "object", "properties": {"status": {"const": "authored"}, part: schema}, "required": ["status", part]})
    for entry in manifest["entries"]:
        folder = CATALOG / folders[entry["category"]] / entry["id"]
        for scale in scales:
            if entry["representations"].get(scale) != "authored":
                missing.append(f"{entry['id']}/manifest/{scale}")
        for style in ("realistic", "goofy", "aquarell", "manga", "futuristic", "retro"):
            if style not in entry["styles"]:
                missing.append(f"{entry['id']}/{style}/manifest")
            path = (folder if style == "realistic" else folder / "🎭️styles" / style) / "🔣️.json"
            model = load(path)["asset" if style == "realistic" else "rendition"] if path.is_file() else {}
            for field, check in validators.items():
                for scale in scales:
                    if not check.is_valid(model.get(field, {}).get(scale)):
                        missing.append(f"{entry['id']}/{style}/{field}/{scale}")
    return Outcome({"missing": sorted(missing)})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("complete-matrix", complete_matrix)
        .oracle("schema-contract", schema_contract)
        .oracle("vector-verdicts", vector_verdicts)
        .oracle("catalog-documents", catalog_documents)
        .oracle("manifest-styles", manifest_styles)
        .oracle("loader-envelope", loader_envelope)
    )

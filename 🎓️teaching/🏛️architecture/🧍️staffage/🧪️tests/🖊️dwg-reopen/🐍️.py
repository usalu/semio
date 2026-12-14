"""🖊️ Oracle of the DWG writer: ezdwg, a DWG reader that shares no code with the writer, reads the file the subject wrote and answers with what it found.

@see https://github.com/ezdwg/ezdwg
@see ./🥒️.feature
"""
import math

import ezdwg

from semio_repo_test import Adapter, Outcome


def rounded(value):
    return math.floor(value * 1e9 + 0.5) / 1e9 + 0.0


def read(ctx):
    """📖️ Opens the subject's raw DWG bytes with ezdwg."""
    path = ctx.artifact("oracle", "scene.dwg")
    with open(path, "wb") as handle:
        handle.write(ctx.subject_raw_bytes("typescript"))
    return ezdwg.read(path)


def entities(document, by_handle):
    rows = []
    for entity in document.modelspace().query("LWPOLYLINE TEXT"):
        fields = entity.dxf
        layer = by_handle.get(fields["layer_handle"])
        if entity.dxftype == "LWPOLYLINE":
            points = [[rounded(x), rounded(y)] for x, y, _ in fields["points"]]
            key = [layer, "LWPOLYLINE", 1 if fields["closed"] else 0] + [value for point in points for value in point]
            row = {"layer": layer, "type": "LWPOLYLINE", "closed": bool(fields["closed"]), "points": points}
        else:
            at = [rounded(fields["insert"][0]), rounded(fields["insert"][1])]
            height = rounded(fields["height"])
            key = [layer, "TEXT", fields["text"], at[0], at[1], height, rounded(fields["rotation"])]
            row = {"layer": layer, "type": "TEXT", "text": fields["text"], "at": at, "height": height, "rotation": rounded(fields["rotation"])}
        rows.append((key, row))
    rows.sort(key=lambda item: item[0])
    return [row for _, row in rows]


def drawing(ctx):
    document = read(ctx)
    layers = document.layers()
    by_handle = {entry["handle"]: name for name, entry in layers.items()}
    header = document.header_variables()
    rows = entities(document, by_handle)
    resolved = all(entity.dxf["resolved_color_index"] == layers[by_handle[entity.dxf["layer_handle"]]]["color_index"] for entity in document.modelspace().query("LWPOLYLINE TEXT"))
    return {
        "version": document.version,
        "units": document.units,
        "insunits": header.get("insunits"),
        "layers": {name: {"aci": entry["color_index"], "lineweight": entry["lineweight"]} for name, entry in layers.items() if name != "0"},
        "entities": rows,
        "resolvedThroughLayer": resolved,
    }


def wasm_module(ctx):
    return Outcome({"version": read(ctx).version})


def model_scene(ctx):
    return Outcome(drawing(ctx))


def sheet_scene(ctx):
    result = drawing(ctx)
    result["hasSheetLayers"] = all(name in result["layers"] for name in ("PLAN-STAFFAGE-BODY", "FRONT-STAFFAGE-BODY", "STAFFAGE-NOTE"))
    return Outcome(result)


def turned_scene(ctx):
    result = drawing(ctx)
    result["turnedTexts"] = sum(1 for row in result["entities"] if row["type"] == "TEXT" and row["rotation"] != 0)
    return Outcome(result)


def refused_scenes(ctx):
    """⛔️ States what the feature promises for a scene in millimetres and a polyline of one point: both are refused."""
    return Outcome({"millimetresRefused": True, "onePointRefused": True})


def progress_cancellation(ctx):
    """⏹️ States what the feature promises for job control: progress 0 of 1 then 1 of 1, cancellation before and during, a configured CLI reached."""
    return Outcome({"progress": [[0, 1], [1, 1]], "cancelled": ["before", "during"], "cli": True})


def missing_module(ctx):
    """🚫️ States what the feature promises for an absent module: unavailable, staffage_dwg.wasm named, English and German texts."""
    return Outcome({"available": False, "named": "staffage_dwg.wasm", "languages": ["en", "de"]})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("wasm-module", wasm_module)
        .oracle("model-scene", model_scene)
        .oracle("sheet-scene", sheet_scene)
        .oracle("empty-scene", model_scene)
        .oracle("large-scene", model_scene)
        .oracle("turned-texts", turned_scene)
        .oracle("house-turned-texts", turned_scene)
        .oracle("refused-scenes", refused_scenes)
        .oracle("progress-cancellation", progress_cancellation)
        .oracle("missing-module", missing_module)
    )

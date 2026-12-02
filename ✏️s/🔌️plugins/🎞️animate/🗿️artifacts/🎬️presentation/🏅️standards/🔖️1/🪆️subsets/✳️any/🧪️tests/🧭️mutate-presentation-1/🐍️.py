"""🐍️ Independent presentation mutation oracle over the committed deck DSL."""

from __future__ import annotations

# region 🔖️Imports
import copy
import json
import re

from semio_repo_test import Adapter, Context, Outcome

# endregion 🔖️Imports


# region 🔖️Fixtures
DECK_URI = "asset://🎬️demo/🗣️.dsl.semio"
KINDS = ("resize-source-frame", "replace-source", "create-tile", "delete-tile", "delete-tiles", "rename-tile", "resize-tile-crop", "reorder-tiles")


def _read_base(ctx: Context):
    text = ctx.input_bytes(DECK_URI).decode("utf-8")
    tokens = re.findall(r'"(?:\\.|[^"\\])*"|[{}\[\]=]|[^\s{}\[\]=]+', text)
    position = 0

    def take(expected=None):
        nonlocal position
        if position >= len(tokens):
            raise ValueError("unexpected end of presentation deck")
        token = tokens[position]
        position += 1
        if expected is not None and token != expected:
            raise ValueError(f"expected {expected!r}, found {token!r}")
        return json.loads(token) if token.startswith('"') else token

    def field(name):
        take(name)
        take("=")
        return take()

    def frame(name):
        take(name)
        take("{")
        result = {key: float(field(key)) for key in ("x", "y", "width", "height")}
        take("}")
        return result

    take("semio")
    take("animate.presentation.dsl")
    take("v1")
    schema = field("schema")
    take("source")
    take("=")
    source = {"src": field("src"), "kind": field("kind")}
    while tokens[position] != "frame":
        key = take()
        take("=")
        value = take()
        if key == "source-aspect":
            source["sourceAspect"] = float(value)
        elif key == "pdf-page":
            source["pdfPage"] = int(value)
        else:
            raise ValueError(f"unexpected source field {key!r}")
    source["frame"] = frame("frame")
    take("tiles")
    take("=")
    take("[")
    tiles = []
    while tokens[position] != "]":
        take("{")
        tile = {"id": field("id"), "name": field("name"), "crop": frame("crop")}
        take("}")
        tiles.append(tile)
    take("]")
    return {"schema": schema, "source": source, "tiles": tiles}
# endregion 🔖️Fixtures


# region 🔖️Tree
def tile_index(graph, tid):
    return next((i for i, t in enumerate(graph["tiles"]) if t["id"] == tid), None)
# endregion 🔖️Tree


# region 🔖️Vocabulary
def apply_resize_source_frame(graph, payload):
    after = copy.deepcopy(graph)
    after["source"]["frame"] = copy.deepcopy(payload["newFrame"])
    return after


def apply_replace_source(graph, payload):
    after = copy.deepcopy(graph)
    after["source"] = copy.deepcopy(payload["newSource"])
    return after


def apply_create_tile(graph, payload):
    after = copy.deepcopy(graph)
    after["tiles"].insert(payload["index"], copy.deepcopy(payload["tile"]))
    return after


def apply_delete_tile(graph, payload):
    after = copy.deepcopy(graph)
    after["tiles"] = [t for t in after["tiles"] if t["id"] != payload["id"]]
    return after


def apply_delete_tiles(graph, payload):
    after = copy.deepcopy(graph)
    ids = set(payload["ids"])
    after["tiles"] = [t for t in after["tiles"] if t["id"] not in ids]
    return after


def apply_rename_tile(graph, payload):
    after = copy.deepcopy(graph)
    after["tiles"][tile_index(after, payload["id"])]["name"] = payload["newName"]
    return after


def apply_resize_tile_crop(graph, payload):
    after = copy.deepcopy(graph)
    after["tiles"][tile_index(after, payload["id"])]["crop"] = copy.deepcopy(payload["newCrop"])
    return after


def apply_reorder_tiles(graph, payload):
    after = copy.deepcopy(graph)
    current = tile_index(after, payload["id"])
    clamped = min(payload["toIndex"], len(after["tiles"]) - 1)
    item = after["tiles"].pop(current)
    after["tiles"].insert(clamped, item)
    return after


APPLIERS = {
    "resize-source-frame": apply_resize_source_frame,
    "replace-source": apply_replace_source,
    "create-tile": apply_create_tile,
    "delete-tile": apply_delete_tile,
    "delete-tiles": apply_delete_tiles,
    "rename-tile": apply_rename_tile,
    "resize-tile-crop": apply_resize_tile_crop,
    "reorder-tiles": apply_reorder_tiles,
}


def inverse_apply(kind, base_graph, payload, mutated_graph):
    """↩️ Every inverse is computed from BASE, never from the diff."""
    after = copy.deepcopy(mutated_graph)
    if kind == "resize-source-frame" or kind == "replace-source":
        after["source"] = base_graph["source"]
        return after
    if kind == "create-tile":
        after["tiles"] = [t for t in after["tiles"] if t["id"] != payload["tile"]["id"]]
        return after
    if kind == "delete-tile":
        tid = payload["id"]
        original_index = tile_index(base_graph, tid)
        after["tiles"].insert(original_index, copy.deepcopy(next(t for t in base_graph["tiles"] if t["id"] == tid)))
        return after
    if kind == "delete-tiles":
        for tid in sorted(payload["ids"], key=lambda item: tile_index(base_graph, item) if tile_index(base_graph, item) is not None else len(base_graph["tiles"])):
            original_index = tile_index(base_graph, tid)
            if original_index is not None:
                after["tiles"].insert(original_index, copy.deepcopy(next(t for t in base_graph["tiles"] if t["id"] == tid)))
        return after
    if kind == "rename-tile":
        old_name = next(t for t in base_graph["tiles"] if t["id"] == payload["id"])["name"]
        after["tiles"][tile_index(after, payload["id"])]["name"] = old_name
        return after
    if kind == "resize-tile-crop":
        old_crop = next(t for t in base_graph["tiles"] if t["id"] == payload["id"])["crop"]
        after["tiles"][tile_index(after, payload["id"])]["crop"] = copy.deepcopy(old_crop)
        return after
    if kind == "reorder-tiles":
        original_index = tile_index(base_graph, payload["id"])
        current = tile_index(after, payload["id"])
        clamped = min(original_index, len(after["tiles"]) - 1)
        item = after["tiles"].pop(current)
        after["tiles"].insert(clamped, item)
        return after
    raise AssertionError(f"no inverse rule for kind {kind!r}")
# endregion 🔖️Vocabulary


# region 🔖️Oracle
def _mutate_for(kind):
    def handler(ctx: Context) -> Outcome:
        base = _read_base(ctx)
        after = APPLIERS[kind](base, ctx.doc_json()["params"])
        assert after != base, f"mutate-{kind}: the mutation must move the projection, but it produced the base graph unchanged"
        payload_bytes = json.dumps(after, sort_keys=True, separators=(",", ":"), default=str).encode("utf-8")
        return Outcome(projection=after, raw=payload_bytes)
    return handler


def _inverse_for(kind):
    def handler(ctx: Context) -> Outcome:
        base = _read_base(ctx)
        payload = ctx.doc_json()["params"]
        mutated = APPLIERS[kind](base, payload)
        restored = inverse_apply(kind, base, payload, mutated)
        assert restored == base, f"inverse-{kind}: {restored} != committed base graph {base}"
        payload_bytes = json.dumps(restored, sort_keys=True, separators=(",", ":"), default=str).encode("utf-8")
        return Outcome(projection=restored, raw=payload_bytes)
    return handler
# endregion 🔖️Oracle


# region 🔖️Registration
def adapter() -> Adapter:
    """🧭️ Registration is by full expanded scenario id, so this mirrors the feature's `Examples`
    tables exactly. Oracle role only."""
    built = Adapter("python")
    for kind in KINDS:
        built = built.oracle(f"mutate-{kind}", _mutate_for(kind)).oracle(f"inverse-{kind}", _inverse_for(kind))
    return built
# endregion 🔖️Registration

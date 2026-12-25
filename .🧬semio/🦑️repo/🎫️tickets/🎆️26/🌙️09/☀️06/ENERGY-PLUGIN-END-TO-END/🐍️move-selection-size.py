"""↔️ Bytes of one move's forward operations in the history, before (one vertex replacement per surface and window) and after (`move-selection`), with the encoder port of `🐍️document-size-measure.py`."""
import pathlib

here = pathlib.Path(__file__).resolve().parent
source = (here / "🐍️document-size-measure.py").read_text().rsplit("\nmain()", 1)[0]
exec(compile(source, "measure", "exec"), globals())

DOCUMENT, DELTA = 8_388_576, [1.0, 0.5, 0.0]


def wire(operation):
    table, data = body(operation)
    return table + data


def old_operations(model):
    moved = lambda ring: [[p[0] + DELTA[0], p[1] + DELTA[1], p[2] + DELTA[2]] for p in ring]
    surfaces = [{"mutation": "replaceSurfaceVertices", "id": s["id"], "newVerticesM": moved(s["vertices_m"])} for s in model["surfaces"]]
    windows = [{"mutation": "replaceFenestrationVertices", "id": w["id"], "newVerticesM": moved(w["vertices_m"])} for w in model["fenestrations"] if w["vertices_m"]]
    return surfaces + windows


for zones in (1, 500):
    for authored in (False, True):
        model = office(zones, storeys=min(zones, 5))
        if authored:
            for index, window in enumerate(model["fenestrations"]):
                window["vertices_m"] = model["surfaces"][6 * index]["vertices_m"]
        before = [wire(op) for op in old_operations(model)]
        after = [wire({"mutation": "moveSelection", "ids": [z["id"] for z in model["zones"]], "offsetM": DELTA})]
        for label, operations in (("before", before), ("after", after)):
            raw = sum(len(op) for op in operations)
            stream = b"".join(operations)
            low, high = (raw + 150 * (len(operations) - 1), raw + 350 * (len(operations) - 1))
            print(f"{zones} zones, {'authored' if authored else 'derived'} windows, {label}: {len(operations)} operations, payload {raw} B, deflated {len(deflate(stream))} B, history with per-operation records about {low + 200}..{high + 500} B, moves until 8 MiB about {DOCUMENT // (high + 500)}..{DOCUMENT // (low + 200)}")

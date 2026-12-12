"""🧫️ Generates the language-agnostic tree evaluation cases from their analytic quantities (run: python3 gen-tree-cases.py <cases dir>)."""
import json, math, sys, pathlib

out = pathlib.Path(sys.argv[1])
POSE = lambda p=(0, 0, 0): {"position": list(p), "axis": [0, 0, 1], "angle": 0}
box = lambda w, d, h: {"kind": "box", "width": w, "depth": d, "height": h}
stock = {"id": "stock", "label": "Stock", "solid": box(2, 2, 2), "pose": POSE()}

def cut(id, inp, tool, pos=(0, 0, 0), enabled=True):
    return {"id": id, "label": id, "input": inp, "enabled": enabled, "measure": {"measure": "cut", "tool": tool, "pose": POSE(pos)}}

def drill(id, inp, radius, depth, pos):
    return {"id": id, "label": id, "input": inp, "enabled": True, "measure": {"measure": "drill", "radius": radius, "depth": depth, "pose": POSE(pos)}}

def attach(id, inp, comp, pos):
    return {"id": id, "label": id, "input": inp, "enabled": True, "measure": {"measure": "attach", "component": comp, "pose": POSE(pos)}}

def bb(lo, hi):
    return {"min": list(lo), "max": list(hi)}

def piece(id, producer, index, state, volume, bounds=None, step=None):
    node = {"id": id, "producer": producer, "index": index, "state": state, "volume": volume, "step": step}
    if bounds:
        node["bounds"] = bounds
    return node

def step(id, kind, inp, state, outputs, enabled=True, attachment=None):
    return {"id": id, "kind": kind, "input": inp, "enabled": enabled, "state": state, "attachment": attachment, "outputs": outputs}

def detached(id, kind, inp, state):
    return step(id, kind, inp, state, [])

slab = lambda: cut("cut", "stock", box(0.5, 4, 4))
CYL = math.pi * 0.2 ** 2 * 2
cases = {}

cases["cut-splits-box-into-two-pieces"] = dict(
    description="A through slab cut separates the stock into two lumps, ordered by centre of mass along x.",
    scene={"stock": stock, "steps": [slab()]}, cursor=None,
    expected={"root": piece("stock", None, 0, "consumed", 8.0, bb((-1, -1, -1), (1, 1, 1)), step("cut", "cut", "stock", "evaluated", [
        piece("cut#0", "cut", 0, "leaf", 3.0, bb((-1, -1, -1), (-0.25, 1, 1))),
        piece("cut#1", "cut", 1, "leaf", 3.0, bb((0.25, -1, -1), (1, 1, 1)))])),
        "leaves": ["cut#0", "cut#1"], "detached": []})

cases["cut-then-drill-and-attach-on-separate-pieces"] = dict(
    description="Cut splits the stock; a drill processes piece #1, an attach fuses a component on piece #0 and exposes it.",
    scene={"stock": stock, "steps": [slab(), drill("drill", "cut#1", 0.2, 4, (0.625, 0, 0)), attach("attach", "cut#0", box(0.4, 0.4, 0.4), (-0.625, 0, 1.1))]}, cursor=None,
    expected={"root": piece("stock", None, 0, "consumed", 8.0, None, step("cut", "cut", "stock", "evaluated", [
        piece("cut#0", "cut", 0, "consumed", 3.0, bb((-1, -1, -1), (-0.25, 1, 1)), step("attach", "attach", "cut#0", "evaluated", [
            piece("attach#0", "attach", 0, "leaf", 3.0 + 0.4 * 0.4 * 0.3, bb((-1, -1, -1), (-0.25, 1, 1.3)))],
            attachment={"id": "attach@component", "step": "attach", "volume": 0.064})),
        piece("cut#1", "cut", 1, "consumed", 3.0, None, step("drill", "drill", "cut#1", "evaluated", [
            piece("drill#0", "drill", 0, "leaf", 3.0 - CYL, bb((0.25, -1, -1), (1, 1, 1)))]))])),
        "leaves": ["attach#0", "drill#0"], "detached": []})

cases["disabled-step-passes-its-input-through"] = dict(
    description="A disabled step yields exactly one output #0 that is its input geometry; the next step consumes it.",
    scene={"stock": stock, "steps": [cut("cut", "stock", box(0.5, 4, 4), enabled=False), drill("drill", "cut#0", 0.25, 4, (0, 0, 0))]}, cursor=None,
    expected={"root": piece("stock", None, 0, "consumed", 8.0, None, step("cut", "cut", "stock", "disabled", [
        piece("cut#0", "cut", 0, "consumed", 8.0, bb((-1, -1, -1), (1, 1, 1)), step("drill", "drill", "cut#0", "evaluated", [
            piece("drill#0", "drill", 0, "leaf", 8.0 - math.pi * 0.25 ** 2 * 2)]))], enabled=False)),
        "leaves": ["drill#0"], "detached": []})

three = lambda: [slab(), drill("drill", "cut#1", 0.2, 4, (0.625, 0, 0)), attach("attach", "cut#0", box(0.4, 0.4, 0.4), (-0.625, 0, 1.1))]

cases["cursor-in-the-middle-leaves-later-steps-pending"] = dict(
    description="With the cursor after the drill the attach stays pending: its input piece is still a leaf, the step hangs below it and yields a pending placeholder piece.",
    scene={"stock": stock, "steps": three()}, cursor=2,
    expected={"root": piece("stock", None, 0, "consumed", 8.0, None, step("cut", "cut", "stock", "evaluated", [
        piece("cut#0", "cut", 0, "leaf", 3.0, None, step("attach", "attach", "cut#0", "pending", [
            piece("attach#0", "attach", 0, "pending", 0.0, bb((-1, -1, -1), (-0.25, 1, 1)))])),
        piece("cut#1", "cut", 1, "consumed", 3.0, None, step("drill", "drill", "cut#1", "evaluated", [
            piece("drill#0", "drill", 0, "leaf", 3.0 - CYL)]))])),
        "leaves": ["cut#0", "drill#0"], "detached": []})

cases["cursor-zero-nests-the-pending-chain-below-the-stock"] = dict(
    description="With the cursor at the stock every step is pending and nests below the piece it will consume; referenced outputs are pending placeholders; nothing is detached.",
    scene={"stock": stock, "steps": three()}, cursor=0,
    expected={"root": piece("stock", None, 0, "leaf", 8.0, None, step("cut", "cut", "stock", "pending", [
        piece("cut#0", "cut", 0, "pending", 0.0, bb((-1, -1, -1), (1, 1, 1)), step("attach", "attach", "cut#0", "pending", [
            piece("attach#0", "attach", 0, "pending", 0.0, bb((-1, -1, -1), (1, 1, 1)))])),
        piece("cut#1", "cut", 1, "pending", 0.0, bb((-1, -1, -1), (1, 1, 1)), step("drill", "drill", "cut#1", "pending", [
            piece("drill#0", "drill", 0, "pending", 0.0, bb((-1, -1, -1), (1, 1, 1)))]))])),
        "leaves": ["stock"], "detached": []})

cases["missing-input-detaches-the-step-and-its-successors"] = dict(
    description="A step whose input piece was never produced is detached as missingInput, and so is every step consuming its outputs.",
    scene={"stock": stock, "steps": [slab(), drill("drill", "cut#5", 0.2, 4, (0.625, 0, 0)), cut("later", "drill#0", box(0.1, 0.1, 0.1))]}, cursor=None,
    expected={"root": piece("stock", None, 0, "consumed", 8.0, None, step("cut", "cut", "stock", "evaluated", [
        piece("cut#0", "cut", 0, "leaf", 3.0), piece("cut#1", "cut", 1, "leaf", 3.0)])),
        "leaves": ["cut#0", "cut#1"], "detached": [detached("drill", "drill", "cut#5", "missingInput"), detached("later", "cut", "drill#0", "missingInput")]})

cases["cut-removing-nothing-separates-nothing"] = dict(
    description="A cut whose tool misses the stock yields exactly one output with the stock's volume.",
    scene={"stock": stock, "steps": [cut("cut", "stock", box(1, 1, 1), (10, 0, 0))]}, cursor=None,
    expected={"root": piece("stock", None, 0, "consumed", 8.0, None, step("cut", "cut", "stock", "evaluated", [
        piece("cut#0", "cut", 0, "leaf", 8.0, bb((-1, -1, -1), (1, 1, 1)))])),
        "leaves": ["cut#0"], "detached": []})

cases["fully-consuming-cut-yields-no-output"] = dict(
    description="A cut that removes the whole piece yields zero outputs; a step consuming the vanished piece is detached.",
    scene={"stock": stock, "steps": [cut("cut", "stock", box(4, 4, 4)), drill("drill", "cut#0", 0.2, 4, (0, 0, 0))]}, cursor=None,
    expected={"root": piece("stock", None, 0, "consumed", 8.0, None, step("cut", "cut", "stock", "evaluated", [])),
        "leaves": [], "detached": [detached("drill", "drill", "cut#0", "missingInput")]})

out.mkdir(parents=True, exist_ok=True)
for name, case in cases.items():
    case = {"name": name, **case, "volumeTolerance": 1e-6}
    (out / f"{name}.json").write_text(json.dumps(case, indent=2) + "\n", encoding="utf-8")
print(len(cases), "cases")

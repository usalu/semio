"""Prints the asset text of a bitmap, grid3d or wfc3d document in the framework's canonical layout (standard library only)."""

import base64

from dsl import number, text


def table(name, header, rows):
    return [f"{name} [{header}] {{", *["  " + row for row in rows], "}"]


def bitmap(d):
    pixels = base64.b64encode(bytes(d["pixels"])).decode()
    ground = "" if d["ground"] is None else f" ground={d['ground']}"
    head = (f"schema=s.wfc.bitmap seed={d['seed']} solver-heuristic=weighted-entropy solver-restart=never solver-max-attempts=1 "
            f"input-width={d['input_width']} input-height={d['input_height']} input-pixels={text(pixels)} output-width={d['width']} output-height={d['height']} "
            f"output-periodic={str(d['periodic']).lower()} pattern-size={d['n']} symmetry={d['symmetry']} periodic-input={str(d['periodic_input']).lower()}{ground}")
    lines = ["semio wfc.bitmap.dsl v1", head]
    lines += table("palette", "r:UINT g:UINT b:UINT a:UINT", [f"{r} {g} {b} 255" for r, g, b in d["palette"]])
    lines += table("pinned", "x:UINT y:UINT color:UINT", [f"{x} {y} {c}" for x, y, c in d.get("pinned", [])])
    lines += table("restricted", "x:UINT y:UINT color:UINT", [f"{x} {y} {c}" for x, y, c in d.get("restricted", [])])
    return "\n".join(lines) + "\n"


def array(values):
    return "[ " + "".join(v + " " for v in values) + "]"


def grid3d(d):
    sizes = lambda v: array([number(x) for x in v])
    lines = ["semio wfc.grid3d.dsl v1",
             f"schema=s.wfc.grid3d seed={d['seed']} width={d['width']} height={d['height']} depth={d['depth']} periodic-x={str(d['periodic'][0]).lower()} periodic-y={str(d['periodic'][1]).lower()} periodic-z={str(d['periodic'][2]).lower()} "
             f"cell-sizes-x={sizes(d['sizes_x'])} cell-sizes-y={sizes(d['sizes_y'])} cell-sizes-z={sizes(d['sizes_z'])}"]
    rows = []
    for t in d["tiles"]:
        r, g, b, a = t["color"]
        rows += [f"{t['id']} {text(t['label'])} {number(t['weight'])} {{",
                 f"  mesh mesh=positions={array([number(v) for v in t['positions']])} indices={array([str(i) for i in t['indices']])} color=r={r} g={g} b={b} a={a}",
                 "}"]
    lines += table("tiles", "id:TEXT label:TEXT weight:NUM media:BLOCK", rows)
    lines += table("rules", "id:TEXT tile-a-id:TEXT tile-b-id:TEXT direction:ENUM allowed:BOOL", [f"{i} {a} {b} {dr} {str(ok).lower()}" for i, a, b, dr, ok in d["rules"]])
    lines += table("pinned", "x:UINT y:UINT z:UINT tile-id:TEXT", [f"{x} {y} {z} {t}" for x, y, z, t in d["pinned"]])
    lines += table("masked", "x:UINT y:UINT z:UINT", [f"{x} {y} {z}" for x, y, z in d.get("masked", [])])
    if d.get("restricted"):
        lines += table("restricted", "x:UINT y:UINT z:UINT tile-ids:LIST", [f"{x} {y} {z} {array([text(n) for n in names])}" for x, y, z, names in d["restricted"]])
    return "\n".join(lines) + "\n"


def wfc3d(d):
    opt = lambda v: "_" if v is None else text(v)
    floating = lambda v: repr(float(v))
    lines = ["semio wfc.wfc3d.dsl v1", f"schema=s.wfc.wfc3d seed={d['seed']}"]
    lines += table("slots", "id:TEXT x:NUM y:NUM z:NUM width:NUM height:NUM depth:NUM pinned:TEXT restricted:LIST",
                   [" ".join([s["id"], *[number(s[k]) for k in ("x", "y", "z", "width", "height", "depth")], opt(s["pinned"]), array([text(n) for n in s["restricted"]]) if s["restricted"] else "_"]) for s in d["slots"]])
    lines += table("edges", "id:TEXT from-slot-id:TEXT to-slot-id:TEXT relation:TEXT", [f"{i} {a} {b} {r}" for i, a, b, r in d["edges"]])
    rows = []
    for t in d["tiles"]:
        r, g, b, a = t["color"]
        rows += [f"{t['id']} {text(t['label'])} {number(t['weight'])} {{",
                 f"  kind=\"mesh\" positions={array([floating(v) for v in t['positions']])} indices={array([str(i) for i in t['indices']])} color={{",
                 f"    r={r} g={g} b={b} a={a}",
                 "  }",
                 "}"]
    lines += table("tiles", "id:TEXT label:TEXT weight:NUM media:VAL", rows)
    lines += table("rules", "id:TEXT tile-a-id:TEXT tile-b-id:TEXT relation:TEXT allowed:BOOL", [f"{i} {a} {b} {opt(r)} {str(ok).lower()}" for i, a, b, r, ok in d["rules"]])
    return "\n".join(lines) + "\n"

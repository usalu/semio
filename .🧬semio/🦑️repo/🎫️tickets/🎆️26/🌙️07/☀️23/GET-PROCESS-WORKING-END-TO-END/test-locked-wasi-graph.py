"""🧪 Exercise the actual graph verifier using portable cases and SQLite's graph traversal."""

import json
from pathlib import Path
import runpy
import sqlite3

TICKET = Path(__file__).resolve().parent
EDITOR = "semio_s_artifact_process_process3d_editor"
INFERENCES = "semio_s_artifact_process_process3d_inferences"
ACCEPT = runpy.run_path(str(TICKET / "verify-locked-wasi-graph.py"))["validate"]


def graph_for(case):
    def unit(name, target, refs, kinds):
        return {"target": {"name": name, "kind": kinds}, "platform": target, "mode": "build", "dependencies": refs}

    return {"version": 1, "roots": [0], "units": [
        unit(case["component"], case["target"], [{"index": 1, "extern_crate_name": EDITOR}] if case["reachable"] else [], ["cdylib"]),
        unit(EDITOR, "wasm32-wasip2", [{"index": 2, "extern_crate_name": INFERENCES if case["alias"] else "other"}] if case["direct"] else [], ["lib"]),
        unit(INFERENCES, "wasm32-wasip2", [], ["lib"]),
    ]}


with sqlite3.connect(":memory:") as oracle:
    for case in json.loads((TICKET / "locked-wasi-graph-cases.json").read_text()):
        graph = graph_for(case)
        wanted = "semio_hub_process_component" if case["lane"] == "process" else "semio_s_plugin_process_robotic_component"
        expected = oracle.execute("""
            with recursive active(id) as (
                select json_extract(?1,'$.roots[0]')
                union select json_extract(dep.value,'$.index')
                from active, json_each(?1,'$.units['||active.id||'].dependencies') as dep
            ) select json_extract(?1,'$.units[0].target.name')=?2
              and json_extract(?1,'$.units[0].platform')='wasm32-wasip2'
              and (?2 != 'semio_hub_process_component' or
                (exists(select 1 from active where id=1) and
                json_extract(?1,'$.units[1].dependencies[0].extern_crate_name')=?3))
        """, (json.dumps(graph), wanted, INFERENCES)).fetchone()[0]
        ok = True
        try:
            ACCEPT(graph, case["lane"])
        except ValueError:
            ok = False
        assert ok is case["ok"] and ok is bool(expected), case["case"]
print("Seven exact WASI graph cases match the SQLite traversal")

"""🧭 Verify the locked WASI root and the Process Editor production dependency."""

import argparse
import json
from pathlib import Path


ROOTS = {"process": "semio_hub_process_component", "process-extension-robotic": "semio_s_plugin_process_robotic_component"}
ROOTS.update({f"process-extension-{name}": f"semio_s_plugin_process_{name}_component" for name in ("wood", "concrete", "metal")})
EDITOR = "semio_s_artifact_process_process3d_editor"
INFERENCES = "semio_s_artifact_process_process3d_inferences"


def is_wasi_unit(unit, name, kind):
    target = unit.get("target", {})
    return (unit.get("platform") == "wasm32-wasip2" and unit.get("mode") == "build"
            and target.get("name") == name and target.get("kind") == [kind])


def validate(graph, lane):
    units, roots = graph.get("units"), graph.get("roots")
    if graph.get("version") != 1 or not isinstance(units, list) or not isinstance(roots, list) or len(roots) != 1:
        raise ValueError("Expected a Cargo unit graph with one component root")
    pending = list(roots)
    reached = set()
    while pending:
        index = pending.pop()
        if type(index) is not int or not 0 <= index < len(units):
            raise ValueError("Invalid unit dependency index")
        if index in reached:
            continue
        reached.add(index)
        pending.extend(dependency["index"] for dependency in units[index]["dependencies"])
    if not is_wasi_unit(units[roots[0]], ROOTS[lane], "cdylib"):
        raise ValueError(f"Unit graph root does not match the {lane} WASI component")
    if lane == "process":
        editors = [units[index] for index in reached if is_wasi_unit(units[index], EDITOR, "lib")]
        if not editors or any(not any(edge["extern_crate_name"] == INFERENCES
                                      and is_wasi_unit(units[edge["index"]], INFERENCES, "lib")
                                      for edge in editor["dependencies"]) for editor in editors):
            raise ValueError("WASI Process Editor is missing its direct production inferences dependency")
    return len(reached)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("lane", choices=ROOTS)
    parser.add_argument("graph", type=Path)
    args = parser.parse_args()
    try:
        count = validate(json.loads(args.graph.read_text()), args.lane)
    except (ValueError, KeyError, TypeError, AttributeError) as error:
        parser.exit(1, f"Locked WASI graph rejected: {error}\n")
    print(f"Verified locked {args.lane} WASI graph with {count} reachable units")


if __name__ == "__main__":
    main()

"""🌊️ Second implementation of the second-wave rule features: compiles a persisted rule record into the engine's two-sided rule,
runs it with the independent engine oracle where that is installed and writes a forbidden group's condition. `--write` regenerates the derived fields."""
import copy
import importlib.util
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ENGINE = next(parent for parent in HERE.parents if (parent / "🔨️modules").is_dir()) / "🔨️modules/🕸️port-graph-rewriting/🧪️tests/🔮️oracle/🐍️.py"
FIXTURE = HERE / "🧫️fixtures/🔣️.json"

def engine():
    """🔮️ The engine oracle, or nothing where the libraries it needs are not installed."""
    if any(importlib.util.find_spec(name) is None for name in ("jsonschema", "networkx")):
        return None
    spec = importlib.util.spec_from_file_location("engine_oracle", ENGINE)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module

def projection(result, graph):
    """🔬️ What a case expects of a run: ids, kinds, ports, the `tier` property and the ends of the edges."""
    def node(item):
        out = {"id": item["id"], "kind": item.get("kind", ""), "ports": [{"id": port["id"], "kind": port.get("kind", "")} for port in item.get("ports", [])]}
        tier = item.get("properties", {}).get("tier")
        return out if tier is None else {**out, "tier": tier}
    edges = [{"kind": item.get("kind", ""), "source": item["source"], "target": item["target"]} for item in graph["edges"]]
    return {"outcome": result["outcome"]["kind"], "steps": result["steps"], "nodes": sorted((node(item) for item in graph["nodes"]), key=lambda item: item["id"]), "edges": sorted(edges, key=lambda item: json.dumps(item, sort_keys=True))}

def port(node, item, side):
    role = item.get("role") if node["role"] == "preserve" else None
    if role is not None and role == {"left": "create", "right": "delete"}.get(side):
        return None
    after = side == "right" and node["role"] == "preserve" and role is None
    matched = side != "right" and node["role"] != "create"
    out = {"id": item["id"], "any": matched and item.get("any", False), "free": matched and item.get("free", False)}
    kind = item.get("newKind", item.get("kind")) if after else item.get("kind")
    out.update({} if kind is None else {"kind": kind})
    out.update({} if "direction" not in item else {"direction": item["direction"]})
    return out

def kind_of(element, side):
    return element.get("newKind", element.get("kind")) if side == "right" and element["role"] == "preserve" else element.get("kind")

def pattern(rule, side, keeps):
    def typed(element, out):
        kind = kind_of(element, side)
        return out if kind is None else {**out, "kind": kind}
    nodes = [typed(node, {"var": node["var"], "ports": [kept for kept in (port(node, item, side) for item in node["ports"]) if kept], "ensure": node["ensure"] and node["role"] == "create"}) for node in rule["nodes"] if keeps(node)]
    edges = [typed(edge, {"var": edge["var"], "source": edge["source"], "target": edge["target"], "directed": edge["directed"], "ensure": edge["ensure"] and edge["role"] == "create"}) for edge in rule["edges"] if keeps(edge)]
    return {"nodes": nodes, "edges": edges}

def compile_record(rule, expressions):
    groups = sorted({item.get("group", "") for item in rule["nodes"] + rule["edges"] if item["role"] == "forbid"})
    conditions = {group["name"]: group.get("condition") for group in rule.get("groups", [])}
    forbidden = []
    for name in groups:
        entry = {"group": name, "pattern": pattern(rule, "forbidden", lambda item: item["role"] == "forbid" and item.get("group", "") == name)}
        if conditions.get(name):
            entry["condition"] = expressions[conditions[name]]
        forbidden.append(entry)
    compiled = {
        "left": pattern(rule, "left", lambda item: item["role"] in ("preserve", "delete")),
        "forbidden": forbidden,
        "right": pattern(rule, "right", lambda item: item["role"] in ("preserve", "create")),
        "assignments": [{"var": item["var"], "property": item["property"], "value": expressions[item["expression"]]} for item in rule["assignments"]],
        "strategy": rule["strategy"],
    }
    if rule.get("condition"):
        compiled["condition"] = expressions[rule["condition"]]
    return compiled

def edit_condition(rule, mutation):
    """🛑️ The rule after writing or clearing the condition of a forbidden group, or the refusal code."""
    name, text = mutation["group"], mutation.get("newCondition")
    groups = {group["name"]: group for group in rule.get("groups", [])}
    if groups.get(name, {}).get("condition") == text:
        return "mutation.no-op"
    if text is not None and not any(item["role"] == "forbid" and item.get("group", "") == name for item in rule["nodes"] + rule["edges"]):
        return "mutation.target-missing"
    groups.pop(name, None)
    if text is not None:
        groups[name] = {"name": name, "condition": text}
    after = {key: value for key, value in copy.deepcopy(rule).items() if key != "groups"}
    if groups:
        after["groups"] = [groups[key] for key in sorted(groups)]
    return after

def main(write):
    oracle, document, failed = engine(), json.loads(FIXTURE.read_text("utf-8")), []
    for case in document["cases"]:
        compiled = compile_record(case["rule"], document["expressions"])
        if write:
            case["compiled"] = compiled
        elif case["compiled"] != compiled:
            failed.append(case["name"])
        if oracle is not None:
            result = oracle.execute({"rule": compiled, "graph": case["graph"]})
            if projection(result, oracle.dump(result["graph"])) != case["expected"]:
                failed.append(case["name"] + " (run)")
    for case in document["mutations"]:
        outcome = edit_condition(case["rule"], case["mutation"])
        wanted = {"refused": outcome} if isinstance(outcome, str) else {"after": outcome}
        if write:
            case.pop("after", None), case.pop("refused", None)
            case.update(wanted)
        elif {key: case[key] for key in ("after", "refused") if key in case} != wanted:
            failed.append(case["name"])
    if write:
        FIXTURE.write_text(json.dumps(document, ensure_ascii=False, indent=2) + "\n", "utf-8")
    ran = "engine oracle ran" if oracle is not None else "engine oracle skipped: jsonschema or networkx is not installed"
    print(f"{len(document['cases'])} rules, {len(document['mutations'])} mutations, {ran}, {len(failed)} differ {failed}")
    return 1 if failed else 0

if __name__ == "__main__":
    sys.exit(main("--write" in sys.argv[1:]))

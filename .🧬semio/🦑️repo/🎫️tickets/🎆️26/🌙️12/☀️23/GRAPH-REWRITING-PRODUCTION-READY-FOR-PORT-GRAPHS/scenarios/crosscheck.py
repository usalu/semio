"""⚖️ Compares the rules the repository's Puzzle 2D oracle can express (literal values, delete dangling) with verify.py."""
import importlib.util

from examples import ROOT, document
from verify import load, run

spec = importlib.util.spec_from_file_location("oracle", ROOT / "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🔨️modules/♻️rewriting/🔮️oracles/🐍️.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)


def board(doc):
    handle = lambda end: doc["nodes"][end[0]]["handles"][end[1]]["id"]
    return {
        "nodes": [n | {"handles": [{"id": h["id"], "handleKind": h["kind"], "angle": h["angle"]} for h in n["handles"].values()]} for n in doc["nodes"].values()],
        "edges": [{"id": e["id"], "source": handle(e["source"]), "target": handle(e["target"])} for e in doc["edges"].values()],
        "meta": {"kindCompatibility": [{"source": a, "target": b} for a, b in doc["compatible"]]},
    }


def engine_form(rule):
    def side(roles, group=None):
        take = lambda items: [{k: v for k, v in x.items() if k not in ("role", "group", "ensure")} for x in items if x["role"] in roles and x.get("group") == group]
        return {"nodes": take(rule["nodes"]), "edges": take(rule["edges"])}

    groups = sorted({x["group"] for x in rule["nodes"] + rule["edges"] if x["role"] == "forbid"})
    return {"left": side(("preserve", "delete")), "right": side(("preserve", "create")), "forbidden": [side(("forbid",), g) for g in groups], "strategy": rule["strategy"]}


for name, source in (("01", "forest"), ("02", "forest"), ("06", "tower")):
    rule, start = load(name), document(source)
    mine, _ = run(rule, start)
    try:
        theirs = oracle.rewrite(board(start), engine_form(rule))
        theirs = f"{len(theirs['nodes'])}/{len(theirs['edges'])}"
        agree = mine["outcome"] == "converged" and mine["size"] == theirs
    except oracle.Refused as refusal:
        theirs = f"refused: {refusal}"
        agree = mine["outcome"] == theirs
    print(name, "agree" if agree else "DIFFER", "|", mine["outcome"], mine["size"], "|", theirs)

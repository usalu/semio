"""Hand-authored language-neutral vectors of the rule mutations: every expected state and diff is written out here, never computed by an implementation."""
import copy, json, os, shutil

ANY = "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🏅️standards/🔖️1/🪆️subsets/✳️any/"
ROOT = ANY + "🧪️tests/🧫️fixtures/🧬️mutations/"

def bits(x):
    import struct
    return {"bits": struct.pack(">d", x).hex()}

def text(v):
    return {"kind": "string", "value": v}

def number(v):
    return {"kind": "number", "value": bits(v)}

def port(i, direction):
    return {"id": i, "direction": direction}

def node(var, role, ports, kind="Piece", group=None, ensure=False):
    n = {"var": var, "kind": kind, "role": role}
    if group:
        n["group"] = group
    return {**n, "ensure": ensure, "ports": ports}

def edge(var, role, source, target, group=None, directed=True):
    e = {"var": var, "kind": "Connection", "role": role}
    if group:
        e["group"] = group
    return {**e, "ensure": False, "directed": directed, "source": {"node": source, "port": "out"}, "target": {"node": target, "port": "in"}}

A = node("a", "preserve", [port("out", "out")])
B = node("b", "delete", [port("in", "in")])
N = node("n", "create", [port("in", "in")], ensure=True)
X = node("x", "forbid", [port("in", "in")], kind="Cap", group="g")
E = edge("e", "delete", "a", "b")
F = edge("f", "create", "a", "n")
H = edge("h", "forbid", "a", "x", group="g")
A_LABEL = {"var": "a", "property": "label", "expression": "$label"}
N_LABEL = {"var": "n", "property": "label", "expression": "\"leaf\""}
LABEL = {"name": "label", "kind": "string", "default": text("core")}
STRATEGY = {"mode": "once", "dangling": "delete", "injective": True, "limits": {"steps": 1000, "elements": 16384, "matches": 4096}}

BEFORE = {
    "workingGraph": {"schema": "trinity.graph", "name": "port-pair", "manifestId": "nakagin", "camera": {"x": bits(0), "y": bits(0), "zoom": bits(1)},
                     "content": {"childId": "rewriting-capsule-empty", "target": {"artifactId": "rewriting-capsule-empty", "dialect": {"artifactKind": "s.stdio.semio", "standard": "v1", "subset": "graph"}}}, "query": ""},
    "rule": {"nodes": [A, B, N, X], "edges": [E, F, H], "condition": "a.name = \"core\"", "assignments": [A_LABEL, N_LABEL], "parameters": [LABEL], "strategy": STRATEGY},
    "parameterBindings": {"label": text("core")},
    "ruleLayout": {"a": {"x": bits(0), "y": bits(0)}, "b": {"x": bits(220), "y": bits(0)}},
}
BEFORE["parameterBindings"].update({"caption": text("Capsule"), "repeat": number(4)})

def put(value):
    return {"precondition": "any", "operation": {"kind": "set", "value": value}}

DROP = {"precondition": "present", "operation": {"kind": "remove"}}

def delta(**entries):
    return {"entries": entries}

def keyed(entries):
    return {"entries": dict(sorted(entries.items()))}

def diff(rule=None, layout=None):
    return {"workingGraph": None, "rule": rule, "parameterBindings": None, "ruleLayout": layout}

def after(**rule):
    state = copy.deepcopy(BEFORE)
    state["rule"].update(rule)
    return state

CASES = []
def case(directory, name, mutation, state, patch, layout=None):
    if layout is not None:
        state["ruleLayout"] = layout[0]
    CASES.append((directory, name, mutation, state, diff(patch, layout[1] if layout else None)))

M_NODE = node("m", "create", [], kind="Cap")
case("🟢️create-rule-node", "➕️adds", {"mutation": "createRuleNode", "node": M_NODE}, after(nodes=[A, B, M_NODE, N, X]), {"nodes": delta(m=put(M_NODE))})
A_CORE = node("a", "preserve", [port("out", "out")], kind="Core")
case("🔵️change-rule-node", "🔧️retypes", {"mutation": "changeRuleNode", "node": A_CORE}, after(nodes=[A_CORE, B, N, X]), {"nodes": delta(a=put(A_CORE))})
case("🔴️delete-rule-node", "✂️cascades", {"mutation": "deleteRuleNode", "var": "b"}, after(nodes=[A, N, X], edges=[F, H]), {"nodes": delta(b=DROP), "edges": delta(e=DROP)},
     layout=({"a": BEFORE["ruleLayout"]["a"]}, delta(b=DROP)))
G = edge("g", "create", "a", "n", directed=False)
case("🔗️create-rule-edge", "➕️joins", {"mutation": "createRuleEdge", "edge": G}, after(edges=[E, F, G, H]), {"edges": delta(g=put(G))})
E_EITHER = edge("e", "delete", "a", "b", directed=False)
case("🪢️change-rule-edge", "↔️undirects", {"mutation": "changeRuleEdge", "edge": E_EITHER}, after(edges=[E_EITHER, F, H]), {"edges": delta(e=put(E_EITHER))})
case("✂️delete-rule-edge", "✂️cuts", {"mutation": "deleteRuleEdge", "var": "f"}, after(edges=[E, H]), {"edges": delta(f=DROP)})
Z = {**A, "var": "z"}
EZ, FZ, HZ = (edge("e", "delete", "z", "b"), edge("f", "create", "z", "n"), edge("h", "forbid", "z", "x", group="g"))
Z_LABEL = {**A_LABEL, "var": "z"}
case("🏷️rename-rule-variable", "🔁️renames", {"mutation": "renameRuleVariable", "from": "a", "to": "z"},
     after(nodes=[B, N, X, Z], edges=[EZ, FZ, HZ], condition="z.name = \"core\"", assignments=[N_LABEL, Z_LABEL]),
     {"nodes": keyed({"a": DROP, "z": put(Z)}), "edges": keyed({"e": put(EZ), "f": put(FZ), "h": put(HZ)}), "condition": "z.name = \"core\"", "assignments": keyed({"a.label": DROP, "z.label": put(Z_LABEL)})},
     layout=({"b": BEFORE["ruleLayout"]["b"], "z": BEFORE["ruleLayout"]["a"]}, keyed({"a": DROP, "z": put(BEFORE["ruleLayout"]["a"])})))
CONDITION = "a.name != \"spare\" and b.name = $label"
case("❓️edit-condition", "✏️narrows", {"mutation": "editCondition", "newCondition": CONDITION}, after(condition=CONDITION), {"condition": CONDITION})
RANK = {"var": "a", "property": "rank", "expression": "1"}
case("📝️set-assignment", "➕️ranks", {"mutation": "setAssignment", "assignment": RANK}, after(assignments=[A_LABEL, RANK, N_LABEL]), {"assignments": delta(**{"a.rank": put(RANK)})})
case("🧽️remove-assignment", "➖️unlabels", {"mutation": "removeAssignment", "var": "n", "property": "label"}, after(assignments=[A_LABEL]), {"assignments": delta(**{"n.label": DROP})})
COUNT = {"name": "count", "kind": "number", "default": number(2)}
case("🎛️set-parameter-spec", "➕️declares", {"mutation": "setParameterSpec", "parameter": COUNT}, after(parameters=[COUNT, LABEL]), {"parameters": delta(count=put(COUNT))})
case("🗜️remove-parameter-spec", "➖️retires", {"mutation": "removeParameterSpec", "name": "label"}, after(parameters=[]), {"parameters": delta(label=DROP)})
EXHAUSTIVE = {"mode": "exhaustive", "dangling": "refuse", "injective": False, "limits": {"steps": 8, "elements": 64, "matches": 16}}
case("♟️change-strategy", "🔁️exhausts", {"mutation": "changeStrategy", "newStrategy": EXHAUSTIVE}, after(strategy=EXHAUSTIVE), {"strategy": EXHAUSTIVE})

def point(x, y):
    return {"x": bits(x), "y": bits(y)}

def bound(directory, name, mutation, state, bindings=None, layout=None):
    CASES.append((directory, name, mutation, state, {"workingGraph": None, "rule": None, "parameterBindings": bindings, "ruleLayout": layout}))

def with_bindings(change):
    state = copy.deepcopy(BEFORE)
    change(state["parameterBindings"])
    return state

def with_layout(**points):
    state = copy.deepcopy(BEFORE)
    state["ruleLayout"] = {key: value for key, value in {**state["ruleLayout"], **points}.items() if value is not None}
    return state

bound("🔧️change-parameter-binding", "🏷️retitles", {"mutation": "changeParameterBinding", "key": "caption", "newValue": text("Capsule Tower")},
      with_bindings(lambda b: b.update(caption=text("Capsule Tower"))), bindings=delta(caption=put(text("Capsule Tower"))))
bound("🧹️remove-parameter-binding", "✂️drops", {"mutation": "removeParameterBinding", "key": "repeat"}, with_bindings(lambda b: b.pop("repeat")), bindings=delta(repeat=DROP))
bound("📐️change-rule-layout-point", "📍️nudges", {"mutation": "changeRuleLayoutPoint", "key": "b", "newPoint": point(240, 16.5)}, with_layout(b=point(240, 16.5)), layout=delta(b=put(point(240, 16.5))))
bound("🗑️remove-rule-layout-point", "📐️clears", {"mutation": "removeRuleLayoutPoint", "key": "b"}, with_layout(b=None), layout=delta(b=DROP))
bound("🫳️drag-rule-nodes", "🫳️moves", {"mutation": "dragRuleNodes", "targets": ["a", "n"], "dx": bits(20), "dy": bits(40)},
      with_layout(a=point(20, 40), n=point(460, 40)), layout=delta(a=put(point(20, 40)), n=put(point(460, 40))))
bound("📍️set-rule-layout-points", "📍️places", {"mutation": "setRuleLayoutPoints", "points": [{"key": "n", "x": bits(40), "y": bits(300)}], "cleared": ["a"]},
      with_layout(a=None, n=point(40, 300)), layout=delta(a=DROP, n=put(point(40, 300))))

def graph_node(name):
    zero = {"x": bits(0), "y": bits(0)}
    return {"id": {"value": name}, "kind": "Piece", "label": name, "position": zero, "width": bits(0), "height": bits(0),
            "ports": [{"name": "out", "kind": "out", "category": "Signal", "properties": []}, {"name": "in", "kind": "in", "category": "Input", "properties": []}], "properties": []}

SWAPPED = copy.deepcopy(BEFORE["workingGraph"])
SWAPPED["content"] = {"childId": "rewriting-capsule-shaft-c", "target": {"artifactId": "rewriting-capsule-shaft-c", "dialect": {"artifactKind": "s.stdio.semio", "standard": "v1", "subset": "graph"}}}
swapped = copy.deepcopy(BEFORE)
swapped["workingGraph"] = SWAPPED
CASES.append(("🖼️edit-working-graph", "🕸️swaps", {"mutation": "editWorkingGraph", "newWorkingGraph": SWAPPED}, swapped,
              {"workingGraph": {"schema": None, "name": None, "manifestId": None, "camera": None, "content": SWAPPED["content"], "query": None}, "rule": None, "parameterBindings": None, "ruleLayout": None}))
CHILDREN = {"🖼️edit-working-graph": {"schema": "stdio.semio.graph", "nodes": [graph_node("shaft"), graph_node("c")], "edges": []}}

def refusal(name, mutation, status, code):
    return {"name": name, "mutation": mutation, "status": status, "code": code}

REFUSALS = [
    refusal("a second node of one variable", {"mutation": "createRuleNode", "node": A}, "rejected", "mutation.duplicate-id"),
    refusal("an edge variable reused by a node", {"mutation": "createRuleNode", "node": node("e", "create", [])}, "rejected", "mutation.duplicate-id"),
    refusal("a variable that is no identifier", {"mutation": "createRuleNode", "node": node("a.b", "create", [])}, "rejected", "mutation.invariant"),
    refusal("two ports of one id", {"mutation": "createRuleNode", "node": node("m", "create", [port("in", "in"), port("in", "out")])}, "rejected", "mutation.invariant"),
    refusal("a change of a missing node", {"mutation": "changeRuleNode", "node": node("ghost", "create", [])}, "rejected", "mutation.target-missing"),
    refusal("an unchanged node", {"mutation": "changeRuleNode", "node": A}, "no-op", "mutation.no-op"),
    refusal("a role that contradicts a preserved end", {"mutation": "changeRuleNode", "node": node("a", "delete", [port("out", "out")])}, "rejected", "mutation.invariant"),
    refusal("a port an edge still uses", {"mutation": "changeRuleNode", "node": node("a", "preserve", [])}, "rejected", "mutation.target-referenced"),
    refusal("a removal of an absent node", {"mutation": "deleteRuleNode", "var": "ghost"}, "no-op", "mutation.no-op"),
    refusal("an edge without one end", {"mutation": "createRuleEdge", "edge": edge("g", "create", "a", "ghost")}, "rejected", "mutation.target-missing"),
    refusal("an edge at a port its node lacks", {"mutation": "createRuleEdge", "edge": {**edge("g", "create", "a", "n"), "source": {"node": "a", "port": "side"}}}, "rejected", "mutation.target-missing"),
    refusal("a preserved edge at a deleted end", {"mutation": "createRuleEdge", "edge": edge("g", "preserve", "a", "b")}, "rejected", "mutation.invariant"),
    refusal("a created edge at a deleted end", {"mutation": "createRuleEdge", "edge": edge("g", "create", "a", "b")}, "rejected", "mutation.invariant"),
    refusal("a forbidden edge into another group", {"mutation": "createRuleEdge", "edge": edge("g", "forbid", "a", "x", group="other")}, "rejected", "mutation.invariant"),
    refusal("a change of a missing edge", {"mutation": "changeRuleEdge", "edge": edge("ghost", "create", "a", "n")}, "rejected", "mutation.target-missing"),
    refusal("a removal of an absent edge", {"mutation": "deleteRuleEdge", "var": "ghost"}, "no-op", "mutation.no-op"),
    refusal("a rename onto a declared variable", {"mutation": "renameRuleVariable", "from": "a", "to": "b"}, "rejected", "mutation.duplicate-id"),
    refusal("a rename of an undeclared variable", {"mutation": "renameRuleVariable", "from": "ghost", "to": "z"}, "rejected", "mutation.target-missing"),
    refusal("a rename to a keyword", {"mutation": "renameRuleVariable", "from": "a", "to": "and"}, "rejected", "mutation.invariant"),
    refusal("the condition already written", {"mutation": "editCondition", "newCondition": "a.name = \"core\""}, "no-op", "mutation.no-op"),
    refusal("an assignment to an undeclared variable", {"mutation": "setAssignment", "assignment": {"var": "ghost", "property": "label", "expression": "1"}}, "rejected", "mutation.target-missing"),
    refusal("an assignment to no property", {"mutation": "setAssignment", "assignment": {"var": "a", "property": "", "expression": "1"}}, "rejected", "mutation.invariant"),
    refusal("a removal of an absent assignment", {"mutation": "removeAssignment", "var": "a", "property": "ghost"}, "no-op", "mutation.no-op"),
    refusal("a parameter that is no identifier", {"mutation": "setParameterSpec", "parameter": {"name": "two words", "kind": "string", "default": text("")}}, "rejected", "mutation.invariant"),
    refusal("a removal of an absent parameter", {"mutation": "removeParameterSpec", "name": "ghost"}, "no-op", "mutation.no-op"),
    refusal("a limit of zero", {"mutation": "changeStrategy", "newStrategy": {**STRATEGY, "limits": {"steps": 0, "elements": 1, "matches": 1}}}, "rejected", "mutation.invariant"),
]

# Pairs of edits of different elements: either order reaches the same document.
COMMUTING = [[CASES[i][2], CASES[j][2]] for i, j in [(0, 1), (0, 2), (1, 5), (2, 5), (0, 3), (3, 4), (5, 7), (7, 8), (8, 9), (10, 12), (11, 12), (2, 9)]]

def dump(path, value):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(json.dumps(value, ensure_ascii=False, indent=2) + "\n")

if __name__ == "__main__":
    for old in ("👈️edit-lhs", "👉️edit-rhs"):
        shutil.rmtree(ROOT + old, ignore_errors=True)
    child = {"schema": "stdio.semio.graph", "nodes": [], "edges": []}
    for directory, name, mutation, state, patch in CASES:
        base = f"{ROOT}{directory}/{name}/"
        for side, value in (("⬅️before", BEFORE), ("➡️after", state)):
            dump(base + f"📸️snapshot/{side}/🔣️.json", value)
            dump(base + f"📸️snapshot/{side}/🪆️child/🔣️.json", CHILDREN.get(directory, child) if side == "➡️after" else child)
        dump(base + "🦠️mutation/🔣️.json", mutation)
        dump(base + "🔺️diff/🔣️.json", patch)
        dump(base + "🎯️outcome/🔣️.json", {"status": "applied"})
    dump(ROOT + "🚫️refusals/🔣️.json", {"before": BEFORE, "cases": REFUSALS})
    dump(ROOT + "🔀️commuting/🔣️.json", {"before": BEFORE, "pairs": COMMUTING})

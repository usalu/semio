"""Writes the hand-made documents and rules of the Puzzle 2D rewriting cases; the oracle records their expectations."""
import json, sys
M = sys.argv[1]
def h(i, k, a): return {"id": i, "handleKind": k, "angle": a, "radius": 3}
def node(i, kind, x, y, **more):
    return {"id": i, "nodeKind": kind, "x": x, "y": y, "radius": 20, "text": i, "anchor": "fixed", "handles": [h(f"{i}:in", "socket", 3.14), h(f"{i}:out", "plug", 0)]} | more
def doc(nodes, edges=()):
    return {"schema": "board.ports.directed.v1", "camera": {"x": 5, "y": 6, "zoom": 2}, "nodes": nodes, "edges": list(edges),
            "targetRegions": [{"id": "region", "x": 1, "y": 2, "width": 3, "height": 4, "locked": True}],
            "meta": {"manifestId": "plumbing", "kindCompatibility": [{"source": "plug", "target": "socket", "bidirectional": False, "important": False, "specificity": "handle"}]}}
def edge(i, s, t): return {"id": i, "source": s, "target": t, "gap": 2, "turn": 0.5, "sourceTip": "arrow"}
documents = {
    "linked": doc([node("a", "Source", 0, 0), node("b", "Sink", 200, 0), node("k", "Body", 0, 300, visible=False)], [edge("ab", "a:out", "b:in")]),
    "free": doc([node("a", "Source", 0, 0), node("b", "Sink", 200, 0), node("k", "Body", 0, 300)]),
    "crowded": doc([node("a", "Source", 0, 0), node("blocker", "Sink", 80, 80), node("k", "Body", 0, 300)]),
    "locked": doc([node("a", "Source", 0, 0), node("b", "Sink", 200, 0, locked=True)], [edge("ab", "a:out", "b:in")]),
    "ambiguous": doc([node("a", "Source", 0, 0) | {"handles": [h("shared", "plug", 0)]}, node("b", "Sink", 200, 0) | {"handles": [h("shared", "socket", 0)]}]),
}
def end(n, p=None): return {"node": n} | ({"port": p} if p else {})
def n(var, kind=None, *ports): return {"var": var} | ({"kind": kind} if kind else {}) | ({"ports": [{"id": p} for p in ports]} if ports else {})
def e(var, s, t): return {"var": var, "source": s, "target": t}
def g(nodes, edges=()): return {"nodes": nodes, "edges": list(edges)}
def rule(left, right, mode="once", limits=None, **more):
    return {"left": left, "right": right, "strategy": {"mode": mode} | ({"limits": limits} if limits else {})} | more
create = rule(g([n("a", "Source", "out")]), g([n("a", "Source", "out"), n("m", "Body", "in")], [e("f", end("a", "out"), end("m", "in"))]))
def connect(s, t):
    return rule(g([n("a", "Source", s), n("b", "Sink", t)]), g([n("a"), n("b")], [e("f", end("a", s), end("b", t))]), forbidden=[{"group": "linked", "pattern": g([], [e("g", end("a", s), end("b", t))])}])
def set_to(var, key, value): return {"var": var, "property": key, "value": {"literal": value}}
change = rule(g([n("a", "Source"), n("b", "Sink")], [e("f", end("a", "out"), end("b", "in"))]), g([n("a"), n("b")], [e("f", end("a", "out"), end("b", "in"))]),
              assignments=[set_to("a", "name", "Pump"), set_to("a", "radius", 30), set_to("b", "x", 250), set_to("f", "gap", 7)])
delete = rule(g([n("b", "Sink")]), g([]))
grow = (g([n("a", "Body")]), g([n("a", "Body"), n("m", "Body")]), "exhaustive")
forest = "Hexagonal Cut Concrete Forest Left"
cases = [
    ("create-connected-node", "free", create),
    ("create-beside-an-occupied-spot", "crowded", create),
    ("delete-node-with-incident-edge", "linked", delete),
    ("connect-free-handles", "free", connect("out", "in")),
    ("change-properties", "linked", change),
    ("locked-node-is-refused", "locked", delete),
    ("incompatible-handles-are-refused", "free", connect("in", "out")),
    ("ambiguous-handle-is-refused", "ambiguous", delete),
    ("growth-stops-at-the-step-limit", "free", rule(*grow, limits={"steps": 3})),
    ("growth-stops-at-the-size-limit", "free", rule(*grow, limits={"steps": 100, "elements": 6})),
    ("forest-grows-a-connected-seed", "concrete-forest", rule(g([n("s", forest, "v0")]), g([n("s", forest, "v0"), n("m", forest, "v0")], [e("f", end("s", "v0"), end("m", "v0"))]))),
    ("tower-retypes-capsules", "nakagin-capsule-tower", rule(g([n("c", "Capsule J")]), g([n("c", "Capsule L")]), "all")),
    ("tower-removes-capsules", "nakagin-capsule-tower", rule(g([n("c", "Capsule P")]), g([]), "exhaustive")),
]
payload = {"documents": documents, "cases": [{"name": name, "document": document, "rule": body} for name, document, body in cases]}
open(M + "/🧫️fixtures/🧪️cases.json", "w").write(json.dumps(payload, ensure_ascii=False, indent=1) + "\n")

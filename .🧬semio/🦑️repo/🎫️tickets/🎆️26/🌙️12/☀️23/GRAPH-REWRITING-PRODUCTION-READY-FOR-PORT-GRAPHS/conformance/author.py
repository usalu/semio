#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = ["networkx==3.6.1"]
# ///
"""✍️ Source of `cases/*.json`: inputs and hand derivations here, every `expect` from `oracle.py`.

Each case also states hand-derived claims; a claim that the oracle does not reproduce aborts the run.
"""
import sys

sys.dont_write_bytecode = True
import oracle


def port(key, kind="p", direction="undirected"):
    return {"id": key, "kind": kind, "direction": direction, "properties": {}}


def node(key, kind="N", ports=(), at=(0, 0), label="", **properties):
    return {"id": key, "kind": kind, "name": label, "x": at[0], "y": at[1], "width": 0, "height": 0, "ports": list(ports), "properties": properties}


def end(spec):
    name, _, at = spec.partition(".")
    return {"node": name, "port": at} if at else {"node": name}


def edge(key, source, target, kind="E", **properties):
    return {"id": key, "kind": kind, "source": end(source), "target": end(target), "properties": properties}


def graph(nodes=(), edges=()):
    return {"nodes": list(nodes), "edges": list(edges)}


def pn(var, kind=None, ports=(), ensure=False):
    return {"var": var, **({"kind": kind} if kind else {}), "ports": list(ports), "ensure": ensure}


def pp(key, kind=None, direction=None):
    return {"id": key, **({"kind": kind} if kind else {}), **({"direction": direction} if direction else {})}


def pe(var, source, target, kind="E", directed=True, ensure=False):
    return {"var": var, **({"kind": kind} if kind else {}), "source": end(source), "target": end(target), "directed": directed, "ensure": ensure}


def side(*items):
    return {"nodes": [x for x in items if "source" not in x], "edges": [x for x in items if "source" in x]}


def rule(left=None, right=None, forbidden=(), condition=None, assignments=(), mode="once", dangling="delete", injective=True, steps=1000, elements=16384, matches=4096):
    left = left or side()
    written = [{"var": var, "property": name, "value": oracle.parse(source), "text": source} for var, name, source in assignments]
    return {"left": left, "forbidden": [{"group": f"g{n}", "pattern": group} for n, group in enumerate(forbidden)],
            **({"condition": oracle.parse(condition), "conditionText": condition} if condition else {}), "right": left if right is None else right,
            "assignments": written, "strategy": {"mode": mode, "dangling": dangling, "injective": injective, "limits": {"steps": steps, "elements": elements, "matches": matches}}}


BUILT = {}


def case(name, hand, host, law, claim, bindings=None, ambiguities=(), **extra):
    assert name not in BUILT, name
    BUILT[name] = ({"name": name, "hand": hand, "ambiguities": list(ambiguities), "graph": host, "rule": law, "bindings": bindings or {}, **extra}, claim)


def build():
    two = graph([node("a", ports=[port("o", "data", "out")]), node("b", ports=[port("i", "data", "in")]), node("c")])
    case("ports-named", "Only a has a port called o, so one match.", two, rule(side(pn("x", ports=[pp("o")]))), {"matches": 1})
    mixed = graph([node("a", ports=[port("o", "data", "out")]), node("b", ports=[port("o", "flow", "out")]), node("c", ports=[port("o", "data", "in")])])
    case("ports-kind", "Port o of kind data: a and c.", mixed, rule(side(pn("x", ports=[pp("o", "data")]))), {"matches": 2})
    case("ports-direction", "Port o with direction out: a and b.", mixed, rule(side(pn("x", ports=[pp("o", direction="out")]))), {"matches": 2})
    case("ports-kind-and-direction", "data and out: a only.", mixed, rule(side(pn("x", ports=[pp("o", "data", "out")]))), {"matches": 1})
    ported = graph([node("a", ports=[port("l"), port("r")]), node("b", ports=[port("i")])], [edge("e1", "a.l", "b.i"), edge("e2", "a.r", "b.i"), edge("e3", "a", "b")])
    case("endpoint-port-named", "Only e1 leaves port l; deleting it leaves e2 and e3.", ported,
         rule(side(pn("x", ports=[pp("l")]), pn("y", ports=[pp("i")]), pe("f", "x.l", "y.i")), side(pn("x", ports=[pp("l")]), pn("y", ports=[pp("i")]))), {"matches": 1, "edges": 2})
    case("endpoint-port-absent", "An endpoint without a port accepts e1, e2 and e3.", ported, rule(side(pn("x"), pn("y"), pe("f", "x", "y"))), {"matches": 3})

    arrow = graph([node("a"), node("b")], [edge("e", "a", "b")])
    case("edge-directed", "x->y fits only x=a, y=b.", arrow, rule(side(pn("x"), pn("y"), pe("f", "x", "y"))), {"matches": 1})
    case("edge-either", "Undirected pattern fits a,b and b,a.", arrow, rule(side(pn("x"), pn("y"), pe("f", "x", "y", directed=False))), {"matches": 2})
    case("edge-either-preserves-orientation", "Marking via a flipped either-match must not turn e round.", arrow,
         rule(side(pn("x"), pn("y"), pe("f", "x", "y", directed=False)), assignments=[("f", "seen", "true")]), {"matches": 2, "edges": 1, "steps": 1})
    case("edge-kind", "Only the E edge matches kind E.", graph([node("a"), node("b")], [edge("e1", "a", "b"), edge("e2", "a", "b", "F")]),
         rule(side(pn("x"), pn("y"), pe("f", "x", "y"))), {"matches": 1})

    parallel = graph([node("a"), node("b")], [edge("e1", "a", "b"), edge("e2", "a", "b")])
    case("parallel-one-pattern-edge", "(a,b,e1) is first, so e1 goes and e2 stays.", parallel,
         rule(side(pn("x"), pn("y"), pe("f", "x", "y")), side(pn("x"), pn("y"))), {"matches": 2, "edges": 1})
    case("parallel-two-pattern-edges", "f,g take e1,e2 in 2 ways.", parallel, rule(side(pn("x"), pn("y"), pe("f", "x", "y"), pe("g", "x", "y"))), {"matches": 2})
    case("parallel-non-injective", "f and g may share an edge: 2x2.", parallel, rule(side(pn("x"), pn("y"), pe("f", "x", "y"), pe("g", "x", "y")), injective=False), {"matches": 4})

    loop = graph([node("a"), node("b")], [edge("s", "a", "a"), edge("e", "a", "b")])
    case("self-loop", "Pattern x->x fits only the loop s.", loop, rule(side(pn("x"), pe("f", "x", "x")), side(pn("x"))), {"matches": 1, "edges": 1})
    case("self-loop-either-once", "Both orientations of a loop give the same mapping: one match.", loop, rule(side(pn("x"), pe("f", "x", "x", directed=False))), {"matches": 1})
    case("self-loop-injective-two-vars", "x!=y, so the loop cannot host x->y; only e does.", loop, rule(side(pn("x"), pn("y"), pe("f", "x", "y"))), {"matches": 1})
    case("self-loop-non-injective", "x=y=a on s, plus x=a,y=b on e.", loop, rule(side(pn("x"), pn("y"), pe("f", "x", "y")), injective=False), {"matches": 2})
    case("self-loop-dangling", "Deleting a takes s and e with it.", loop, rule(side(pn("x"), pe("f", "x", "x")), side()), {"nodes": 1, "edges": 0})

    three = graph([node("a"), node("b"), node("c")])
    pair = side(pn("x"), pn("y"))
    case("disconnected-injective", "Ordered pairs of distinct nodes: 3*2.", three, rule(pair), {"matches": 6})
    case("disconnected-non-injective", "All ordered pairs: 3*3.", three, rule(pair, injective=False), {"matches": 9})
    islands = graph([node("a", "A"), node("b", "B"), node("c", "A"), node("d", "B")], [edge("e1", "a", "b"), edge("e2", "c", "d")])
    case("disconnected-two-edges", "Two A->B components chosen for f and g: 2 ordered ways.", islands,
         rule(side(pn("x", "A"), pn("y", "B"), pn("u", "A"), pn("v", "B"), pe("f", "x", "y"), pe("g", "u", "v"))), {"matches": 2})

    ring = graph([node("a"), node("b"), node("c")], [edge("e1", "a", "b"), edge("e2", "b", "c"), edge("e3", "c", "a")])
    triangle = lambda directed: side(pn("x"), pn("y"), pn("z"), pe("f", "x", "y", directed=directed), pe("g", "y", "z", directed=directed), pe("h", "z", "x", directed=directed))
    case("symmetric-directed-triangle", "3 rotations.", ring, rule(triangle(True)), {"matches": 3})
    case("symmetric-either-triangle", "3 rotations and 3 reflections.", ring, rule(triangle(False)), {"matches": 6})
    case("symmetric-all-mode", "All 6 embeddings overlap, so one step of one match adds one mark.", ring,
         rule(triangle(False), side(*triangle(False)["nodes"], *triangle(False)["edges"], pn("m", "M")), mode="all"), {"matches": 6, "nodes": 4})

    chain = graph([node("a"), node("b"), node("c")], [edge("e1", "a", "b")])
    one = side(pn("x"))
    no_out = side(pn("x"), pn("w"), pe("n", "x", "w"))
    no_in = side(pn("x"), pn("w"), pe("m", "w", "x"))
    case("forbidden-one", "a has an out edge; b and c match.", chain, rule(one, forbidden=[no_out]), {"matches": 2})
    case("forbidden-two-groups", "No out edge and no in edge: only c.", chain, rule(one, forbidden=[no_out, no_in]), {"matches": 1})
    case("forbidden-single-group-conjunction", "One group needing both in and out edges blocks nobody here.", chain,
         rule(one, forbidden=[side(pn("x"), pn("w"), pn("v"), pe("n", "x", "w"), pe("m", "v", "x"))]), {"matches": 3})
    path = graph([node("a"), node("b"), node("c"), node("d")], [edge("e1", "a", "b"), edge("e2", "b", "c")])
    case("forbidden-path", "Only a starts a path of length 2.", path,
         rule(one, forbidden=[side(pn("x"), pn("w"), pn("v"), pe("n", "x", "w"), pe("m", "w", "v"))]), {"matches": 3})
    case("forbidden-shared-kind", "The group restates x with kind A, so only B matches.", graph([node("a", "A"), node("b", "B")]),
         rule(one, forbidden=[side(pn("x", "A"))]), {"matches": 1})
    case("forbidden-injective-witness", "Witness w must differ from x, so a loop does not count.", graph([node("a")], [edge("s", "a", "a")]),
         rule(one, forbidden=[no_out]), {"matches": 1})

    weights = graph([node("a", w=1), node("b", w=5), node("c", w=9)])
    case("condition-parameter", "w > 4 keeps b and c.", weights, rule(one, condition="x.w > $limit"), {"matches": 2}, bindings={"limit": 4})
    case("condition-two-parameters", "lo <= w and w < hi: b only.", weights,
         rule(one, condition="$lo <= x.w and x.w < $hi"), {"matches": 1}, bindings={"lo": 2, "hi": 9})
    case("condition-two-elements", "x.w + y.w == 10 and not x.w > y.w: (a,c).", weights,
         rule(pair, condition="x.w + y.w = 10 and not x.w > y.w"), {"matches": 1})

    both = graph([node("a", "A", v=1), node("b", "B", v=2)], [edge("e", "a", "b", v=7)])
    ab = side(pn("x", "A"), pn("y", "B"), pe("f", "x", "y"))
    case("properties-swap", "Both assignments read the old graph: a.v=2, b.v=1.", both,
         rule(ab, assignments=[("x", "v", "y.v"), ("y", "v", "x.v")]), {"values": {"a": 2, "b": 1}})
    case("properties-read-deleted", "Edge value 7 moves to a while e is deleted.", both,
         rule(ab, side(pn("x", "A"), pn("y", "B")), assignments=[("x", "v", "f.v")]), {"edges": 0, "values": {"a": 7}})
    case("properties-on-created", "New node gets a.v + k = 11.", both,
         rule(ab, side(*ab["nodes"], *ab["edges"], pn("z", "Z")), assignments=[("z", "v", "x.v + $k")]), {"nodes": 3}, bindings={"k": 10})
    case("preserved-kind-change", "a becomes kind C, id and edge stay.", both, rule(ab, side(pn("x", "C"), pn("y", "B"), pe("f", "x", "y"))), {"nodes": 2, "edges": 1})
    triple = graph([node("a", "A"), node("b", "B"), node("c", "C")], [edge("e", "a", "b", v=7)])
    abc = side(pn("x", "A"), pn("y", "B"), pn("z", "C"), pe("f", "x", "y"))
    case("preserved-edge-reroute", "e now ends at c and keeps v=7.", triple, rule(abc, side(pn("x", "A"), pn("y", "B"), pn("z", "C"), pe("f", "x", "z"))), {"edges": 1, "values": {"e": 7}})
    case("preserved-edge-reverse", "e becomes b->a and keeps v=7.", triple, rule(abc, side(pn("x", "A"), pn("y", "B"), pn("z", "C"), pe("f", "y", "x"))), {"edges": 1, "values": {"e": 7}})

    need = side(pn("x", "A"), pn("y", "B"))
    wanted = side(pn("x", "A"), pn("y", "B"), pe("g", "x", "y", "L", ensure=True))
    case("ensure-edge-exists", "The L edge is there, so nothing is added.", graph([node("a", "A"), node("b", "B")], [edge("l", "a", "b", "L")]), rule(need, wanted), {"edges": 1, "steps": 0})
    case("ensure-edge-missing", "No L edge, so one is added.", graph([node("a", "A"), node("b", "B")]), rule(need, wanted), {"edges": 1})
    case("ensure-edge-wrong-direction", "b->a is not equal to the directed a->b.", graph([node("a", "A"), node("b", "B")], [edge("l", "b", "a", "L")]), rule(need, wanted), {"edges": 2})
    case("ensure-edge-undirected", "An undirected ensured edge accepts b->a.", graph([node("a", "A"), node("b", "B")], [edge("l", "b", "a", "L")]),
         rule(need, side(*need["nodes"], pe("g", "x", "y", "L", directed=False, ensure=True))), {"edges": 1})
    owner = side(pn("x", "A"))
    owned = side(pn("x", "A"), pn("z", "Z", ensure=True), pe("g", "x", "z", "L", ensure=True))
    case("ensure-node-exists", "a already has its Z neighbour.", graph([node("a", "A"), node("z", "Z")], [edge("l", "a", "z", "L")]), rule(owner, owned), {"nodes": 2, "edges": 1, "steps": 0})
    case("ensure-node-missing", "Node and edge are both created.", graph([node("a", "A")]), rule(owner, owned), {"nodes": 2, "edges": 1})
    case("ensure-shared-within-step", "Two matches ensure one Hub; the second reuses it.", graph([node("a", "A"), node("b", "A")]),
         rule(owner, side(pn("x", "A"), pn("h", "Hub", ensure=True)), mode="all"), {"nodes": 3}, )
    case("ensure-exhaustive-fixpoint", "Step 1 adds the loop; then no match changes anything.", graph([node("a", "A")]),
         rule(owner, side(pn("x", "A"), pe("g", "x", "x", "L", ensure=True)), mode="exhaustive"), {"outcome": "converged", "steps": 1, "edges": 1})

    star = graph([node("a", "A"), node("b", "B"), node("c", "B")], [edge("e1", "a", "b"), edge("e2", "a", "c")])
    drop = side(pn("x", "A"))
    case("dangling-delete", "Removing a removes both edges.", star, rule(drop, side()), {"nodes": 2, "edges": 0})
    case("dangling-refuse", "a has unmatched edges, so the only match is refused.", star, rule(drop, side(), dangling="refuse"), {"matches": 0, "nodes": 3, "edges": 2})
    case("dangling-refuse-covered", "Both edges are matched and deleted, so it applies.", star,
         rule(side(pn("x", "A"), pn("y", "B"), pn("z", "B"), pe("f", "x", "y"), pe("g", "x", "z")), side(pn("y", "B"), pn("z", "B")), dangling="refuse"), {"matches": 2, "nodes": 2, "edges": 0})
    case("dangling-refuse-partial", "Deleting b with e1 is fine: b has no other edge.", star,
         rule(side(pn("x", "A"), pn("y", "B"), pe("f", "x", "y")), side(pn("x", "A")), dangling="refuse"), {"matches": 2, "nodes": 2, "edges": 1})

    line = graph([node("a"), node("b"), node("c"), node("d")], [edge("e1", "a", "b"), edge("e2", "b", "c"), edge("e3", "c", "d")])
    step2 = side(pn("x"), pn("y"), pe("f", "x", "y"))
    cut = side(pn("x"), pn("y"))
    case("all-overlap-path", "Canonical order keeps the matches of e1 and e3; e2 remains.", line, rule(step2, cut, mode="all"), {"matches": 3, "edges": 1, "steps": 1})
    case("all-disjoint", "Both components rewrite in one step.", islands,
         rule(side(pn("x", "A"), pn("y", "B"), pe("f", "x", "y")), side(pn("x", "A"), pn("y", "B")), mode="all"), {"matches": 2, "edges": 0})
    case("all-star-overlap", "Every match uses a, so only one applies.", star,
         rule(side(pn("x", "A"), pn("y", "B"), pe("f", "x", "y")), side(pn("x", "A"), pn("y", "B")), mode="all"), {"matches": 2, "edges": 1})
    case("all-forbidden-not-rechecked", "Both A nodes see no M in the current graph, so both add one.", graph([node("a", "A"), node("b", "A")]),
         rule(owner, side(pn("x", "A"), pn("m", "M")), forbidden=[side(pn("m", "M"))], mode="all"), {"matches": 2, "nodes": 4})

    two_a = graph([node("a", "A"), node("b", "A")])
    case("once-selected", "The selected match y=b is marked, not a.", two_a, rule(owner, assignments=[("x", "hit", "true")]), {"matches": 2}, selected={"nodes": {"x": "b"}, "edges": {}})
    case("refused-selected", "Node zz does not exist.", two_a, rule(owner, side()), {"outcome": "refused"}, selected={"nodes": {"x": "zz"}, "edges": {}})
    case("cancelled-before-advance", "Cancel before the first turn keeps the input.", two_a, rule(owner, side()), {"outcome": "cancelled", "nodes": 2}, cancelBeforeAdvance=True)

    make = side(pn("z", "Z"))
    case("empty-left-once", "The empty match applies once.", two_a, rule(side(), make), {"matches": 1, "nodes": 3})
    case("empty-left-all", "There is exactly one empty match.", two_a, rule(side(), make, mode="all"), {"matches": 1, "nodes": 3})
    case("empty-left-forbidden", "A forbidden A node blocks the empty match.", two_a, rule(side(), make, forbidden=[side(pn("q", "A"))]), {"matches": 0, "nodes": 2})
    case("empty-left-exhaustive-size", "Grows from 2 to the cap of 5 elements.", two_a, rule(side(), make, mode="exhaustive", elements=5), {"outcome": "size-limit", "nodes": 5})
    case("empty-rule-once", "The only match changes nothing: no step.", two_a, rule(side(), side()), {"matches": 1, "nodes": 2, "steps": 0})
    case("empty-rule-exhaustive", "No match changes anything, so it converges at once.", two_a, rule(side(), side(), mode="exhaustive"), {"outcome": "converged", "steps": 0})

    seed = graph([node("a", "T")])
    tip = side(pn("x", "T"))
    grow = side(pn("x", "T"), pn("y", "T"), pe("f", "x", "y"))
    tail = [side(pn("x", "T"), pn("w"), pe("n", "x", "w"))]
    case("converged-delete-all", "Three nodes, three steps, empty graph.", three, rule(drop_any(), side(), mode="exhaustive"), {"outcome": "converged", "nodes": 0})
    case("converged-no-match", "Kind Q is absent.", three, rule(side(pn("x", "Q")), side(), mode="exhaustive"), {"outcome": "converged", "nodes": 3})
    case("grow-step-limit", "Each step extends the tip; 4 steps give 5 nodes, 4 edges.", seed, rule(tip, grow, forbidden=tail, mode="exhaustive", steps=4), {"outcome": "step-limit", "nodes": 5, "edges": 4})
    case("grow-size-limit", "Sizes 1,3,5,7; the next would be 9 > 8.", seed, rule(tip, grow, forbidden=tail, mode="exhaustive", elements=8), {"outcome": "size-limit", "nodes": 4, "edges": 3})
    case("grow-size-exact", "Size 7 equals the cap and is allowed.", seed, rule(tip, grow, forbidden=tail, mode="exhaustive", elements=7), {"outcome": "size-limit", "nodes": 4, "edges": 3})
    case("once-size-limit", "1 + 2 > 2, so the step is not applied.", seed, rule(tip, grow, elements=2), {"outcome": "size-limit", "nodes": 1})
    case("converged-at-step-limit", "Third deletion empties the graph on the last allowed step.", three, rule(drop_any(), side(), mode="exhaustive", steps=3), {"outcome": "converged", "nodes": 0})
    case("match-limit-all", "3 matches exceed the limit of 2.", three, rule(drop_any(), side(), mode="all", matches=2), {"outcome": "match-limit", "nodes": 3})
    case("match-limit-exact", "3 matches are not more than 3.", three, rule(drop_any(), side(), mode="all", matches=3), {"outcome": "converged", "nodes": 0})

    toggle = side(pn("x", "T"))
    case("cycle-2-toggle", "on: false, true, false.", graph([node("a", "T", on=False)]),
         rule(toggle, assignments=[("x", "on", "not x.on")], mode="exhaustive"), {"outcome": "cycle", "start": 0, "period": 2})
    case("cycle-3-rotate", "(1,0,0) (0,0,1) (0,1,0) (1,0,0).", graph([node("a", "T", u=1, v=0, w=0)]),
         rule(toggle, assignments=[("x", "u", "x.v"), ("x", "v", "x.w"), ("x", "w", "x.u")], mode="exhaustive"), {"outcome": "cycle", "start": 0, "period": 3})
    hop = side(pn("x"), pn("y"), pe("f", "x", "y"))
    move = [("x", "t", "false"), ("y", "t", "true")]
    tri = [edge("e1", "a", "b"), edge("e2", "b", "c"), edge("e3", "c", "a")]
    case("cycle-3-token", "Token visits A, B, C, A on distinct kinds.", graph([node("a", "A", t=True), node("b", "B", t=False), node("c", "C", t=False)], tri),
         rule(hop, condition="x.t", assignments=move, mode="exhaustive"), {"outcome": "cycle", "start": 0, "period": 3})
    case("cycle-1-by-symmetry", "On three equal kinds one hop is isomorphic to the start.", graph([node("a", t=True), node("b", t=False), node("c", t=False)], tri),
         rule(hop, condition="x.t", assignments=move, mode="exhaustive"), {"outcome": "cycle", "start": 0, "period": 1})
    case("cycle-3-after-lead-in", "L, A, B, C, A: the state after step 1 returns after step 4.",
         graph([node("l", "L", t=True), node("a", "A", t=False), node("b", "B", t=False), node("c", "C", t=False)], [edge("e0", "l", "a"), *tri]),
         rule(hop, condition="x.t", assignments=move, mode="exhaustive"), {"outcome": "cycle", "start": 1, "period": 3})
    here = side(pn("x"), pn("y"), pn("k", "Token"), pe("f", "x", "y"), pe("h", "k", "x", "At"))
    there = side(pn("x"), pn("y"), pn("j", "Token"), pe("f", "x", "y"), pe("i", "j", "y", "At"))
    for length, kinds in ((2, "AB"), (3, "ABC")):
        ids = [kind.lower() for kind in kinds]
        host = graph([*(node(i, k) for i, k in zip(ids, kinds)), node("k", "Token")],
                     [*(edge(f"e{n}", i, ids[(n + 1) % length]) for n, i in enumerate(ids)), edge("at", "k", "a", "At")])
        case(f"cycle-{length}-hidden-by-fresh-ids", f"The token is deleted and recreated one node further; same shape after {length} steps.",
             host, rule(here, there, mode="exhaustive"), {"outcome": "cycle", "start": 0, "period": length})
    case("cycle-1-reverse", "Reversing the only edge between equal nodes is isomorphic.", arrow,
         rule(hop, side(pn("x"), pn("y"), pe("f", "y", "x")), mode="exhaustive"), {"outcome": "cycle", "start": 0, "period": 1})
    case("cycle-2-reverse", "a->b, b->a, a->b on distinct kinds (x is unconstrained).", graph([node("a", "A"), node("b", "B")], [edge("e", "a", "b")]),
         rule(hop, side(pn("x"), pn("y"), pe("f", "y", "x")), mode="exhaustive"), {"outcome": "cycle", "start": 0, "period": 2})

    case("diagnostic-unbound-parameter", "$limit has no binding.", weights, rule(one, condition="x.w > $limit"), {"diagnostics": "unbound-parameter"})
    case("diagnostic-kind-missing", "A created node has no kind.", three, rule(side(), side(pn("z"))), {"diagnostics": "kind-missing", "nodes": 4})
    case("diagnostic-assignment-to-deleted", "x is deleted yet assigned.", three, rule(one, side(), assignments=[("x", "v", "1")]), {"diagnostics": "assignment-to-deleted"})


def more():
    mixed = graph([node("a", v=1), node("b", v="1"), node("c", v=True), node("d"), node("e", v=[1, 2])])
    one = side(pn("x"))

    def holds(name, hand, source, count, ambiguities=(), bindings=None, host=mixed):
        case(name, hand, host, rule(one, condition=source), {"matches": count}, bindings=bindings, ambiguities=ambiguities)

    holds("absent-equals-null", "Only d lacks v.", "x.v = null", 1)
    holds("absent-differs-from-null", "a, b, c and e have v.", "x.v != null", 4)
    holds("absent-ordering", "Only the number 1 is ordered against 0; absent and other types are false.", "x.v > 0", 1)
    holds("mixed-equality", "Number 1 equals neither '1' nor true.", "x.v = 1", 1)
    holds("mixed-inequality", "!= never fails: the other four differ from 1.", "x.v != 1", 4)
    holds("mixed-arithmetic", "v + 1 is a number only for a, else null.", "x.v + 1 != null", 1)
    holds("text-concatenation", "Text + text joins: only b.", "x.v + '2' = '12'", 1)
    holds("non-boolean-condition", "Only true itself holds: c.", "x.v", 1)
    holds("not-absent", "Under A25 every value but true negates to true.", "not x.v", 4)
    holds("division-by-zero", "x/0 is null for every node.", "x.v / 0 = null", 5)
    holds("overflow", "1e308*10 is null.", "1e308 * 10 = null", 5)
    holds("in-mixed", "1 and true are listed; '1' is not.", "x.v in [1, true]", 2)
    holds("in-null", "null is in [null]: d.", "x.v in [null]", 1)
    holds("in-empty", "Nothing is in the empty list.", "x.v in []", 0)
    holds("in-parameter", "v equals the bound text: b.", "x.v in [$want]", 1, bindings={"want": "1"})
    holds("coalesce", "Absent v reads as 1: a and d.", "coalesce(x.v, 1) = 1", 2)

    hub = graph([node("a"), node("b"), node("c"), node("d")], [edge("e1", "a", "b"), edge("e2", "c", "a"), edge("e3", "a", "b")])
    holds("degree", "a has 3 incident edges, b 2, c 1, d 0.", "degree(x) >= 2", 2, host=hub)
    holds("degree-zero", "Only d is isolated.", "degree(x) = 0", 1, host=hub)
    holds("degree-self-loop", "Under A29 a loop counts once.", "degree(x) = 1", 1, host=graph([node("a")], [edge("s", "a", "a")]))
    case("degree-assignment-before-step", "Degrees are read before the incident edges go: a keeps d=2.", graph([node("a", "A"), node("b", "B")], [edge("e1", "a", "b"), edge("e2", "a", "b")]),
         rule(side(pn("x", "A"), pn("y", "B")), side(pn("x", "A")), assignments=[("x", "v", "degree(x)")]), {"edges": 0, "values": {"a": 2}})

    holder = graph([node("a", "A", v=1, keep=2)], [])
    for name, source, hand in (("assign-null-removes", "null", "Assigning null removes v."), ("assign-absent-removes", "x.nothing", "Reading an absent property gives null."),
                               ("assign-error-removes", "x.v / 0", "Division by zero is null, so v goes."), ("assign-mixed-removes", "x.v + 'a'", "number + text is null.")):
        case(name, hand, holder, rule(side(pn("x", "A")), assignments=[("x", "v", source)]), {"absent": ("a", "v")})
    case("assign-null-absent", "Removing an absent property changes nothing: converged without a step.", holder,
         rule(side(pn("x", "A")), assignments=[("x", "none", "null")], mode="exhaustive"), {"outcome": "converged", "steps": 0})
    case("assign-null-on-created", "A property assigned null on a new node is absent.", holder,
         rule(side(pn("x", "A")), side(pn("x", "A"), pn("z", "Z")), assignments=[("z", "v", "x.nothing")]), {"nodes": 2})
    case("assign-null-converges", "Removing v disables the condition: one step, then no match.", holder,
         rule(side(pn("x", "A")), condition="x.v != null", assignments=[("x", "v", "null")], mode="exhaustive"), {"outcome": "converged"})

    ab = [node("a", "A", [port("o", "data", "out")]), node("b", "B")]
    step = side(pn("x"), pn("y"), pe("f", "x", "y"))

    def miss(name, hand, host, law, reason, **more_claims):
        case(f"miss-{name}", hand, host, law, {"matches": 0, "reason": reason, **more_claims})

    miss("no-candidate", "Empty graph, kindless variable.", graph(), rule(one), "noCandidate")
    miss("kind-missing", "No node of kind Q.", graph(ab), rule(side(pn("x", "Q"))), "kindMissing")
    miss("edge-kind-missing", "No edge of kind F.", graph(ab, [edge("e", "a", "b")]), rule(side(pn("x"), pn("y"), pe("f", "x", "y", "F"))), "kindMissing")
    miss("port-missing", "B exists but has no port o.", graph(ab), rule(side(pn("x", "B", [pp("o")]))), "portMissing")
    miss("not-connected", "a and b exist; no edge leaves b for a.", graph(ab, [edge("e", "a", "b")]), rule(side(pn("x", "B"), pn("y", "A"), pe("f", "x", "y"))), "notConnected")
    miss("not-injective", "Two variables, one node.", graph([node("a")]), rule(side(pn("x"), pn("y"))), "notInjective")
    miss("condition-false", "The only structural match fails the condition.", graph([node("a", w=1)]), rule(one, condition="x.w > 5"), "conditionFalse")
    miss("forbidden", "Group g1 blocks a; group g0 asks for kind Q and does not.", graph(ab, [edge("e", "a", "b")]),
         rule(side(pn("x", "A")), forbidden=[side(pn("q", "Q")), side(pn("x"), pn("w"), pe("n", "x", "w"))]), "forbidden", group="g1")
    miss("dangling", "Deleting a would dangle e and dangling is refuse.", graph(ab, [edge("e", "a", "b")]), rule(side(pn("x", "A")), side(), dangling="refuse"), "dangling")


VALUES = [
    ("x.v", 1), ("x.absent", None), ("x.absent = null", True), ("x.absent != null", False), ("null = null", True), ("x.v = '1'", False), ("x.v != '1'", True), ("x.v = 1.0", True),
    ("true = 1", False), ("x.list = x.list", True), ("x.v < 'a'", False), ("x.v >= 'a'", False), ("x.absent < 1", False), ("'a' < 'b'", True), ("true < false", False),
    ("x.v + 2 * 3", 7), ("(x.v + 2) * 3", 9), ("7 - 2 - 1", 4), ("8 / 4 / 2", 1), ("7 % 3", 1), ("-7 % 3", -1), ("-x.v", -1), ("- - 2", 2), ("-x.name", None),
    ("x.name + 'x'", "nodex"), ("x.name + 1", None), ("x.name * 2", None), ("true + 1", None), ("x.absent + 1", None), ("1 / 0", None), ("1 % 0", None), ("1e308 * 10", None), ("1e308 + 1e308", None),
    ("not x.v = 2", True), ("not true or true", True), ("true or false and false", True), ("(true or false) and false", False), ("x.v = 1 AND X.V = 1 Or TRUE", True),
    ("x.v in [1, 2]", True), ("x.v in ['1']", False), ("x.absent in [null]", True), ("x.name in [x.v, 'node']", True), ("2 + 1 in [3]", True),
    ("$limit + 1", 5), ("degree(x)", 2), ("degree(y) + degree(x)", 3), ("degree(f)", None),
    ("x.id", "a"), ("x.kind", "N"), ("x.x + x.y", 30), ("x.width", 0), ("x.title", None), ("f.id", "e1"), ("f.kind", "E"), ("f.x", None),
    ("min(3, x.v, 2)", 1), ("max(3, x.v, 2)", 3), ("min(1, 'a')", None), ("max(x.absent, 1)", None), ("abs(-2.5)", 2.5), ("floor(-2.5)", -3), ("ceil(-2.5)", -2), ("round(2.4)", 2), ("round(2.5)", 3), ("round(-2.5)", -3),
    ("abs('a')", None), ("length('abc')", 3), ("length('éü')", 2), ("length(x.list)", 3), ("length(x.v)", None), ("length(x.absent)", None),
    ("contains(x.name, 'od')", True), ("contains(x.list, 2)", True), ("contains(x.list, '2')", False), ("startsWith(x.name, 'no')", True), ("endsWith(x.name, 'no')", False),
    ("startsWith(x.v, 'no') = true", False), ("coalesce(x.absent, null, 5)", 5), ("coalesce(x.absent, null)", None), ("coalesce(false, true)", False), ("`x`.`odd name`", 4),
]
DOUBTFUL = {}


def expressions():
    """🧾️ Expression vectors: text, value and tree."""
    host = graph([node("a", v=1, label="node", at=(10, 20), list=[1, 2, 3], **{"odd name": 4}), node("b")], [edge("e1", "a", "b"), edge("e2", "a", "a")])
    values = [(source.replace("X.V", "x.v"), value, DOUBTFUL.get(source)) for source, value in VALUES]
    data = oracle.vectors({"graph": host, "match": {"nodes": {"x": "a", "y": "b"}, "edges": {"f": "e1"}}, "bindings": {"limit": 4},
                           "vectors": [{"text": source, **({"ambiguity": doubt} if doubt else {})} for source, _, doubt in values]})
    for entry, (source, value, _) in zip(data["vectors"], values):
        assert oracle.text(entry["value"]) == oracle.text(value), (source, value, entry["value"])
    listed = lambda count: "1 in [" + ",".join(["1"] * count) + "]"
    syntax = oracle.vectors({
        "accept": [{"text": t} for t in ("x.a = 1", "NOT x.a In [1, 2] oR degree(x) > $n", "`a b`.`c d` = \"it's\"", "x.a - -1 > 0",
                                         "abs(" * 10 + "1" + ")" * 10, "'" + "a" * 4094 + "'", listed(253), "+".join("1" * 100))],
        "reject": [{"text": t, "why": why} for t, why in (
            ("", "empty"), ("x.a =", "unfinished"), ("x.a == 1", "double equals"), ("(x.a", "open bracket"), ("x", "bare variable"), ("nope(1)", "unknown function"),
            ("abs(1, 2)", "argument count"), ("x.a = [1]", "list outside in"), ("x.a in 1", "in without list"), ("1 < 2 < 3", "chained comparison"), ("x.a = not x.b", "not below comparison"),
            ("'open", "open text"), ("'" + "a" * 4095 + "'", "4097 bytes"), (listed(256), "515 tokens"), ("abs(" * 40 + "1" + ")" * 40, "nesting 40"))],
    })
    oracle.EXPRESSIONS.mkdir(exist_ok=True)
    oracle.dump(oracle.EXPRESSIONS / "values.json", data)
    oracle.dump(oracle.EXPRESSIONS / "syntax.json", syntax)
    oracle.dump(oracle.EXPRESSIONS / "defaults.json", oracle.vectors({"limits": {}}))
    return len(data["vectors"]), len(syntax["accept"]) + len(syntax["reject"])


def settled():
    """⚖️ Canonical order, fresh ids, unchanged matches, cycles by observed field, whole-group ensure."""
    one = side(pn("x"))
    mark = [("x", "hit", "true")]
    names = graph([node("n2"), node("n10"), node("B"), node("a")])
    case("order-code-points", "Code point order is B, a, n10, n2.", names, rule(one, assignments=mark), {"matches": 4, "first": {"x": "B"}})
    path = graph([node("a", "B"), node("b", "A")])
    two = lambda first, second: side(pn(first), pn(second))
    case("order-declared-x-first", "Declared x,y: the first match has x=a.", path, rule(two("x", "y"), assignments=mark), {"first": {"x": "a", "y": "b"}})
    case("order-declared-y-first", "Declared y,x: y is minimised first, so x=b.", path, rule(two("y", "x"), assignments=mark), {"first": {"y": "a", "x": "b"}})
    case("order-edges-break-ties", "Same nodes, edges e10 < e2: e10 is deleted.", graph([node("a"), node("b")], [edge("e2", "a", "b"), edge("e10", "a", "b")]),
         rule(side(pn("x"), pn("y"), pe("f", "x", "y")), side(pn("x"), pn("y"))), {"ids": ["a", "b", "e2"]})
    three = graph([node("a", hit=True), node("b"), node("c")])
    case("unchanged-first-match-skipped", "a already has hit, so once marks b.", three, rule(one, assignments=mark), {"matches": 3, "steps": 1})
    case("unchanged-selected", "The selected match changes nothing: converged without a step.", three, rule(one, assignments=mark), {"outcome": "converged", "steps": 0}, selected={"nodes": {"x": "a"}, "edges": {}})
    case("unchanged-all", "Only b and c are in the step.", three, rule(one, assignments=mark, mode="all"), {"steps": 1})
    case("unchanged-exhaustive", "b, then c, then nothing changes.", three, rule(one, assignments=mark, mode="exhaustive"), {"outcome": "converged", "steps": 2})
    case("unchanged-swapped-undirected", "Reversing an undirected right edge is no change.", graph([node("a"), node("b")], [edge("e", "a", "b")]),
         rule(side(pn("x"), pn("y"), pe("f", "x", "y", directed=False)), side(pn("x"), pn("y"), pe("f", "y", "x", directed=False)), mode="exhaustive"), {"outcome": "converged", "steps": 0})
    case("selected-ignored-exhaustive", "selected applies to once only: a is deleted first and all are deleted.", graph([node("a"), node("b")]),
         rule(one, side(), mode="exhaustive"), {"outcome": "converged", "steps": 2}, selected={"nodes": {"x": "zz"}, "edges": {}})
    case("selected-without-match", "once with selected and no match is refused.", graph(), rule(one, side()), {"outcome": "refused"}, selected={"nodes": {"x": "a"}, "edges": {}})

    grow = side(pn("x", "T"), pn("y", "T"), pe("f", "x", "y"))
    tail = [side(pn("x", "T"), pn("w"), pe("n", "x", "w"))]
    case("ids-shared-counter", "One counter over nodes, edges and steps.", graph([node("a", "T")]), rule(side(pn("x", "T")), grow, forbidden=tail, mode="exhaustive", steps=3),
         {"ids": ["a", "y-1", "f-2", "y-3", "f-4", "y-5", "f-6"]})
    case("ids-skip-used", "Node z-1 exists, so the new node is z-2.", graph([node("z-1", "Q")]), rule(side(), side(pn("z", "Z"))), {"ids": ["z-1", "z-2"]})
    case("ids-separate-namespaces", "An edge called z-1 does not block the node id.", graph([node("a"), node("b")], [edge("z-1", "a", "b")]), rule(side(), side(pn("z", "Z"))), {"ids": ["a", "b", "z-1", "z-1"]})
    case("ids-nodes-before-edges-declared-order", "v, then u, then edges h and g.", graph([node("a", "A")]),
         rule(side(pn("x", "A")), side(pn("x", "A"), pn("v", "V"), pn("u", "U"), pe("h", "x", "u"), pe("g", "x", "v"))), {"ids": ["a", "v-1", "u-2", "h-3", "g-4"]})
    case("ids-all-step", "Canonical order of matches numbers the new nodes.", graph([node("b", "A"), node("a", "A")]),
         rule(side(pn("x", "A")), side(pn("x", "A"), pn("z", "Z"), pe("f", "x", "z")), mode="all"), {"ids": ["a", "b", "z-1", "f-2", "z-3", "f-4"]})
    case("ids-ensure-reuse-takes-no-number", "h is reused, so z gets 1.", graph([node("a", "A"), node("h", "Hub")]),
         rule(side(pn("x", "A")), side(pn("x", "A"), pn("h", "Hub", ensure=True), pn("z", "Z"))), {"ids": ["a", "h", "z-1"]})
    placed = graph([node("a", "A", at=(10, 20), label="keep"), node("b", "B", at=(30, 60), label="gone")])
    ab = side(pn("x", "A"), pn("y", "B"))
    case("positions-replacement", "u takes b's place; v and w go right of and below the centroid (20,40).", placed,
         rule(ab, side(pn("x", "A"), pn("u", "U"), pn("v", "V"), pn("w", "W"))), {"at": {"u-1": (30, 60), "v-2": (100, 120), "w-3": (180, 120)}})
    case("positions-empty-left", "Without a left side the centroid is the origin.", graph([node("a", at=(500, 500))]), rule(side(), side(pn("u", "U"), pn("v", "V"))), {"at": {"u-1": (80, 80), "v-2": (160, 80)}})

    start = graph([node("a", "T", at=(0, 0))])
    for field, value in (("x", "x.x + 10"), ("y", "x.y + 10"), ("width", "x.width + 1"), ("height", "x.height + 1"), ("name", "x.name + 'a'")):
        case(f"moving-{field}-is-no-cycle", f"Every step changes {field}, which the rule assigns.", start,
             rule(side(pn("x", "T")), assignments=[("x", field, value)], mode="exhaustive", steps=6), {"outcome": "step-limit", "steps": 6})
    case("moving-until-condition", "x walks 0 to 50 in five steps and stops.", start,
         rule(side(pn("x", "T")), condition="x.x < 50", assignments=[("x", "x", "x.x + 10")], mode="exhaustive"), {"outcome": "converged", "steps": 5, "at": {"a": (50, 0)}})
    case("moving-while-toggling-is-no-cycle", "The property repeats but x, which counts, does not.", graph([node("a", "T", on=False)]),
         rule(side(pn("x", "T")), assignments=[("x", "on", "not x.on"), ("x", "x", "x.x + 1")], mode="exhaustive", steps=5), {"outcome": "step-limit"})
    ring = graph([node("a", at=(0, 0), label="a", t=True), node("b", at=(100, 0), label="b", t=False), node("c", at=(200, 0), label="c", t=False)],
                 [edge("e1", "a", "b"), edge("e2", "b", "c"), edge("e3", "c", "a")])
    hop = side(pn("x"), pn("y"), pe("f", "x", "y"))
    move = [("x", "t", "false"), ("y", "t", "true")]
    case("positions-do-not-hide-cycle", "Distinct positions and names are not observed: one hop is isomorphic.", ring,
         rule(hop, condition="x.t", assignments=move, mode="exhaustive"), {"outcome": "cycle", "start": 0, "period": 1})
    for field, guard in (("x", "x.x >= 0"), ("y", "x.y = 0"), ("width", "x.width = 0"), ("height", "x.height = 0"), ("name", "x.name != ''")):
        outcome = {"outcome": "cycle", "start": 0, "period": 3 if field in ("x", "name") else 1}
        case(f"observed-{field}-in-condition", f"Reading {field} makes it count; only x and name differ between the nodes.", ring,
             rule(hop, condition=f"x.t and {guard}", assignments=move, mode="exhaustive"), outcome)

    here = side(pn("k", "K"), pn("m", "M"), pe("f", "k", "m"))
    swap = side(pn("j", "M"), pn("i", "K"), pe("g", "i", "j"))
    pair = graph([node("k", "K", at=(0, 0), label="key"), node("m", "M", at=(90, 0), label="mate")], [edge("e", "k", "m")])
    case("recreated-positions-swap-cycle", "Both are recreated with swapped places and no names: still the same shape.", pair,
         rule(here, swap, mode="exhaustive"), {"outcome": "cycle", "start": 0, "period": 1})
    case("recreated-names-observed", "Reading the name: step 1 loses it, step 2 repeats step 1.", pair,
         rule(here, swap, condition="k.name != null", mode="exhaustive"), {"outcome": "cycle", "start": 1, "period": 1})

    hub = lambda *extra: graph([node("a", "A"), node("z", "Z"), *extra], [edge("l", "a", "z", "L")])
    owner = side(pn("x", "A"))
    group = lambda **k: side(pn("x", "A"), pn("z", "Z", ensure=True), pn("q", "Q", ensure=True), pe("g", "x", "z", "L", ensure=True), pe("h", "z", "q", "L", ensure=True))
    case("ensure-group-partial-creates-all", "z and its edge exist, q does not: the whole group is created.", hub(), rule(owner, group()), {"nodes": 4, "edges": 3, "steps": 1})
    case("ensure-group-complete-reused", "The whole chain exists.", graph([node("a", "A"), node("z", "Z"), node("q", "Q")], [edge("l", "a", "z", "L"), edge("m", "z", "q", "L")]),
         rule(owner, group()), {"nodes": 3, "edges": 2, "steps": 0})
    case("ensure-two-groups-independent", "The z group exists, the q group is created.", hub(),
         rule(owner, side(pn("x", "A"), pn("z", "Z", ensure=True), pn("q", "Q", ensure=True), pe("g", "x", "z", "L", ensure=True), pe("h", "x", "q", "L", ensure=True))), {"nodes": 3, "edges": 2})
    valued = side(pn("x", "A"), pn("z", "Z", ensure=True), pe("g", "x", "z", "L", ensure=True))
    case("ensure-assigned-value-differs", "z has no v=1, so a second neighbour is created.", hub(), rule(owner, valued, assignments=[("z", "v", "1")]), {"nodes": 3, "edges": 2})
    case("ensure-assigned-value-holds", "z has v=1.", graph([node("a", "A"), node("z", "Z", v=1)], [edge("l", "a", "z", "L")]), rule(owner, valued, assignments=[("z", "v", "1")]), {"steps": 0})
    case("ensure-assigned-edge-value", "The edge has no w, so node and edge are created.", hub(), rule(owner, valued, assignments=[("g", "w", "2")]), {"nodes": 3, "edges": 2})
    case("ensure-smallest-id-not-matched", "x=a is bound, so the ensured A node is another one.", graph([node("a", "A"), node("b", "A")]),
         rule(owner, side(pn("x", "A"), pn("o", "A", ensure=True), pe("g", "x", "o", "L", ensure=True))), {"nodes": 3, "edges": 1})

    ported = graph([node("a", "A", [port("p"), port("q")]), node("b", "B")], [edge("e1", "a.p", "b"), edge("e2", "a.q", "b")])
    with_port = side(pn("x", "A", [pp("p")]))
    without = side(pn("x", "A"))
    case("port-removed-deletes-edges", "Removing port p deletes e1.", ported, rule(with_port, without), {"ids": ["a", "b", "e2"]})
    case("port-removed-refused", "e1 would dangle: refused.", ported, rule(with_port, without, dangling="refuse"), {"matches": 0, "reason": "dangling"})
    case("port-added", "Port r is appended.", ported, rule(owner, side(pn("x", "A", [pp("r", "k", "in")]))), {"steps": 1})
    matched = side(pn("x", "A", [pp("p")]), pn("y", "B"), pe("f", "x.p", "y"))
    case("port-removed-on-preserved-edge", "f stays and loses port p.", ported, rule(matched, side(pn("x", "A"), pn("y", "B"), pe("f", "x", "y"))), {"edges": 2})
    case("reroute-keeps-matched-ports", "Reversing f keeps port p at a.", graph([node("a", "A", [port("p")]), node("b", "B", [port("q")])], [edge("e", "a.p", "b.q")]),
         rule(side(pn("x", "A"), pn("y", "B"), pe("f", "x", "y")), side(pn("x", "A"), pn("y", "B"), pe("f", "y", "x"))), {"ids": ["a", "b", "e"]})
    case("reroute-backward-match", "The either-match runs backwards; the directed right edge turns e round.", graph([node("a", "A", [port("p")]), node("b", "B")], [edge("e", "b", "a.p")]),
         rule(side(pn("x", "A"), pn("y", "B"), pe("f", "x", "y", directed=False)), side(pn("x", "A"), pn("y", "B"), pe("f", "x", "y"))), {"steps": 1})
    case("kept-and-deleted-coincide", "x=y would be kept and deleted, so only the two distinct pairs remain.", graph([node("a"), node("b")]),
         rule(side(pn("x"), pn("y")), side(pn("x")), injective=False), {"matches": 2})
    big = graph([node("a"), node("b"), node("c")])
    case("size-limit-growth-only", "The input exceeds 1 element, but shrinking is allowed.", big, rule(side(pn("x")), side(), mode="exhaustive", elements=1), {"outcome": "converged", "nodes": 0})

    case("default-steps", "No limits given: 1,000 steps.", start, {**rule(side(pn("x", "T")), assignments=[("x", "x", "x.x + 1")]), "strategy": {"mode": "exhaustive"}}, {"outcome": "step-limit", "steps": 1000})
    case("default-matches", "No limits given: 65*64 = 4160 matches exceed 4,096.", graph([node(f"n{i:02}") for i in range(65)]),
         {**rule(side(pn("x"), pn("y")), side(pn("x"))), "strategy": {"mode": "all"}}, {"outcome": "match-limit"})

    case("diagnostic-unbound-variable", "The condition reads a variable that is not on the left.", big, rule(one, condition="q.v = 1"), {"diagnostics": "unbound-variable"})
    case("diagnostic-duplicate-variable", "x is a node and an edge.", big, rule(side(pn("x"), pe("x", "x", "x"))), {"diagnostics": "duplicate-variable"})
    case("diagnostic-unknown-node", "Edge f ends at an undeclared variable.", big, rule(side(pn("x"), pe("f", "x", "q"))), {"diagnostics": "unknown-node"})
    case("diagnostic-unknown-port", "Port p is not declared on x.", big, rule(side(pn("x"), pe("f", "x.p", "x"))), {"diagnostics": "unknown-port"})
    case("diagnostic-duplicate-port", "x declares p twice.", big, rule(side(pn("x", None, [pp("p"), pp("p")]))), {"diagnostics": "duplicate-port"})
    case("diagnostic-read-only", "kind cannot be assigned.", big, rule(one, assignments=[("x", "kind", "'K'")]), {"diagnostics": "read-only-property"})
    case("diagnostic-unconstrained-ensure", "An ensured node without kind, port or assignment only warns; here two warnings.", big,
         rule(side(), side(pn("z", None, ensure=True))), {"nodes": 3, "steps": 0})


def points():
    """📌️ Settled points 13 to 16."""
    host = graph([node("a", "T", at=(10, 20), label="keep")])
    tip = side(pn("x", "T"))
    for slug, field, source, hand in (
        ("null-to-x", "x", "null", "null cannot replace x."),
        ("absent-to-x", "x", "x.nothing", "An absent property is null."),
        ("text-to-x", "x", "'left'", "x accepts numbers only."),
        ("boolean-to-width", "width", "true", "width accepts numbers only."),
        ("overflow-to-x", "x", "1e308 * 10", "A non-finite result is null."),
        ("division-to-y", "y", "1 / 0", "Division by zero is null."),
        ("number-to-name", "name", "7", "name accepts text only."),
        ("null-to-name", "name", "null", "null cannot remove the name."),
    ):
        kept = {"at": {"a": (10, 20)}, "names": {"a": "keep"}, "warned": ["x"]}
        case(f"invalid-field-{slug}", hand + " The other assignment still applies.", host,
             rule(tip, assignments=[("x", field, source), ("x", "seen", "true")]), {"steps": 1, **kept})
    case("invalid-field-run-continues", "Three steps: n counts 0 to 3 while the ignored write warns once.", graph([node("a", "T", at=(10, 20), label="keep", n=0)]),
         rule(tip, condition="x.n < 3", assignments=[("x", "x", "'left'"), ("x", "n", "x.n + 1")], mode="exhaustive"),
         {"outcome": "converged", "steps": 3, "warned": ["x"], "at": {"a": (10, 20)}})
    case("invalid-field-two-assignments", "Two ignored assignments give two warnings.", host,
         rule(tip, assignments=[("x", "x", "null"), ("x", "name", "1"), ("x", "seen", "true")]), {"warned": ["x", "x"]})
    case("invalid-field-valid-sibling", "y is written although x is ignored.", host,
         rule(tip, assignments=[("x", "x", "null"), ("x", "y", "99")]), {"steps": 1, "at": {"a": (10, 99)}, "warned": ["x"]})
    case("invalid-field-only-write", "An ignored write is no change, so no step is made; the warning is still expected.", host,
         rule(tip, assignments=[("x", "x", "null")], mode="exhaustive"), {"outcome": "converged", "steps": 0, "warned": ["x"]}, ambiguities=["A41"])
    case("invalid-field-on-created", "The new node keeps its default position and empty name.", host,
         rule(tip, side(pn("x", "T"), pn("z", "Z")), assignments=[("z", "x", "'left'"), ("z", "name", "5")]),
         {"at": {"z-1": (90, 100)}, "names": {"z-1": ""}, "warned": ["z", "z"]})
    case("edge-field-names-are-properties", "On an edge, x takes any value without a warning.", graph([node("a"), node("b")], [edge("e", "a", "b")]),
         rule(side(pn("x"), pn("y"), pe("f", "x", "y")), assignments=[("f", "x", "'left'")]), {"steps": 1, "warned": []})

    lone = graph([node("a")])
    case("miss-kept-and-deleted", "Only x=y exists, which would be kept and deleted: dangling.", lone,
         rule(side(pn("x"), pn("y")), side(pn("x")), injective=False), {"matches": 0, "reason": "dangling"})
    case("miss-none-when-nothing-changes", "A match that changes nothing is a match: no explanation.", lone,
         rule(side(pn("x")), mode="exhaustive"), {"matches": 1, "steps": 0, "explained": False})

    a_only = side(pn("x", "A"))
    ensured = side(pn("x", "A"), pn("z", "Z", ensure=True), pe("g", "x", "z", "L", ensure=True))
    valued = [("z", "v", "1"), ("z", "x", "500"), ("z", "name", "'made'")]
    case("ensure-created-gets-assignments", "Step 1 creates z with v, x and name; then it is reused and nothing changes.", graph([node("a", "A")]),
         rule(a_only, ensured, assignments=valued, mode="exhaustive"), {"outcome": "converged", "steps": 1, "names": {"z-1": "made"}, "at": {"z-1": (500, 80)}, "warned": []})
    case("ensure-reused-left-alone", "The reused z keeps its position and name.", graph([node("a", "A"), node("z", "Z", at=(7, 8), label="old", v=1)], [edge("l", "a", "z", "L")]),
         rule(a_only, ensured, assignments=[("z", "v", "1")]), {"steps": 0, "at": {"z": (7, 8)}, "names": {"z": "old"}})

    marked = lambda *order: side(pn("x", "A"), *(pn(v, {"z": "Z", "q": "Q"}[v], ensure=True) for v in order),
                                 pe("g", "x", "z", "L", ensure=True), pe("h", "z", "q", "L", ensure=True), pe("m", "x", "z", "M"))
    chains = graph([node("a", "A"), node("z1", "Z"), node("z2", "Z"), node("q1", "Q"), node("q2", "Q")],
                   [edge("l1", "a", "z1", "L"), edge("l2", "a", "z2", "L"), edge("k1", "z1", "q2", "L"), edge("k2", "z2", "q1", "L")])
    case("ensure-smallest-group-z-declared-first", "(z1,q2) is smallest when z is declared first.", chains, rule(a_only, marked("z", "q")), {"steps": 1, "targets": {"m-1": "z1"}})
    case("ensure-smallest-group-q-declared-first", "(q1,z2) is smallest when q is declared first.", chains, rule(a_only, marked("q", "z")), {"steps": 1, "targets": {"m-1": "z2"}})
    case("ensure-smallest-id-code-points", "z10 sorts before z2.", graph([node("a", "A"), node("z2", "Z"), node("z10", "Z")], [edge("l1", "a", "z2", "L"), edge("l2", "a", "z10", "L")]),
         rule(a_only, side(*ensured["nodes"], *ensured["edges"], pe("m", "x", "z", "M"))), {"targets": {"m-1": "z10"}})

    hit = graph([node("a", hit=True), node("b", hit=True), node("c", hit=True)])
    mark = [("x", "hit", "true")]
    case("match-limit-counts-unchanged", "Three matches that change nothing still exceed the limit of 2.", hit,
         rule(side(pn("x")), assignments=mark, mode="all", matches=2), {"outcome": "match-limit", "steps": 0})
    case("match-limit-unchanged-within", "At the limit they are searched and then all skipped.", hit,
         rule(side(pn("x")), assignments=mark, mode="all", matches=3), {"outcome": "converged", "steps": 0})
    case("all-skipped-match-blocks-nothing", "(a,b) changes nothing and is skipped, so (b,c) is not blocked by it.",
         graph([node("a"), node("b", hit=True), node("c")], [edge("e1", "a", "b"), edge("e2", "b", "c")]),
         rule(side(pn("x"), pn("y"), pe("f", "x", "y")), assignments=[("y", "hit", "true")], mode="all"), {"matches": 2, "steps": 1})

    ring = graph([node("a", at=(0, 0), t=True), node("b", at=(100, 0), t=False), node("c", at=(200, 0), t=False)],
                 [edge("e1", "a", "b"), edge("e2", "b", "c"), edge("e3", "c", "a")])
    case("observed-by-edge-property-name", "Reading f.x, an edge property, makes node x count.", ring,
         rule(side(pn("x"), pn("y"), pe("f", "x", "y")), condition="x.t and f.x = null", assignments=[("x", "t", "false"), ("y", "t", "true")], mode="exhaustive"),
         {"outcome": "cycle", "start": 0, "period": 3})


def drop_any():
    return side(pn("x"))


def verify(name, claim, expected):
    if "diagnostics" in claim:
        assert [d["code"] for d in expected["diagnostics"]] == [claim["diagnostics"]], (name, expected)
        if "result" not in expected:
            return
    results = [expected["result"]]
    for key, value in claim.items():
        if key == "diagnostics":
            continue
        elif key == "warned":
            actual = [w["element"] for w in results[0]["warnings"]]
        elif key == "explained":
            actual = "explanation" in expected
        elif key == "names":
            actual = {x["id"]: x["name"] for x in results[0]["graph"]["nodes"] if x["id"] in value}
        elif key == "targets":
            actual = {x["id"]: x["target"]["node"] for x in results[0]["graph"]["edges"] if x["id"] in value}
        elif key == "reason":
            actual = expected["explanation"]["reason"]
        elif key == "steps":
            actual = results[0]["steps"]
        elif key == "ids":
            actual = sorted(x["id"] for x in results[0]["graph"]["nodes"] + results[0]["graph"]["edges"])
            value = sorted(value)
        elif key == "at":
            actual = {x["id"]: (x["x"], x["y"]) for x in results[0]["graph"]["nodes"] if x["id"] in value}
        elif key == "first":
            actual = expected["matches"][0]["nodes"]
        elif key == "reason":
            actual = expected["explanation"]["reason"]
        elif key == "group":
            actual = expected["explanation"]["group"]
        elif key == "absent":
            node_id, name_ = value
            actual = value if all(name_ not in x["properties"] for r in results for x in r["graph"]["nodes"] if x["id"] == node_id) else None
        elif key == "matches":
            actual = len(expected["matches"])
        elif key == "results":
            actual = len(results)
        elif key in ("nodes", "edges"):
            actual = {len(r["graph"][key]) for r in results}
            value = {value}
        elif key == "outcome":
            actual = {r["outcome"]["kind"] for r in results}
            value = {value}
        elif key in ("start", "period"):
            actual = {r["outcome"][key] for r in results}
            value = {value}
        else:
            elements = {x["id"]: x for r in results for x in r["graph"]["nodes"] + r["graph"]["edges"]}
            actual = {i: elements[i]["properties"]["v"] for i in value}
        assert actual == value, (name, key, value, actual)


def main():
    build()
    more()
    settled()
    points()
    count, syntax = expressions()
    oracle.CASES.mkdir(exist_ok=True)
    for path in oracle.CASES.glob("*.json"):
        path.unlink()
    for name, (data, claim) in BUILT.items():
        try:
            data["expect"] = oracle.expect(data)
        except Exception as error:
            raise AssertionError(name) from error
        verify(name, claim, data["expect"])
        oracle.dump(oracle.CASES / f"{name}.json", data)
    print(f"{len(BUILT)} cases, {count} value vectors, {syntax} syntax vectors written, all hand claims reproduced")


if __name__ == "__main__":
    main()

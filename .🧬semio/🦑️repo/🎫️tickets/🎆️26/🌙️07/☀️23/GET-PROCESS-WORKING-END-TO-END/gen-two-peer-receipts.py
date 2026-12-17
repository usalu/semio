"""🧬 Generates the language-neutral receipt vectors of the Process two-peer journeys (run once; the JSON is the source of truth)."""
import json
from pathlib import Path

T = Path(__file__).resolve().parent
scenario = json.loads((T / "process-two-peer.json").read_text(encoding="utf-8"))
required = {row["id"]: row["required"] for row in scenario["journeys"]}
steps = lambda *ids: [{"index": index, "id": id, "kind": "Cut"} for index, id in enumerate(ids)]


def report(journey, locale, details):
    checks = {name: {"pass": True, "detail": details.get(name, {})} for name in required[journey]}
    return {"tag": f"{journey}-{locale}", "journey": journey, "hub": "http://127.0.0.1:6030",
            "serves": ["http://127.0.0.1:6031", "http://127.0.0.1:6031"], "locale": {"en": "en-US", "de": "de-DE"}[locale],
            "spaceId": "space", "kinds": ["3d.process"],
            "rows": [{"kindId": "3d.process", "plugin": "process", "artifactId": "document", "pass": True, "checks": checks, "faults": {"A": [], "B": []}}]}


def case(name, accepted, path=(), value=None, locale=None):
    row = {"name": name, "path": list(path), "value": value, "accepted": accepted}
    if locale:
        row["locale"] = locale
    return row


check = lambda name, *rest: ["rows", 0, "checks", name, *rest]
baseline = steps("step-seed")
pieces = ["step-seed#0", "step-seed#1"]
seed_tree = [{"id": "stock", "parent": None}, {"id": "step-seed", "parent": "stock"}, *[{"id": piece, "parent": "step-seed"} for piece in pieces]]
result_tree = [*seed_tree, {"id": "step-a", "parent": pieces[0]}, {"id": "step-b", "parent": pieces[1]}]
concurrent_details = {
    "Both share a split baseline": {"artifactId": "document", "locale": "de", "before": baseline, "pieces": pieces, "treeA": seed_tree, "treeB": seed_tree},
    "Both author at once": {"artifactId": "document", "verb": "addStep", "pieces": pieces, "submittedGapMs": 12, "windowMs": scenario["concurrentWindowMs"]},
    "Concurrent edits converge": {"artifactId": "document", "locale": "de", "before": baseline, "pieces": pieces, "a": steps("step-seed", "step-a", "step-b"), "b": steps("step-seed", "step-a", "step-b"), "treeA": result_tree, "treeB": result_tree},
    "Hub commits both edits": {"artifactId": "document", "hubHead": [4, 6]},
}
converge = lambda *rest: check("Concurrent edits converge", "detail", *rest)
cross_names = ["A edits → B sees", "B edits → A sees", "B's undo withdraws only B's edit", "B's next undo leaves A's edit alone", "B's redo restores only B's edit", "A's undo under B's later edit keeps B's edit", "A's redo restores A's edit under B's", "the hub refuses another actor's crafted undo of A's edit, and nothing changes"]
cross_sets = [["step-a"], ["step-a", "step-b"], ["step-a"], ["step-a"], ["step-a", "step-b"], ["step-b"], ["step-a", "step-b"], ["step-a", "step-b"]]
cross_heads = [[4, 5], [5, 6], [6, 7], [7, 7], [7, 8], [8, 9], [9, 10], [10, 10]]
cross_details = {}
for index, (name, present, head) in enumerate(zip(cross_names, cross_sets, cross_heads)):
    tree = [*seed_tree, *[edge for edge in result_tree if edge["id"] in present]]
    detail = {"artifactId": "document", "seed": "step-seed", "aId": "step-a", "a": steps("step-seed", *present), "b": steps("step-seed", *present), "treeA": tree, "treeB": tree, "hubHead": head}
    if index: detail["bId"] = "step-b"
    if index < 2: detail["pieces"] = pieces
    if index == 0: detail["verb"] = "addStep"
    if index == 7: detail.update(aOperations=["operation-a"], hubAccepted=False, refusal="history.foreign-transition", persisted=False)
    cross_details[name] = detail
cross = lambda name, *rest: check(name, "detail", *rest)
vectors = {
    "concurrent": {"report": report("concurrent", "de", concurrent_details), "cases": [
        case("exact concurrent convergence in German", True),
        case("German report judged as English", False, locale="en"),
        case("English browser locale in a German run", False, ["locale"], "en-US"),
        case("wrong journey", False, ["journey"], "reconnect"),
        case("peers fold the steps in opposite order", False, converge("b"), steps("step-seed", "step-b", "step-a")),
        case("only one concurrent step survived", False, converge("a"), steps("step-seed", "step-a")),
        case("both peers lost the second step", False, converge("a"), steps("step-seed", "step-a")) | {"also": [{"path": converge("b"), "value": steps("step-a")}]},
        case("one edit overwrote the other under one id", False, converge("a"), steps("step-seed", "step-a", "step-a")),
        case("a drill instead of a cut", False, converge("a", 1, "kind"), "Drill"),
        case("steps are not indexed in order", False, converge("a", 1, "index"), 5),
        case("the split baseline is missing", False, converge("before"), []),
        case("a split output is absent on both peers", False, check("Both share a split baseline", "detail", "treeA"), seed_tree[:-1]) | {"also": [{"path": check("Both share a split baseline", "detail", "treeB"), "value": seed_tree[:-1]}]},
        case("the baseline differs between peers", False, check("Both share a split baseline", "detail", "treeB"), seed_tree[:-1]),
        case("both authors target the same piece", False, check("Both author at once", "detail", "pieces"), [pieces[0], pieces[0]]),
        case("a concurrent step is attached to the wrong piece", False, converge("treeB", 5, "parent"), pieces[0]),
        case("convergence concerns another locale", False, converge("locale"), "en"),
        case("the authors submitted outside the window", False, check("Both author at once", "detail", "submittedGapMs"), scenario["concurrentWindowMs"] + 1),
        case("the window was widened", False, check("Both author at once", "detail", "windowMs"), 60000),
        case("wrong command", False, check("Both author at once", "detail", "verb"), "removeStep"),
        case("the Hub frontier advanced by one edit only", False, check("Hub commits both edits", "detail", "hubHead"), [4, 5]),
        case("the Hub frontier regressed", False, check("Hub commits both edits", "detail", "hubHead"), [6, 4]),
        case("the Hub frontier is not an integer", False, check("Hub commits both edits", "detail", "hubHead"), ["admin 401", "admin 401"]),
        case("the commit concerns another document", False, check("Hub commits both edits", "detail", "artifactId"), "other"),
        case("a required check failed", False, check("Hub commits both edits", "pass"), False),
        case("a required check is absent", False, check("Hub commits both edits"), None),
        case("browser fault on peer B", False, ["rows", 0, "faults", "B"], ["TypeError"]),
    ]},
    "crossUndo": {"report": report("cross-undo", "en", cross_details), "cases": [
        case("every cross-undo check passed in English", True),
        case("every cross-undo check passed in German", True, ["locale"], "de-DE", "de"),
        case("the crafted undo was not refused", False, check("the hub refuses another actor's crafted undo of A's edit, and nothing changes", "pass"), False),
        case("B's redo check is absent", False, check("B's redo restores only B's edit"), None),
        case("browser fault on peer A", False, ["rows", 0, "faults", "A"], ["pageerror"]),
        case("foreign transition accepted", False, cross(cross_names[7], "hubAccepted"), True),
        case("foreign transition persisted", False, cross(cross_names[7], "persisted"), True),
        case("foreign transition refused for wrong reason", False, cross(cross_names[7], "refusal"), "not-authorized"),
        case("foreign transition advanced head", False, cross(cross_names[7], "hubHead"), [10, 11]),
        case("foreign transition has no A operation", False, cross(cross_names[7], "aOperations"), []),
        case("A undo lost B", False, cross(cross_names[5], "a"), steps("step-seed", "step-a")),
        case("B cut targets wrong output", False, cross(cross_names[1], "treeB", 5, "parent"), pieces[0]),
        case("peer B misses B redo", False, cross(cross_names[4], "b"), steps("step-seed", "step-a")),
        case("baseline disappears", False, cross(cross_names[3], "a"), steps("step-a")),
        case("undo head did not advance", False, cross(cross_names[2], "hubHead"), [6, 6]),
    ]},
}
(T / "process-two-peer-receipts.json").write_text(json.dumps(vectors, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")

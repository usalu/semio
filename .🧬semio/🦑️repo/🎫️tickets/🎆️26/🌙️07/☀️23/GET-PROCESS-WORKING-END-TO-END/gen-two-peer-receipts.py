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
concurrent_details = {
    "Both start from an empty timeline": {"artifactId": "document", "locale": "de"},
    "Both author at once": {"artifactId": "document", "verb": "addStep", "submittedGapMs": 12, "windowMs": scenario["concurrentWindowMs"]},
    "Concurrent edits converge": {"artifactId": "document", "locale": "de", "before": [], "a": steps("step-a", "step-b"), "b": steps("step-a", "step-b")},
    "Hub commits both edits": {"artifactId": "document", "hubHead": [4, 6]},
}
converge = lambda *rest: check("Concurrent edits converge", "detail", *rest)
vectors = {
    "concurrent": {"report": report("concurrent", "de", concurrent_details), "cases": [
        case("exact concurrent convergence in German", True),
        case("German report judged as English", False, locale="en"),
        case("English browser locale in a German run", False, ["locale"], "en-US"),
        case("wrong journey", False, ["journey"], "reconnect"),
        case("peers fold the steps in opposite order", False, converge("b"), steps("step-b", "step-a")),
        case("only one concurrent step survived", False, converge("a"), steps("step-a")),
        case("both peers lost the second step", False, converge("a"), steps("step-a")) | {"also": [{"path": converge("b"), "value": steps("step-a")}]},
        case("one edit overwrote the other under one id", False, converge("a"), steps("step-a", "step-a")),
        case("a drill instead of a cut", False, converge("a", 1, "kind"), "Drill"),
        case("steps are not indexed in order", False, converge("a", 1, "index"), 5),
        case("the starting timeline was not empty", False, converge("before"), steps("step-seed")),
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
    "crossUndo": {"report": report("cross-undo", "en", {}), "cases": [
        case("every cross-undo check passed in English", True),
        case("every cross-undo check passed in German", True, ["locale"], "de-DE", "de"),
        case("the crafted undo was not refused", False, check("the hub refuses another actor's crafted undo of A's edit, and nothing changes", "pass"), False),
        case("B's redo check is absent", False, check("B's redo restores only B's edit"), None),
        case("browser fault on peer A", False, ["rows", 0, "faults", "A"], ["pageerror"]),
    ]},
}
(T / "process-two-peer-receipts.json").write_text(json.dumps(vectors, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")

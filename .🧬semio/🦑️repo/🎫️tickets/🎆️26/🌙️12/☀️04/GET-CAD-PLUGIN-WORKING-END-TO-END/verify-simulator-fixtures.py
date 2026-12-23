"""🧪️ Runs every shared interaction fixture through simulate-interaction.py, the third implementation beside the runtimes and the oracles."""
import importlib.util
import json
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = next(p for p in HERE.parents if (p / "✏️s").is_dir())
FIXTURES = ROOT / "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🧪️tests/🧫️fixtures"
loaded = importlib.util.spec_from_file_location("simulator", HERE / "simulate-interaction.py")
sim = importlib.util.module_from_spec(loaded)
loaded.loader.exec_module(sim)


def close(a, b, subset=False):
    if isinstance(a, dict):
        return isinstance(b, dict) and (subset or a.keys() == b.keys()) and all(close(v, b.get(k), subset) for k, v in a.items())
    if isinstance(a, list):
        return isinstance(b, list) and len(a) == len(b) and all(close(x, y, subset) for x, y in zip(a, b))
    if isinstance(a, (int, float)) and not isinstance(a, bool):
        return isinstance(b, (int, float)) and not isinstance(b, bool) and math.isclose(a, b, rel_tol=1e-9, abs_tol=1e-9)
    return type(a) is type(b) and a == b


def expression(case, fixture):
    checker = sim.Checker({"machine": {"states": []}}, {})
    checker.expr(case["expr"], "expr")
    if case["expect"].get("decodeError"):
        return bool(checker.errors)
    return not checker.errors and close(case["expect"]["value"], sim.evaluate(case["expr"], case.get("context", {}), case.get("event")))


def operator_case(case, fixture):
    if case["expect"].get("decodeError"):
        return expression(case, fixture)
    return close(case["expect"]["value"], sim.evaluate(case["expr"], {}))


def display(case, fixture):
    got = sim.display_item(case["item"], case.get("context", {}))
    if got is None:
        return case["expect"] == {"visible": False}
    if "text" in got and "native.en" in got["text"]:
        got["text"] = {lang: got["text"][f"native.{lang}"] for lang in sim.LANGS}
    got = {"visible": True, "tone": None, **got}
    return close(case["expect"], got, subset=True)


def mitred(case, fixture):
    tolerance = fixture["tolerance"]
    near = lambda a, b: math.isclose(a, b, abs_tol=tolerance)
    if case["kind"] == "refused":
        return sim.box_parts([case["part"]]) is None
    if case["kind"] == "opening":
        openings = sim.box_parts([case["opening"]])
        accepted = not sim.opening_reaches_mitre(case["host"], openings)
        if accepted != case["expect"]["accepted"]:
            return False
        return not accepted or near(sim.part_volume(sim.scene_box(case["host"])) - openings[0]["extent"][0] * case["host"]["extent"][1] * openings[0]["extent"][2], case["expect"]["volume"])
    parts = sim.box_parts(case["parts"])
    if parts is None:
        return False
    corners = all(near(a, b) for part, row in zip(parts, case["expect"]["parts"]) for got, want in zip(sim.part_corners(part), row["corners"]) for a, b in zip(got, want))
    volumes = all(near(sim.part_volume(part), row["volume"]) for part, row in zip(parts, case["expect"]["parts"]))
    return corners and volumes and near(sum(map(sim.part_volume, parts)), case["expect"]["total"])


def behaviour(case, fixture):
    if case["kind"] == "prompts":
        return [item["id"] for item, row in sim.display(case["spec"], "s", case["context"]) if row] == case["expect"]["shown"]
    session = sim.Session(case["spec"], {}, {})
    stamp = lambda: sim.pointer_revision(sim.drag_axis(session.spec, session.state, session.context))
    seen = [stamp()]
    for step in case["steps"]:
        payload = {"point": step["point"], **({"revision": seen[step["seen"]]} if "seen" in step else {})}
        session.apply(step["event"], payload)
        seen.append(stamp())
        if (session.state, session.context.get("height")) != (step["expect"]["state"], step["expect"]["height"]):
            return False
    return True


def scene(case, fixture):
    session = sim.Session({"machine": {"initial": "s"}}, fixture["scenes"][case["scene"]], {})
    axis = case.get("pointerAxis")
    session.axis = axis and (axis["origin"], sim.unit(axis["direction"]))
    session.effect(case["effect"], None, [])
    return close(case["expect"]["result"], session.context["result"])


def commit(case, fixture):
    params = {k: sim.evaluate(e, case.get("context", {})) for k, e in case["operation"]["params"].items()}
    if case["operation"]["action"] == "construct.parts":
        parts = sim.box_parts(params["parts"])
        if parts is not None and params.get("height") is not None:
            parts = sim.raised(parts, params["height"])
        got = {"accepted": False} if parts is None else {"accepted": True, "objects": [{"typology": params["typology"], **p} for p in parts], "attributes": params["attributes"]}
    else:
        openings, parts = sim.box_parts(params["openings"]), sim.box_parts(params["parts"])
        host = next((o for o in case["scene"]["objects"] if o["id"] == params["hostId"]), None)
        if host is None or (openings and "extent" in host and sim.overlaps_recorded(host, openings)) or (openings is None and parts is None):
            got = {"accepted": False}
        else:
            got = {"accepted": True, "hostId": params["hostId"], "openings": openings or [], "objects": [{"typology": case["produces"], **p} for p in parts or []]}
    return close(case["expect"], got)


def definitions(case, fixture):
    body = case.get("expr", case.get("effects"))
    spec = {"definitions": case["definitions"], "machine": {"initial": "s"}}
    if sim.definition_errors({**spec, "use": body}):
        return case["expect"] == {"decodeError": True}
    if "effects" in case:
        session = sim.Session(spec, {}, {})
        session.context = dict(case["context"])
        for effect in case["effects"]:
            session.effect(effect, None, [])
        return close(case["expect"]["context"], session.context)
    got = sim.evaluate(body, case.get("context", {}), case.get("event"), None, sim.Pass(spec))
    return "value" in case["expect"] and close(case["expect"]["value"], got)


def second(case, fixture):
    kind, expect = case["kind"], case["expect"]
    if kind == "rise":
        parts = sim.box_parts([case["part"]])
        got = None if parts is None else {"cornerHeights": [c[2] for c in sim.part_corners(parts[0])], "volume": sim.part_volume(parts[0])}
    elif kind == "wires":
        got = sim.wires(fixture["scene"], case["selection"])
    elif kind == "when":
        spec = {"guards": case["guards"], "interaction": {"scalarEntry": case["rows"]}, "machine": {"initial": case["state"], "states": [{"name": case["state"]}]}}
        session = sim.Session(spec, {}, {})
        session.context = case["context"]
        offered = session.offered("scalarEntry")
        got = {"offered": [r["event"] for r in offered], "bare": session.numeric_event() if offered or any(r["state"] == case["state"] for r in case["rows"]) else None}
    elif kind == "expression":
        checker = sim.Checker({"machine": {"states": []}}, {})
        checker.expr(case["expr"], "expr")
        got = None if checker.errors else sim.evaluate(case["expr"], case["context"])
        return not checker.errors and close(expect, got)
    elif kind == "repeat":
        session = sim.Session(case["spec"], {}, {})
        session.state, session.context = "done", dict(case["context"])
        session.restart()
        got = {"state": session.state, "context": session.context}
    elif kind == "repeats":
        session = sim.Session({"machine": {"initial": "s"}, "commit": {"repeat": case["repeat"]}}, {}, {})
        session.context = case["context"]
        got = session.repeats_after_commit()
    elif kind == "keys":
        checker = sim.Checker({"schema": "spatial.interaction", "id": "keys", "version": "1", "label": {}, "machine": {"initial": "first", "states": case["states"]}, "commit": {"operation": {"action": "curve.line"}}}, {})
        checker.run()
        got = [s["name"] for s in case["states"] if any(f"state {s['name']!r}: key" in e for e in checker.errors)]
    else:
        resolved, refused = sim.commit_parameters(case["action"], case["params"], fixture["scene"])
        got = {"resolved": resolved, "refused": [r["parameter"] for r in refused]}
    return close(expect, got)


def measures(case, fixture):
    record = sim.selection_record(case["object"])
    got = {name: record.get(name) for name in case["expect"]}
    return all((got[name] is None) == (value is None) and (value is None or (got[name] == value if name == "kind" else all(abs(a - b) <= fixture["tolerance"] for a, b in zip(*([got[name], value] if name == "normal" else [[got[name]], [value]]))))) for name, value in case["expect"].items())


RUNNERS = {"💬️prompts-and-revision": behaviour, "📐️mitred-parts": mitred, "📏️selection-measures": measures, "🧮️expression-operators": operator_case, "🧩️expression-functions": expression, "🖼️display-items": display, "🧲️scene-effects": scene, "🧱️commits": commit, "🏷️named-definitions": definitions, "🪜️second-vocabulary": second}
failed = 0
for folder, runner in RUNNERS.items():
    fixture = json.loads((FIXTURES / folder / "🔣️.json").read_text(encoding="utf8"))
    bad = [c["name"] for c in fixture["cases"] if not runner(c, fixture)]
    failed += len(bad)
    print(f"{folder}: {len(fixture['cases']) - len(bad)}/{len(fixture['cases'])} agree" + "".join(f"\n  {n}" for n in bad))
sys.exit(1 if failed else 0)

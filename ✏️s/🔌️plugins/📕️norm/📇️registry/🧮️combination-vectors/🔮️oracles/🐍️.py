"""🧮️ Oracle of the combination vectors: the characteristic effects by equilibrium and the governing design effects by enumeration. It never decides whether a load relieves: every permanent factor, every on/off choice of a variable part, every leading action, every accidental load and both seismic directions are tried, and the largest and smallest sums win. CLI: `[path]` or stdin takes a vector document and prints the computed effects, interactions and utilisations as JSON. Standard library only."""

import itertools
import json
import pathlib
import sys

VECTORS = [pathlib.Path(__file__).resolve().parents[1] / "🧫️fixtures" / name for name in ("🔣️.json", "➗️reduced-permanent/🔣️.json")]
EPS = 1e-9


def resultant(shape, start=float("-inf")):
    """⚖️ Force and position of the part of a transverse load beyond `start`."""
    if shape["kind"] == "point":
        return (shape["value"], shape["at"]) if shape["at"] > start else (0.0, 0.0)
    a, b = max(shape["from"], start), shape["to"]
    return (shape["value"] * (b - a), (a + b) / 2) if b > a else (0.0, 0.0)


def characteristic(system, shape, kind, at):
    """📐️ Effect of one load at one section of a statically determinate member."""
    if shape["kind"] == "axial" or kind == "axial":
        return shape["value"] if shape["kind"] == kind else 0.0
    force, centre = resultant(shape)
    if system["kind"] != "beam":
        beyond, arm = resultant(shape, at)
        moment = beyond * (arm - at)
        return {"moment": moment if system["kind"] == "column" else -moment, "shear": beyond, "reaction": force}[kind]
    left, right = system["supports"]
    reactions = {left: force * (right - centre) / (right - left), right: force * (centre - left) / (right - left)}
    if kind == "reaction":
        return reactions[at]
    beyond, arm = resultant(shape, at)
    past = {x: r for x, r in reactions.items() if x > at}
    return {"moment": sum(r * (x - at) for x, r in past.items()) - beyond * (arm - at), "shear": beyond - sum(past.values())}[kind]


def combinations(case, situation, factors):
    """🔀️ Every combination of a situation as (leading source, {load: factor})."""
    loads = {role: [load for load in case["loads"] if load["class"] == role] for role in ("permanent", "variable", "accidental", "seismic")}
    ultimate = factors.get("fundamental" if situation.startswith("fundamental") else situation)
    reduction = factors["xi"] if situation == "fundamentalB" else 1.0
    own = lambda load: load["id"] if situation == "equilibrium" else load["source"]
    keys = list(dict.fromkeys(own(load) for load in loads["permanent"]))
    permanents = [dict(zip(keys, pick)) for pick in itertools.product((ultimate["permanentInf"], reduction * ultimate["permanentSup"]) if ultimate else (1.0,), repeat=len(keys))]
    events = {"accidental": [{load["id"]: 1.0} for load in loads["accidental"]], "seismic": [{load["id"]: sign} for load in loads["seismic"] for sign in (1.0, -1.0)]}.get(situation, [{}])
    actions = [None, *dict.fromkeys(load["source"] for load in loads["variable"])]
    for permanent, event, lead, on in itertools.product(permanents, events, actions, itertools.product((0.0, 1.0), repeat=len(loads["variable"]))):
        chosen = {load["id"]: permanent[own(load)] for load in loads["permanent"]} | event
        for load, acts in zip(loads["variable"], on):
            leads = load["source"] == lead
            psi = load["psi"]
            chosen[load["id"]] = acts * {
                "fundamental": lambda: ultimate["variable"] * (1.0 if leads else psi[0]),
                "fundamentalA": lambda: ultimate["variable"] * psi[0],
                "fundamentalB": lambda: ultimate["variable"] * (1.0 if leads else psi[0]),
                "equilibrium": lambda: ultimate["variable"] * (1.0 if leads else psi[0]),
                "accidental": lambda: psi[1] if leads else psi[2],
                "seismic": lambda: psi[2],
                "characteristic": lambda: 1.0 if leads else psi[0],
                "frequent": lambda: psi[1] if leads else psi[2],
                "quasiPermanent": lambda: psi[2],
            }[situation]()
        yield lead, chosen


def governing(found, shares, sign):
    """🥇️ The extreme sum of `shares` in direction `sign`; the leading source is null when the same extreme is reached without a leading action or with several."""
    total = lambda chosen: sum(chosen.get(load, 0.0) * share for load, share in shares.items())
    best = max(sign * total(chosen) for _, chosen in found)
    top = [(lead, chosen) for lead, chosen in found if sign * total(chosen) > best - EPS]
    leads = {lead for lead, _ in top}
    return {"value": sign * best, "leading": leads.pop() if len(leads) == 1 else None, "factors": {load: top[0][1].get(load, 0.0) for load, share in shares.items() if abs(share) > EPS}}


def evaluate(case, factors):
    """🧮️ Characteristic effects of a case and the governing values of each of its situations."""
    shares = {effect["id"]: {load["id"]: characteristic(case["system"], load["shape"], effect["kind"], effect["at"]) for load in case["loads"]} for effect in case["effects"]}
    situations = []
    for expected in case["situations"]:
        found = list(combinations(case, expected["situation"], factors))
        effects = {effect: {"max": governing(found, share, 1.0), "min": governing(found, share, -1.0)} for effect, share in shares.items()}
        weighted = {item["id"]: {load["id"]: sum(weight * shares[effect][load["id"]] for effect, weight in item["weights"].items()) for load in case["loads"]} for item in case["interactions"]}
        situations.append({
            "situation": expected["situation"],
            "effects": effects,
            "interactions": {name: governing(found, share, 1.0) for name, share in weighted.items()},
            "utilisations": {effect: max(effects[effect]["max"]["value"] / r["positive"], -effects[effect]["min"]["value"] / r["negative"]) for effect, r in expected["resistances"].items()},
        })
    return {"id": case["id"], "characteristic": shares, "situations": situations}


def main():
    text = pathlib.Path(sys.argv[1]).read_text(encoding="utf8") if len(sys.argv) > 1 else sys.stdin.read()
    document = json.loads(text)
    print(json.dumps({"cases": [evaluate(case, document["factors"]) for case in document["cases"]]}, ensure_ascii=False))


if __name__ == "__main__":
    main()

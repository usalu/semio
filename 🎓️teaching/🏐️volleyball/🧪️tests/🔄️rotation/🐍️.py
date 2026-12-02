"""🔄️ Oracle of the rotation module: an independent ring simulation of side-outs and lineups, and shapely geometry (half-plane polygons, point containment) for the FIVB overlap rule 7.4. It validates every formation of the catalog and writes the seeded vectors to `🧫️fixtures/🔄️rotation/🔣️.json`.
@see ./🟦️.ts — the TypeScript test that replays the vectors against the owned module
@see ./🥒️.feature — the language-agnostic specification
The serving team is free (FIVB 2025-2028 rule 7.4): only its court boundary is checked; the receiving team is checked for rotational order.
Usage: python 🐍️.py [--check] (without --check the fixture is rewritten)."""
import json
import random
import sys
from pathlib import Path

import shapely
from shapely.geometry import Point, Polygon, box

ROOT = Path(__file__).resolve().parents[2]
MARGIN, SEED, RANDOM, JITTER = 0.1, 20261130, 300, 300
RING = ["S", "OH1", "MB1", "OPP", "OH2", "MB2"]
FRONT = (2, 3, 4)
PAIRS_FB = [(2, 1), (3, 6), (4, 5)]
PAIRS_LR = [(4, 3), (3, 2), (5, 6), (6, 1)]
BIG = 1000.0


def load(*parts):
    return json.loads(ROOT.joinpath(*parts).read_text(encoding="utf8"))


def side_out(zones):
    return {(z - 1) or 6: role for z, role in zones.items()}


def rotation_states():
    zones = {i + 1: role for i, role in enumerate(RING)}
    states = {}
    for _ in range(6):
        states[next(z for z, r in zones.items() if r == "S")] = dict(zones)
        zones = side_out(zones)
    return states


STATES = rotation_states()


def court(k, serve):
    zones = dict(STATES[k])
    for zone, role in list(zones.items()):
        if role.startswith("MB") and zone not in FRONT and not (serve and zone == 1):
            zones[zone] = "L"
    return zones


def violations(positions, k, margin, serve):
    zones = court(k, serve)
    half = box(-9, -4.5, 0, 4.5)
    if serve:
        return sorted(f"out-of-court:{role}" for role, p in positions.items() if role != zones[1] and not half.covers(Point(p["x"], p["z"])))
    exempt = None
    pts = {role: Point(p["x"], p["z"]) for role, p in positions.items()}
    half = box(-9, -4.5, 0, 4.5)
    out = []
    for role, pt in pts.items():
        if role != exempt and not half.covers(pt):
            out.append(f"out-of-court:{role}")
    for front, back in PAIRS_FB:
        a, b = zones[front], zones[back]
        if exempt in (a, b) or a not in pts or b not in pts:
            continue
        if not box(pts[b].x + margin, -BIG, BIG, BIG).contains(pts[a]):
            out.append(f"front-back:{a}:{b}")
    for left, right in PAIRS_LR:
        a, b = zones[left], zones[right]
        if exempt in (a, b) or a not in pts or b not in pts:
            continue
        if not box(-BIG, -BIG, BIG, pts[b].y - margin).contains(pts[a]):
            out.append(f"left-right:{a}:{b}")
    return sorted(out)


def kind_row(role, zone, catalog_roles):
    kind = catalog_roles[role]
    return "libero-back" if kind == "libero" else f"{kind}-{'front' if zone in FRONT else 'back'}"


def formations(system):
    roles = {r["id"]: r["kind"] for r in system["roles"]}
    out = {}
    for rot in system["rotations"]:
        k = rot["id"]
        entry = {"receive": rot["receive"], "serve": rot["serve"]}
        for phase in ("base-defense", "attack", "transition"):
            zones = court(k, False)
            entry[phase] = {role: system["switches"][phase][kind_row(role, zone, roles)]["at"] for zone, role in zones.items()}
        out[f"S{k}"] = entry
    return out


def check_catalog(system):
    problems = []
    for rot in system["rotations"]:
        k = rot["id"]
        if {int(z): r for z, r in rot["lineup"].items()} != STATES[k]:
            problems.append(f"S{k}: lineup differs from the ring simulation")
        for phase, serve in (("receive", False), ("serve", True)):
            expected = set(court(k, serve).values())
            if set(rot[phase]) != expected:
                problems.append(f"S{k} {phase}: roles {sorted(rot[phase])} differ from {sorted(expected)}")
                continue
            found = violations(rot[phase], k, MARGIN, serve)
            if found:
                problems.append(f"S{k} {phase}: {found}")
        if set(rot["why"]["receive"]) != set(rot["receive"]) or set(rot["why"]["serve"]) != set(rot["serve"]):
            problems.append(f"S{k}: explanations do not cover every role")
    return problems


def check_beach(system, courts):
    half = Polygon([(p["x"], p["z"]) for p in next(c for c in courts if c["id"] == "beach")["half"]])
    problems = []
    for rot in system["rotations"]:
        for phase in ("receive", "serve"):
            for role, p in rot[phase].items():
                if phase == "serve" and abs(p["x"]) > 8 and role == f"P{rot['id']}":
                    continue
                if not half.covers(Point(p["x"], p["z"])):
                    problems.append(f"P{rot['id']} {phase} {role} outside the court")
    for phase, slots in system["switches"].items():
        for name, slot in slots.items():
            if not half.covers(Point(slot["at"]["x"], slot["at"]["z"])):
                problems.append(f"{phase} {name} outside the court")
    return problems


def vectors(system):
    rng = random.Random(SEED)
    cases = []
    for i in range(RANDOM + JITTER):
        k = rng.randint(1, 6)
        serve = rng.random() < 0.5
        base = system["rotations"][[r["id"] for r in system["rotations"]].index(k)]
        if i < RANDOM:
            roles = sorted(court(k, serve).values())
            positions = {r: {"x": round(rng.uniform(-9.6, 0.6), 4), "z": round(rng.uniform(-5.0, 5.0), 4)} for r in roles}
        else:
            source = base["serve" if serve else "receive"]
            positions = {r: {"x": round(p["x"] + rng.uniform(-1.2, 1.2), 4), "z": round(p["z"] + rng.uniform(-1.2, 1.2), 4)} for r, p in source.items()}
        cases.append({"id": f"v{i}", "rotation": k, "serve": serve, "positions": positions, "expected": violations(positions, k, MARGIN, serve)})
    return cases


def main(check):
    five = load("🗂️catalog", "🔄️systems", "5-1", "🔣️.json")["system"]
    beach = load("🗂️catalog", "🔄️systems", "beach-2", "🔣️.json")["system"]
    courts = load("🗂️catalog", "🏟️courts", "🔣️.json")["courts"]
    problems = check_catalog(five) + check_beach(beach, courts)
    if problems:
        print("\n".join(problems))
        sys.exit(1)
    cases = vectors(five)
    doc = {
        "case": "🔄️rotation",
        "oracle": {"_tool": "shapely", "_version": shapely.__version__},
        "marginM": MARGIN,
        "seed": SEED,
        "sideOut": {str(k): ((k - 2) % 6) + 1 for k in range(1, 7)},
        "lineups": {f"S{k}": {str(z): r for z, r in STATES[k].items()} for k in range(1, 7)},
        "courtLineups": {f"S{k}": {"receive": {str(z): r for z, r in court(k, False).items()}, "serve": {str(z): r for z, r in court(k, True).items()}} for k in range(1, 7)},
        "cycle": [f"S{k}" for k in (1, 6, 5, 4, 3, 2)],
        "formations": formations(five),
        "random": cases,
        "legalShare": sum(1 for c in cases if not c["expected"]) / len(cases),
    }
    path = ROOT / "🧫️fixtures" / "🔄️rotation" / "🔣️.json"
    if check:
        same = json.loads(path.read_text(encoding="utf8")) == json.loads(json.dumps(doc))
        print("fixture up to date" if same else "fixture differs")
        sys.exit(0 if same else 1)
    path.write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf8")
    print(f"wrote {path} ({len(cases)} vectors, legal share {doc['legalShare']:.2f}, shapely {shapely.__version__})")


if __name__ == "__main__":
    main("--check" in sys.argv)

"""🎬️ Oracle of the rally module. Two independent implementations cross-check the TypeScript module.

1. Match state machine: an independent ring simulation (dict of zones, one step clockwise per side-out) of FIVB rally scoring, win by 2, deciding set, libero-free server rule (zone 1 serves), beach server alternation, side switches (beach 7/5, indoor deciding set at 8, every set end) and first-server alternation. 60 seeded random matches (indoor best of 5/3/1, beach best of 3/1) are written with the expected state and event types after every rally.
2. Choreography: reads the timelines the TypeScript test dumps to `🧫️fixtures/🎬️rally-choreo/🔣️.json` and recomputes with numpy (finite-difference speed and acceleration, ball height over the net by linear interpolation of the 60 Hz keys) and shapely (point in own half) the numbers the TypeScript test computes; the TypeScript test requires agreement.

@see ./🟦️.ts — the TypeScript test; ./🥒️.feature — the specification
Usage: python 🐍️.py [--check] (without --check the fixture is rewritten)."""
import json
import random
import sys
from pathlib import Path

import numpy as np
from shapely.geometry import LineString, Point, box

ROOT = Path(__file__).resolve().parents[2]
RING = ["S", "OH1", "MB1", "OPP", "OH2", "MB2"]
SEED, MATCHES = 20261130, 60


def lineup(k):
    return {z: RING[(z - k) % 6] for z in range(1, 7)}


def rotate(zones):
    return {((z - 1) or 6): role for z, role in zones.items()}


class Team:
    def __init__(self, indoor, k):
        self.indoor, self.k0 = indoor, k
        self.reset()

    def reset(self):
        self.zones = lineup(self.k0) if self.indoor else None
        self.beach = self.k0

    def rotate(self):
        if self.indoor:
            self.zones = rotate(self.zones)
        else:
            self.beach = 3 - self.beach

    def rotation(self):
        return next(z for z, r in self.zones.items() if r == "S") if self.indoor else self.beach

    def server(self):
        return self.zones[1] if self.indoor else f"P{self.beach}"


class Match:
    def __init__(self, indoor, best_of, first, k_home, k_away):
        self.indoor, self.best_of = indoor, best_of
        self.sets_to_win = (best_of + 1) // 2
        self.points_to_win = 25 if indoor else 21
        self.first = first
        self.team = {"home": Team(indoor, k_home), "away": Team(indoor, k_away)}
        self.serving = first
        self.set, self.pts, self.sets, self.scores = 1, {"home": 0, "away": 0}, {"home": 0, "away": 0}, []
        self.switches, self.winner = 0, None

    def deciding(self):
        return self.best_of > 1 and self.set == self.best_of

    def target(self):
        return 15 if self.deciding() else self.points_to_win

    def rally(self, w):
        o = "away" if w == "home" else "home"
        ev = ["PointAwarded"]
        self.pts[w] += 1
        if w != self.serving:
            self.serving = w
            self.team[w].rotate()
            ev += ["SideOut", "Rotated"]
        if self.pts[w] >= self.target() and self.pts[w] - self.pts[o] >= 2:
            ev.append("SetWon")
            self.sets[w] += 1
            self.scores.append(dict(self.pts))
            if self.sets[w] >= self.sets_to_win:
                self.winner = w
                ev.append("MatchWon")
            else:
                self.switches += 1
                ev += ["SidesSwitched", "SetStarted"]
                self.set += 1
                self.pts = {"home": 0, "away": 0}
                self.serving = self.first if self.set % 2 == 1 else ("away" if self.first == "home" else "home")
                for t in self.team.values():
                    t.reset()
            return ev
        total = self.pts["home"] + self.pts["away"]
        due = (self.deciding() and self.pts[w] == 8 and self.pts[o] < 8) if self.indoor else total % (5 if self.deciding() else 7) == 0
        if due:
            self.switches += 1
            ev.append("SidesSwitched")
        return ev

    def state(self):
        return {
            "set": self.set, "points": dict(self.pts), "sets": dict(self.sets), "serving": self.serving,
            "rotation": {k: t.rotation() for k, t in self.team.items()},
            "server": {"team": self.serving, "role": self.team[self.serving].server()},
            "switches": self.switches, "winner": self.winner,
            "scores": [dict(s) for s in self.scores],
        }


def matches():
    rng = random.Random(SEED)
    out = []
    for i in range(MATCHES):
        indoor = i % 3 != 2
        best_of = rng.choice([5, 5, 3, 1]) if indoor else rng.choice([3, 3, 1])
        first = rng.choice(["home", "away"])
        kh, ka = (rng.randint(1, 6), rng.randint(1, 6)) if indoor else (rng.randint(1, 2), rng.randint(1, 2))
        bias = rng.uniform(0.3, 0.7)
        m = Match(indoor, best_of, first, kh, ka)
        steps = []
        while m.winner is None and len(steps) < 600:
            w = "home" if rng.random() < bias else "away"
            ev = m.rally(w)
            steps.append({"winner": w, "events": ev, "state": m.state()})
        out.append({"id": f"match-{i:02d}", "discipline": "indoor" if indoor else "beach", "bestOf": best_of, "serving": first, "rotation": {"home": kh, "away": ka}, "steps": steps})
    return out


def choreo_checks(dump):
    out = []
    for r in dump["rallies"]:
        players = {}
        for p in r["players"]:
            k = np.array(p["keys"], dtype=float)
            t, xz = k[:, 0], k[:, 1:3]
            dt = np.diff(t)
            ok = dt > 1e-6
            v = np.linalg.norm(np.diff(xz, axis=0)[ok], axis=1) / dt[ok]
            tm = t[1:][ok]
            dtv = dt[ok]
            span = (dtv[1:] + dtv[:-1]) / 2
            good = span > 1e-3
            a = np.abs(np.linalg.norm(np.diff(np.diff(xz, axis=0)[ok] / dt[ok][:, None], axis=0), axis=1)[good] / span[good]) if len(v) > 2 else np.array([0.0])
            half = box(-20, -20, 0, 20) if p["team"] == "home" else box(0, -20, 20, 20)
            own = [bool(half.buffer(1e-6).covers(Point(x, z))) for tt, x, z in k[:, :3] if tt <= r["landingS"] and abs(z) <= r["halfWidth"] + 0.5]
            players[p["id"]] = {"maxSpeed": float(v.max()), "maxAccel": float(a.max()) if len(a) else 0.0, "ownHalf": all(own)}
        b = np.array(r["ball"], dtype=float)
        clearances = []
        for i in range(len(b) - 1):
            if b[i, 1] * b[i + 1, 1] < 0 and b[i + 1, 0] - b[i, 0] > 1e-9:
                u = -b[i, 1] / (b[i + 1, 1] - b[i, 1])
                clearances.append(float(b[i, 2] + (b[i + 1, 2] - b[i, 2]) * u - r["ballRadius"] - r["netHeight"]))
        paths = [np.asarray(p["keys"])[:, 1:3] for p in r["players"]]
        minimum_distance = float("inf")
        for i, a in enumerate(paths):
            for other in paths[i + 1:]:
                relative = a - other
                delta = np.diff(relative, axis=0)
                squares = np.sum(delta * delta, axis=1)
                u = np.divide(-np.sum(relative[:-1] * delta, axis=1), squares, out=np.zeros_like(squares), where=squares > 0)
                closest = relative[:-1] + np.clip(u, 0, 1)[:, None] * delta
                minimum_distance = min(minimum_distance, float(np.linalg.norm(closest, axis=1).min()))
        result = {"id": r["id"], "players": players, "clearances": clearances, "minimumPlayerDistance": minimum_distance}
        if r["id"] == "indoor-shuffle-passing":
            tracks = {p["id"]: np.asarray(p["keys"]) for p in r["players"]}
            a, b = tracks["home-opp"], tracks["home-mb1"]
            interval = (a[:, 0] >= 5.2) & (a[:, 0] <= 5.69)
            result["shuffleDistance"] = Point(0, 0).distance(LineString((a - b)[interval, 1:3]))
        out.append(result)
    return out


def main(check):
    path = ROOT / "🧫️fixtures" / "🎬️rally" / "🔣️.json"
    doc = {"seed": SEED, "matches": matches()}
    dump = ROOT / "🧫️fixtures" / "🎬️rally-choreo" / "🔣️.json"
    if dump.exists():
        doc["choreo"] = choreo_checks(json.loads(dump.read_text(encoding="utf8")))
    text = json.dumps(doc, ensure_ascii=False, separators=(",", ":")) + "\n"
    if check:
        print("fixture up to date" if path.exists() and path.read_text(encoding="utf8") == text else "fixture differs")
        return
    path.write_text(text, encoding="utf8")
    print(f"wrote {len(doc['matches'])} matches, {len(doc.get('choreo', []))} choreography checks")


if __name__ == "__main__":
    main("--check" in sys.argv)

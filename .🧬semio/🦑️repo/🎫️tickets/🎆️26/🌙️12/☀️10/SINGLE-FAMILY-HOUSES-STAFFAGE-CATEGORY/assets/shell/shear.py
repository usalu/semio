"""✂️ Whether the bridge walls carry their shear with their windows in place: the mesh as stirrups and hangers, the concrete struts, the chords above and below every window and the posts between windows; read from the finished houses (`python3 shear.py <house.json>…`). Preliminary design values after EN 1992-1-1, no code verification (python3, stdlib only).

@see ./stability.py
@see https://en.wikipedia.org/wiki/Vierendeel_bridge
"""
import json
import math
import sys
from collections import namedtuple

import deck
import stability

STEEL = 435e6
"""🔩️ Design strength of B500B, Pa."""

WEB = 2 * stability.SKIN
"""🧱️ Concrete width of one bridge wall, both skins together, metres."""

MESH = {"Q188A": 1.88e-4, "Q257A": 2.57e-4, "Q335A": 3.35e-4, "Q424A": 4.24e-4}
"""🕸️ Steel of a mesh in each direction, m2 per metre of one skin."""

STRUT = 0.6 * (1 - 30 / 250) * stability.CONCRETE_F
"""🪨️ Strength of the concrete struts between cracks of C30/37, Pa."""

HANGS, EDGE = 0.5, 0.05
"""🪝️ Share of the load that hangs in the lower part of the wall, and distance of the trimming bars from the edge of an opening, metres."""

Wall = namedtuple("Wall", "case panel support tip low", defaults=(None,))
"""🌉️ One bridge wall of a cantilever: its case, the prefix of the solids that hold its openings, and where along them the support and the tip lie, and the height of the soffit where the solid does not end with the beam, metres."""

WALLS = [
    Wall("slope", "west-wall-inner-skin", 0.0, 10.0), Wall("slope", "east-wall-inner-skin", 0.0, 10.0),
    Wall("twin", "bridge-wall-east-inner-skin", 2.84, 9.84), Wall("twin", "bridge-wall-west-inner-skin", 2.84, 9.84),
    Wall("twin", "bridge-wall-east-inner-skin", -8.16, -12.16), Wall("twin", "bridge-wall-west-inner-skin", -8.16, -12.16),
    Wall("garden", "n-bar-inner-skin", 14.0, 19.0, 0.225), Wall("garden", "s-bar-inner-skin", 14.0, 19.0, 0.225),
    Wall("courtyard", "wall-east-leg-court-inner-skin-cheek", 0.0, 4.0), Wall("courtyard", "wall-east-inner-skin-cheek", 0.0, 4.0),
    Wall("stacked top box", "top-s-inner-skin", 7.6, 0.0), Wall("stacked middle box", "middle-s-inner-skin", 12.1, 17.1), Wall("stacked middle box", "middle-n-inner-skin", 5.0, 0.0),
    Wall("street", "wall-east-inner-skin", 20.0, 24.0), Wall("street", "wall-west-inner-skin", 20.0, 24.0),
    Wall("hillside top", "top-wall-east", -9.0, -15.0), Wall("hillside top", "top-wall-west", -9.0, -15.0),
    Wall("hillside upper", "upper-wall-east", -6.0, -15.0), Wall("hillside upper", "upper-wall-west", -6.0, -15.0),
    Wall("hillside ground", "ground-wall-east", -3.0, -15.0), Wall("hillside ground", "ground-wall-west", -3.0, -15.0),
    Wall("corner", "north-lining", 15.37, 23.37), Wall("corner", "south-lining", 11.35, 19.35),
]

MESHES = {"corner": "Q335A"}
"""🕸️ Meshes heavier than Q188A, by case."""

CASES = {c.id: c for c in stability.CASES}

Window = namedtuple("Window", "a b below head width")
"""🪟️ An opening of a bridge wall: from and to along the wall, counted from the support; wall left below and above it; its width, metres."""


def web(steel, z, extra=0.0):
    """🪜️ Shear a web of the lever arm `z` carries, N, with `steel` m2/m of stirrups of which `extra` N/m hang loads up: the best angle of the struts between 45 and 22 degrees."""
    free = max(0.0, steel - extra / STEEL)
    return max(min(free * STEEL * z * cot, WEB * z * STRUT / (cot + 1 / cot)) for cot in (1 + 0.05 * n for n in range(31)))


def strut(z):
    """🪨️ Largest shear the struts can carry at 45 degrees, N."""
    return WEB * z * STRUT / 2


def windows(asset, wall):
    """🪟️ The openings of a bridge wall within its cantilever, in the order from support to tip."""
    case, sign = CASES[wall.case], 1 if wall.tip > wall.support else -1
    reach, found = abs(wall.tip - wall.support), []
    top = None
    for s in asset["volumes"]["50"]["body"]:
        if not (s["id"] == wall.panel or wall.panel.endswith("lining") and s["id"].startswith(wall.panel)) or not s.get("holes"):
            continue
        u, v = (0, 1) if s["plane"] == "xy" else (1, 0)
        lining = wall.panel.endswith("lining")
        top = 3.0 if lining else max(p[v] for p in s["profile"])
        for h in s["holes"]:
            ends = sorted(sign * (p[u] - wall.support) for p in h)
            if ends[-1] > 1e-6 and ends[0] < reach:
                found.append((ends[0], ends[-1], min(p[v] for p in h), max(p[v] for p in h)))
    low = (top or 0.0) - case.depth if wall.low is None else wall.low
    return [Window(a, b, y0 - low, case.depth - (y1 - low), b - a) for a, b, y0, y1 in sorted(found) if y1 > low]


def forces(case):
    """🏗️ Design line load of one bridge wall, N/m."""
    return stability.moment(case) / case.reach ** 2


def check(case, openings, mesh):
    """🔍️ The use of every resistance of one bridge wall (1 is full), and the steel its openings need along each edge, m2."""
    line, steel = forces(case), 2 * MESH[mesh]
    z, hung = 0.9 * (case.depth - 0.3), HANGS * line
    use = {"struts at the support": line * case.reach / strut(z), "mesh": line * max(0.0, case.reach - 0.9 * case.depth) / web(steel, z, hung)}
    trim = 0.0
    shear = lambda x: line * max(0.0, case.reach - x)
    for w in openings:
        at, chords = max(w.a, 0.0), [h for h in (w.below, w.head) if h > 0.3]
        share = [h ** 2 / sum(c ** 2 for c in chords) for h in chords]
        for h, part in zip(chords, share):
            arm = 0.9 * (h - EDGE)
            use["chords at windows"] = max(use.get("chords at windows", 0), shear(at) * part / web(steel, arm, hung))
            trim = max(trim, shear(at) * part * w.width / 2 / (arm * STEEL))
        moment = line * max(0.0, case.reach - at) ** 2 / 2
        use["compression below windows"] = max(use.get("compression below windows", 0), moment / z / (WEB * min(w.below, case.depth / 2)) / stability.CONCRETE_F if w.below > 0.05 else 9.9)
    for a, b in zip(openings, openings[1:]):
        post, pitch = b.a - a.b, (a.width + b.width) / 2 + b.a - a.b
        if 0 < post < 2.0:
            use["posts"] = max(use.get("posts", 0), shear(a.a) * pitch / z / web(steel, post))
    return use, trim


def report(assets):
    """📋️ All bridge walls as a Markdown table, and whether all of them hold."""
    rows, holds = ["| cantilever | wall | windows | mesh per skin | struts | mesh | chords at windows | below windows | posts | steel per window edge cm2 |", "|---|---|---|---|---|---|---|---|---|---|"], True
    for wall in WALLS:
        case = CASES[wall.case]
        if case.house not in assets:
            continue
        found, mesh = windows(assets[case.house], wall), MESHES.get(case.id, "Q188A")
        use, trim = check(case, found, mesh)
        holds &= max(use.values()) <= 1
        cell = lambda name: f"{use[name]:.2f}" if name in use else "–"
        rows.append(f"| {case.id} | {wall.panel} | {len(found)} | {mesh} | {cell('struts at the support')} | {cell('mesh')} | {cell('chords at windows')} | {cell('compression below windows')} | {cell('posts')} | {trim * 1e4:.1f} |")
    return "\n".join(rows), holds


def rod(trim):
    """🪝️ Diameter in mm of the bar each skin needs along an edge of the windows, for `trim` m2 in both skins together."""
    return next(d for d in (8, 10, 12, 14, 16) if 2 * math.pi * (d / 1000) ** 2 / 4 >= trim)


def set_note(document, house):
    """🗒️ Adds to a finished house what the check of its walls and decks gives, in English and German; stops where one does not hold."""
    asset = document["asset"]
    found = [(wall, *check(CASES[wall.case], windows(asset, wall), MESHES.get(wall.case, "Q188A"))) for wall in WALLS if CASES[wall.case].house == house]
    decks = [d for d in deck.DECKS if d.house == house]
    most, bar = max(max(use.values()) for _, use, _ in found), rod(max(trim for *_, trim in found))
    assert most <= 1 and not [f for d in decks for f in deck.faults(d)], (house, most, [(d.id, deck.faults(d)) for d in decks])
    mesh = MESHES.get(found[0][0].case, "Q188A")
    sport, rooms = ([f"{deck.frequency(d):.0f}" for d in decks if d.limit == limit] for limit in (deck.SPORT, deck.ROOM))
    en = " and ".join([f"the sports roof at about {f} Hz" for f in sport] + [f"the floors at about {f} Hz" for f in rooms])
    de = " und ".join([f"das Sportdach mit etwa {f} Hz" for f in sport] + [f"die Decken mit etwa {f} Hz" for f in rooms])
    asset["structure"]["assumptions"].append({
        "en": f"Preliminary check with the windows in place: the cantilevering bridge walls carry their shear with the mesh {mesh} of both skins as stirrups and hangers; struts, the wall above and below each window and the posts between them are used to at most {most * 100:.0f} %. Along each edge of these windows lies one bar of {bar} mm per skin. Under the frequent load the lower skins of the decks stay uncracked; the longest spans vibrate freely: {en}. Fire resistance and fatigue are not checked.",
        "de": f"Vornachweis mit den Fenstern: Die auskragenden Brückenwände tragen ihre Querkraft mit der Matte {mesh} beider Schalen als Bügel und Aufhängung; Druckstreben, die Wand über und unter jedem Fenster und die Pfosten dazwischen sind zu höchstens {most * 100:.0f} % ausgenutzt. An jedem Rand dieser Fenster liegt je Schale ein Stab {bar} mm. Unter der häufigen Last bleiben die unteren Schalen der Decken ungerissen; die weitesten Felder schwingen frei: {de}. Feuerwiderstand und Ermüdung sind nicht nachgewiesen.",
    })
    return document


if __name__ == "__main__":
    text, holds = report({a["id"]: a for a in (json.load(open(f, encoding="utf-8"))["asset"] for f in sys.argv[1:])})
    print(text)
    sys.exit(0 if holds else 1)

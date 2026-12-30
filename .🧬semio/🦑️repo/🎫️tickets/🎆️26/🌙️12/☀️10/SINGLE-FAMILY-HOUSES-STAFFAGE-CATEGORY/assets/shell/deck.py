"""🏀️ Whether floors and sports roofs stay stiff: tension in the lower skin under the frequent load, the first natural frequency of the sandwich with its lattice girders, and the grip of the girders in the skins (`python3 deck.py`). Preliminary values after EN 1990 and EN 1992-1-1, no code verification (python3, stdlib only).

@see ./stability.py
@see https://en.wikipedia.org/wiki/Sandwich_theory
"""
import math
from collections import namedtuple

import stability

DYNAMIC_E, TENSION = 36e9, 2.9e6
"""🪨️ Stiffness of uncracked C30/37 under short loads and its mean tensile strength, Pa."""

EPS_G = 2.2e6
"""☁️ Shear stiffness of EPS 150 under short loads, Pa."""

SPORT, ROOM = 7.5, 5.0
"""🎵️ Least natural frequency of a deck for sports and of a floor of rooms, Hz (CEB Bulletin 209 for the first)."""

STEEL_E, BOND = 200e9, 0.5
"""🔩️ Stiffness of steel, Pa, and share of the concrete between cracks that still helps under repeated load."""

Deck = namedtuple("Deck", "id house span arm permanent imposed frequent steel limit")
"""🍞️ One deck: clear span and distance of the middle planes of its skins in metres, permanent and imposed load in N/m2, frequent share of the imposed load, steel of the lower skin in m2/m, least frequency in Hz."""

DECKS = [
    Deck("corner, football roof", "corner-football-house", 7.2, 0.41, 4.7e3, 5e3, 0.7, 7.1e-4, SPORT),
    Deck("corner, floors", "corner-football-house", 7.2, 0.32, 4.4e3, 2e3, 0.5, 1.9e-4, ROOM),
    Deck("street, basketball roof", "street-court-house", 8.2, 0.41, 4.7e3, 5e3, 0.7, 9.7e-4, SPORT),
    Deck("hillside, badminton roof", "hillside-badminton-house", 8.2, 0.41, 4.7e3, 5e3, 0.7, 7.1e-4, SPORT),
    Deck("hillside, floors", "hillside-badminton-house", 8.2, 0.27, 4.4e3, 2e3, 0.5, 5.0e-4, ROOM),
    Deck("street, floors", "street-court-house", 8.2, 0.27, 4.4e3, 2e3, 0.5, 9.7e-4, ROOM),
    Deck("stacked, floors", "stacked-box-house", 8.2, 0.27, 4.4e3, 2e3, 0.5, 5.0e-4, ROOM),
    Deck("twin, floors", "twin-cantilever-house", 6.2, 0.27, 4.4e3, 2e3, 0.5, 1.9e-4, ROOM),
    Deck("courtyard, floors", "courtyard-pool-house", 6.7, 0.41, 4.4e3, 2e3, 0.5, 1.9e-4, ROOM),
    Deck("garden, floors", "garden-veranda-house", 5.5, 0.27, 4.4e3, 2e3, 0.5, 1.9e-4, ROOM),
    Deck("slope, floors", "slope-cantilever-house", 5.2, 0.27, 4.4e3, 2e3, 0.5, 1.9e-4, ROOM),
]


def girders(deck):
    """🪜️ Spacing and diameter of the lattice girders the house has, metres."""
    plate = next(p for p in stability.PLATES if p.house == deck.house)
    return stability.girder(plate.load * plate.span / 2, plate.arm)


def tension(deck):
    """🧲️ Tension in the lower skin under the frequent load, Pa, if it is not cracked."""
    return (deck.permanent + deck.frequent * deck.imposed) * deck.span ** 2 / 8 / deck.arm / stability.SKIN


def bending(deck):
    """📐️ Bending stiffness of a metre of deck, Nm2/m: both skins, or past the tensile strength the mean of cracked and whole stretches."""
    skin = DYNAMIC_E * stability.SKIN
    whole = skin * deck.arm ** 2 / 2
    pull = tension(deck)
    if pull <= TENSION:
        return whole
    bars = STEEL_E * deck.steel
    cracked = skin * bars / (skin + bars) * deck.arm ** 2
    share = 1 - BOND * (TENSION / pull) ** 2
    return 1 / (share / cracked + (1 - share) / whole)


def shear(deck, pitch=0.4):
    """✂️ Shear stiffness of a metre of deck, N/m: the stretching diagonals and the EPS."""
    spacing, diameter = girders(deck)
    core = deck.arm - stability.SKIN
    lean = math.atan2(core, pitch / 2)
    return stability.FIBRE_E * math.pi * diameter ** 2 / 4 * math.sin(lean) ** 2 * math.cos(lean) / spacing + EPS_G * deck.arm ** 2 / core


def frequency(deck):
    """🎵️ First natural frequency of the deck under its permanent load, Hz, from the sag of its middle."""
    sag = deck.permanent * (5 * deck.span ** 4 / 384 / bending(deck) + deck.span ** 2 / 8 / shear(deck))
    return math.pi / 2 * math.sqrt(9.81 * 5 / 384 / sag)


def grip(deck, pitch=0.4, hold=0.05):
    """🪝️ Pressure of the bends of a girder on the concrete of a skin, over what the confined concrete takes: the bends run round the bars of the mesh and hand over the shear of one pitch."""
    plate = next(p for p in stability.PLATES if p.house == deck.house)
    spacing, diameter = girders(deck)
    return plate.load * plate.span / 2 * spacing * pitch / plate.arm / (diameter * hold) / (3 * stability.CONCRETE_F)


def faults(deck):
    """🔍️ What keeps a deck from being stiff enough."""
    return [name for name, holds in {"cracks": tension(deck) <= TENSION, "frequency": frequency(deck) >= deck.limit, "grip of the girders": grip(deck) <= 1}.items() if not holds]


def table():
    """📋️ All decks as a Markdown table."""
    rows = ["| deck | span m | tension in the lower skin N/mm2 | state | natural frequency Hz | wanted Hz | grip of the girders | faults |", "|---|---|---|---|---|---|---|---|"]
    for d in DECKS:
        rows.append(f"| {d.id} | {d.span} | {tension(d) / 1e6:.1f} | {'whole' if tension(d) <= TENSION else 'cracked'} | {frequency(d):.1f} | {d.limit} | {grip(d):.2f} | {', '.join(faults(d)) or 'none'} |")
    return "\n".join(rows)


if __name__ == "__main__":
    print(table())
    raise SystemExit(any(faults(d) for d in DECKS))

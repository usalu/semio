"""🏋️ Whether the thin skins keep their place under load: buckling of the tied skins under the cantilever support and in the compressed chord, wrinkling between the ties, and the lattice girders that carry the shear between the two skins of a slab, all ties of glass fibre. Preliminary design values after EN 1992-1-1, no code verification; run `python3 stability.py` for the table (python3, stdlib only).

@see ./shell.py
@see https://en.wikipedia.org/wiki/Sandwich_theory
"""
import math
from collections import namedtuple

SKIN, CORE = 0.06, 0.28
LEVER = CORE + SKIN
"""📏️ A skin, the EPS between the skins and the distance of their middle planes, metres."""

HEIGHT, SAFE = 2.8, 3.0
"""🧍️ Clear height of a storey in metres and the least ratio of buckling load to design load."""

CONCRETE_E, CONCRETE_F = 33e9 * 0.35, 0.85 * 30e6 / 1.5
"""🪨️ Stiffness of cracked and creeping C30/37 (35 % of 33 GPa) and its design strength, Pa."""

EPS_E, EPS_G = 5e6 / 3, 2.2e6 / 3
"""☁️ Long-term stiffness of EPS 150, Pa: a third of the short-term value."""

FIBRE_E, FIBRE_F = 50e9, 300e6
"""🧵️ Stiffness and long-term design strength of glass-fibre reinforced plastic, Pa: it conducts next to no heat (0.7 W/mK), so the ties leave the U-values of walls and roofs as they are."""

PIN_D, PIN_N, PIN_LEAN = 0.012, 16, math.radians(60)
"""📌️ Glass-fibre pins through the EPS of a wall: diameter in metres, number per square metre, angle to the skins; they lean in crossing pairs, half of them along the height, half along the length."""

BEARING = 3.0
"""🧱️ Developed length of skin pair that takes the support force, metres: 2 m of the wall below and 1 m of the wall that joins it."""

Case = namedtuple("Case", "id house permanent imposed depth bars diameter reach back floor")
"""🏠️ One cantilever: both bridge walls together, characteristic moments over the support in Nm, depth of the wall beam, bars per wall and their diameter in mm, reach and back span in metres, depth of the floor from soffit to the top of its upper skin."""

CASES = [
    Case("slope", "slope-cantilever-house", 3.65e6, 1.04e6, 3.70, 8, 20, 10.0, 8.0, 0.39),
    Case("twin", "twin-cantilever-house", 1.86e6, 0.91e6, 3.97, 8, 16, 7.0, 11.0, 0.48),
    Case("garden", "garden-veranda-house", 1.155e6, 0.458e6, 3.75, 8, 12, 5.0, 14.0, 0.44),
    Case("courtyard", "courtyard-pool-house", 0.584e6, 0.270e6, 4.05, 4, 12, 4.0, 9.0, 0.44),
    Case("stacked top box", "stacked-box-house", 2.124e6, 0.345e6, 3.50, 8, 16, 7.6, 9.0, 0.33),
    Case("stacked middle box", "stacked-box-house", 0.877e6, 0.453e6, 3.50, 8, 12, 5.0, 12.0, 0.33),
    Case("street", "street-court-house", 0.776e6, 0.508e6, 4.05, 6, 12, 4.0, 16.0, 0.33),
    Case("hillside top", "hillside-badminton-house", 1.867e6, 1.134e6, 3.99, 8, 20, 6.0, 14.5, 0.33),
    Case("hillside upper", "hillside-badminton-house", 4.010e6, 2.367e6, 6.99, 8, 20, 9.0, 11.5, 0.33),
    Case("hillside ground", "hillside-badminton-house", 6.705e6, 3.798e6, 9.99, 8, 20, 12.0, 8.5, 0.33),
    Case("corner", "corner-football-house", 5.741e6, 3.794e6, 5.10, 8, 25, 8.0, 13.36, 0.58),
]

Plate = namedtuple("Plate", "house span load arm")
"""🍞️ The slab of a house with the largest shear: clear span in metres, design load in N/m2, distance of the middle planes of its skins."""

PLATES = [
    Plate("slope-cantilever-house", 5.2, 10e3, 0.27),
    Plate("twin-cantilever-house", 6.2, 12e3, 0.27),
    Plate("garden-veranda-house", 5.5, 12e3, 0.27),
    Plate("courtyard-pool-house", 6.7, 12e3, 0.27),
    Plate("stacked-box-house", 8.2, 10e3, 0.27),
    Plate("street-court-house", 8.2, 13.6e3, 0.27),
    Plate("hillside-badminton-house", 8.2, 13.6e3, 0.27),
    Plate("corner-football-house", 7.2, 13.0e3, 0.41),
]


def bending():
    """📐️ Bending stiffness of a metre of wall out of its plane, Nm2/m."""
    return CONCRETE_E * (2 * SKIN * (LEVER / 2) ** 2 + 2 * SKIN ** 3 / 12)


def skin_bending():
    """📐️ Bending stiffness of a metre of one skin, Nm2/m."""
    return CONCRETE_E * SKIN ** 3 / 12


def pin_shear():
    """📌️ Shear stiffness the pins of one direction give the core, Pa: they stretch by the shear times sine and cosine of their lean."""
    return PIN_N / 2 * FIBRE_E * math.pi * PIN_D ** 2 / 4 * math.sin(PIN_LEAN) * math.cos(PIN_LEAN) ** 2


def pin_bed():
    """🛏️ Stiffness of the bed all pins give a skin against moving out of its plane, N/m3."""
    return PIN_N * FIBRE_E * math.pi * PIN_D ** 2 / 4 * math.sin(PIN_LEAN) ** 3 / CORE


def column(height, core_shear):
    """🧍️ Buckling load of a metre of wall between two floors, N/m, from the bending of the pair of skins and the shear of its core."""
    euler, shear = math.pi ** 2 * bending() / height ** 2, core_shear * LEVER ** 2 / CORE
    return euler * shear / (euler + shear)


def wrinkling():
    """〰️ Stress at which one skin buckles in short waves on the bed of the pins, Pa."""
    return 2 * math.sqrt(skin_bending() * pin_bed()) / SKIN


def moment(case):
    """🏗️ Design moment of both bridge walls over the support, Nm."""
    return 1.35 * case.permanent + 1.5 * case.imposed


def support(case):
    """🧱️ Design force per metre of wall under the support of one bridge wall, N/m, and the stress in its skins, Pa: load of the cantilever, its lever on the back span and half of the back span."""
    m = moment(case)
    line = 2 * m / case.reach ** 2
    force = (line * case.reach + m / case.back + line * case.back / 2) / 2 / BEARING
    return force, force / (2 * SKIN)


def chord_stress(m, depth, bars, diameter, ratio=15):
    """🗜️ Depth of the compressed zone of the cracked wall beam, metres, and the stress at its lower edge, Pa, with the bars of both walls in tension."""
    b, d, steel = 4 * SKIN, depth - 0.3, 2 * bars * math.pi * (diameter / 1000) ** 2 / 4 * ratio
    x = (-steel + math.sqrt(steel ** 2 + 2 * b * steel * d)) / b
    return x, 2 * m / (b * x * (d - x / 3))


def chord_ratio(case):
    """🗜️ Buckling load of the tied skins over the force at the upper edge of the slab that holds the lowest strip of the chord."""
    x, stress = chord_stress(moment(case), case.depth, case.bars, case.diameter)
    return column(HEIGHT, EPS_G + pin_shear()) / (stress * (1 - case.floor / x) * 2 * SKIN)


def lattice(start, end, low, high, thickness, pitch=0.4):
    """🪜️ Outline of the diagonals of one lattice girder between two skins, as one zigzag band of the given thickness: (station, height) points from `start` to `end`, a whole number of pitches."""
    count = 2 * max(1, round((end - start) / pitch))
    step = (end - start) / count
    rise = math.sqrt((high - low) ** 2 + step ** 2) / step * thickness / 2
    line = [(start + n * step, high - rise if n % 2 else low + rise) for n in range(count + 1)]
    return [(u, v - rise) for u, v in line] + [(u, v + rise) for u, v in reversed(line)]


def girder_force(shear, arm, spacing, pitch=0.4):
    """📐️ Force in a diagonal of a lattice girder, N, from the shear of a metre of slab in N/m."""
    return shear * spacing / math.sin(math.atan2(arm, pitch / 2))


def girder_limit(diameter, arm):
    """📏️ What a diagonal takes, N: its strength, or buckling in the EPS that beds it."""
    r = diameter / 2
    return min(math.pi * r ** 2 * FIBRE_F, 2 * math.sqrt(EPS_E * FIBRE_E * math.pi * r ** 4 / 4) / 1.35)


def girder(shear, arm):
    """🪜️ Spacing in metres and diameter of the diagonals of the lightest lattice girders that carry the shear between the skins of a slab, N/m."""
    for diameter in (0.012, 0.014, 0.016, 0.018, 0.020, 0.022):
        for spacing in (0.6, 0.5, 0.4):
            if girder_force(shear, arm, spacing) <= girder_limit(diameter, arm):
                return spacing, diameter
    raise ValueError(f"{shear / 1e3:.0f} kN/m ask for a concrete rib")


def faults(case):
    """🔍️ What keeps the skins of a cantilever from being safe against crushing and buckling."""
    force, stress = support(case)
    edge = chord_stress(moment(case), case.depth, case.bars, case.diameter)[1]
    checks = {
        "crushing under the support": stress <= CONCRETE_F,
        "crushing of the chord": edge <= CONCRETE_F,
        "buckling under the support": column(HEIGHT, EPS_G + pin_shear()) / force >= SAFE,
        "buckling of the chord": chord_ratio(case) >= SAFE,
        "wrinkling": wrinkling() / max(stress, edge) >= SAFE,
    }
    return [name for name, holds in checks.items() if not holds]


def note(house):
    """🗒️ The sentence on ties and stability a house carries among its structural assumptions, English and German."""
    cases, plate = [c for c in CASES if c.house == house], next(p for p in PLATES if p.house == house)
    assert not [f for c in cases for f in faults(c)]
    spacing, diameter = girder(plate.load * plate.span / 2, plate.arm)
    under = min(column(HEIGHT, EPS_G + pin_shear()) / support(c)[0] for c in cases)
    edge = min(chord_ratio(c) for c in cases)
    comma = lambda v: f"{v:.1f}".replace(".", ",")
    return {
        "en": f"The two skins are tied through the EPS so that they act together and cannot buckle: in the walls glass-fibre pins of {PIN_D * 1000:.0f} mm, {PIN_N} per m2 in crossing pairs, in floors and roof lattice girders with glass-fibre diagonals of {diameter * 1000:.0f} mm every {spacing:.1f} m. By a preliminary check with cracked concrete and long-term EPS the tied skins buckle at {under:.1f} times the design force under the support of the cantilever and at {edge:.1f} times that of the compressed chord; EPS alone would not hold them.",
        "de": f"Die beiden Schalen sind durch das EPS verbunden, damit sie zusammenwirken und nicht ausknicken: in den Wänden Glasfaserstifte {PIN_D * 1000:.0f} mm, {PIN_N} je m2 in gekreuzten Paaren, in Decken und Dach Gitterträger mit Glasfaserdiagonalen {diameter * 1000:.0f} mm alle {comma(spacing)} m. Nach einem Vornachweis mit gerissenem Beton und Langzeitwerten des EPS knicken die verbundenen Schalen beim {comma(under)}-fachen der Bemessungskraft unter dem Auflager der Auskragung und beim {comma(edge)}-fachen im gedrückten Gurt; EPS allein hielte sie nicht.",
    }


def table():
    """📋️ All cantilevers and slabs as two Markdown tables."""
    bare, tied = column(HEIGHT, EPS_G), column(HEIGHT, EPS_G + pin_shear())
    rows = [f"Buckling load of a wall: {bare / 1e6:.2f} MN/m with EPS alone, {tied / 1e6:.2f} MN/m with pins; wrinkling at {wrinkling() / 1e6:.0f} N/mm2.", "", "| cantilever | force under support MN/m | stress N/mm2 | buckling, EPS alone | buckling, tied | chord stress N/mm2 | chord, tied | faults |", "|---|---|---|---|---|---|---|---|"]
    for c in CASES:
        force, stress = support(c)
        rows.append(f"| {c.id} | {force / 1e6:.2f} | {stress / 1e6:.1f} | {bare / force:.2f} | {tied / force:.1f} | {chord_stress(moment(c), c.depth, c.bars, c.diameter)[1] / 1e6:.1f} | {chord_ratio(c):.1f} | {', '.join(faults(c)) or 'none'} |")
    rows += ["", "| slab | span m | shear kN/m | lattice girders |", "|---|---|---|---|"]
    for p in PLATES:
        shear = p.load * p.span / 2
        try:
            spacing, diameter = girder(shear, p.arm)
            found = f"{diameter * 1000:.0f} mm every {spacing} m"
        except ValueError as error:
            found = str(error)
        rows.append(f"| {p.house} | {p.span} | {shear / 1e3:.0f} | {found} |")
    return "\n".join(rows)


if __name__ == "__main__":
    print(table())

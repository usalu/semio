"""🧭 Independent EN 1992-1-1 member families beyond flexure and shear: torsion with the thin-walled section (6.3.1, 6.3.2: T_Rd,max, links and longitudinal steel of Eq. 6.28, combined torsion and shear Eq. 6.29) and the three-node strut-and-tie model of a deep beam (6.5.2 to 6.5.4, 5.3.1(3): tie, strut, support node CCT and load node CCC). Written from the clauses and the strut-and-tie geometry in `📐️specs/en1992-target.md` (ST-01..ST-04, T-01..T-04); the truss is solved by the method of joints, the second method (`--self-check`) is a least-squares equilibrium solve with numpy and the thin-walled geometry of an inward mitre buffer with shapely. Units inside: N, mm, MPa."""

import json
import math
from pathlib import Path

import numpy as np
from shapely.geometry import box

DEEP_BEAM_RATIO = 3.0
_REGISTRY = next(parent / "⚖️compliance" / "📜️annex-and-tables" / "🔖️ndp" / "🔣️.json" for parent in Path(__file__).resolve().parents if (parent / "⚖️compliance" / "📜️annex-and-tables" / "🔖️ndp" / "🔣️.json").is_file())
_VERIFIED = {row["id"] for row in json.load(open(_REGISTRY, encoding="utf8"))["entries"] if row["status"] == "verified"}


def basis(row_id, utilization, cited):
    """🚧 The row as the kernel reports it: a pass that cites a registry row which is not double-keyed is `unverifiedBasis`, a failure stays a failure, a row that cites nothing is a plain pass."""
    unverified = utilization <= 1.0 + 1e-9 and any(i not in _VERIFIED for i in cited)
    return (row_id, utilization, {"status": "unverifiedBasis"}) if unverified else (row_id, utilization)

T_MIN_WALL = lambda cover, link, phi_l: 2.0 * (cover + link + phi_l / 2.0)


def torsion_wall(b, h, cover, link, phi_l):
    """🌀 t_ef = max(A/u, 2 (c + phi_link + phi_l/2)) (6.3.2(1): edge to centre of the bar, the nominal cover reaches the link), A_k and u_k of the mid-line of the wall of a rectangle (mm)."""
    t = max(b * h / (2.0 * (b + h)), T_MIN_WALL(cover, link, phi_l))
    t = min(t, 0.999 * min(b, h) / 2.0)
    return t, (b - t) * (h - t), 2.0 * ((b - t) + (h - t))


def strut_nu(p, fck):
    """🧱 ν of 6.2.3(103): 0.6 (1 - fck / 250), DE 0.75 min(1.1 - fck / 500, 1), for torsion 0.525 instead of 0.75."""
    return p["nu_de"] * min(1.1 - fck / 500.0, 1.0) if p["nu_de"] else 0.6 * (1.0 - fck / 250.0)


def torsion_rows(member, p, fck, fyk, bw, d, a_tension, a_compression, uls_t, uls_v, bending, cot, stirrups):
    """🌀 `torsion`, `torsion-links`, `torsion-longitudinal`, `torsion-longitudinal-compression` and `interaction` rows of a member with a torsion moment; only a failed `torsion` row when cover and bars leave no closed ring in the section."""
    mid = member["id"]
    b, h, cover = member["width"] * 1e3, member["height"] * 1e3, member["cover"] * 1e3
    phi_l = max((layer["diameter"] * 1e3 for layer in member["longitudinal"]), default=0.0)
    link = stirrups["diameter"] * 1e3 if stirrups else 0.0
    if T_MIN_WALL(cover, link, phi_l) >= min(b, h):
        return [basis(f"en1992.6.3.torsion.{mid}", abs(uls_t), ("ndp.en1992.t-04.1",))]
    t, a_k, u_k = torsion_wall(b, h, cover, link, phi_l)
    fcd, fyd, nu = p["alpha_cc"] * fck / p["gamma_c"], fyk / p["gamma_s"], strut_nu(p, fck)
    nu_t = 0.525 / 0.75 * nu if p["nu_de"] else nu
    t_ed = abs(uls_t) * 1e3
    t_rd = lambda c: 2.0 * nu_t * fcd * a_k * t * c / (1.0 + c * c)
    cited = ("ndp.en1992.t-04.1",)
    rows = [basis(f"en1992.6.3.torsion.{mid}", t_ed / max(t_rd(1.0), 1.0), cited)]
    z = 0.9 * d
    if stirrups and stirrups["spacing"] > 0 and stirrups["diameter"] > 0 and stirrups["legs"] > 0:
        leg = math.pi * (stirrups["diameter"] * 500.0) ** 2 / (stirrups["spacing"] * 1e3)
        shear_share = abs(uls_v) / (z * fyd * cot) / stirrups["legs"]
        rows.append(basis(f"en1992.6.3.torsion-links.{mid}", t_ed / (2.0 * a_k * fyd * cot) / max(leg - shear_share, 1e-9), cited))
    else:
        rows.append((f"en1992.6.3.torsion-links.{mid}", 0.0, {"status": "fail"}))
    asl = t_ed * u_k * cot / (2.0 * a_k * fyd)
    rows += [
        basis(f"en1992.6.3.torsion-longitudinal.{mid}", (a_tension * bending + 0.5 * asl) / max(a_tension, 1e-3), cited),
        basis(f"en1992.6.3.torsion-longitudinal-compression.{mid}", 0.5 * asl / max(a_compression, 1e-3), cited),
    ]
    v_rd_max = bw * z * nu * fcd / (cot + 1.0 / cot)
    rows.append(basis(f"en1992.6.3.interaction.{mid}", t_ed / t_rd(cot) + abs(uls_v) / v_rd_max, cited))
    return rows


def truss(span, height, effective_depth, load):
    """🕸️ The three-node truss of a deep beam (mm, N): supports at 0.15 h from the ends, tie at the effective depth (0.1 h above the bottom without one), top node at mid-span 0.1 h below the top. Returns the tie force (tension positive), the strut force (compression positive) and the strut angle."""
    z_tie = height / 2.0 - effective_depth if 0.0 < effective_depth < height else -height / 2.0 + 0.1 * height
    x_a, z_c = 0.15 * height, height / 2.0 - 0.1 * height
    theta = math.atan2(z_c - z_tie, span / 2.0 - x_a)
    strut = load / (2.0 * math.sin(theta))
    return strut * math.cos(theta), strut, theta


def strut_and_tie_rows(member, p, fck, fyk, uls_v, a_tension, d):
    """🕸️ `tie`, `strut`, `node-cct` and `node-ccc` rows of a beam with span at most 3 h; strut and nodes need the bearing plate width a (an unverified basis without)."""
    mid = member["id"]
    span, height = member["span"] * 1e3, member["height"] * 1e3
    load = 2.0 * abs(uls_v)
    if member["kind"] != "Beam" or span <= 0 or height <= 0 or span / height > DEEP_BEAM_RATIO or load <= 0:
        return []
    tie, strut, theta = truss(span, height, d, load)
    if tie <= 0:
        return []
    tied = basis(f"en1992.6.5.tie.{mid}", tie / (fyk / p["gamma_s"]) / max(a_tension, 1e-9), ("ndp.en1990.gG_sup.str.A1", "ndp.en1990.gQ.str.A1"))
    rows = [{"id": tied[0], "utilization": tied[1], **(tied[2] if len(tied) > 2 else {})}]
    plate = member["bearingWidth"] * 1e3
    names = ("strut", "node-cct", "node-ccc")
    if plate <= 0:
        return rows + [{"id": f"en1992.6.5.{n}.{mid}", "utilization": 0.0, "status": "unverifiedBasis"} for n in names]
    fcd, nu_prime, b = p["alpha_cc"] * fck / p["gamma_c"], 1.0 - fck / 250.0, member["width"] * 1e3
    k1, k2, strut_factor = p["node_k1"], p["node_k2"], p["strut_cracked"]
    width = plate * math.sin(theta)
    strength = p.get("concrete_rows", ("ndp.en1992.m-01.alpha-cc-persistent", "ndp.en1992.m-01.gamma-c-persistent"))
    nodes = ("ndp.en1992.node-k1", "ndp.en1992.node-k2") + strength
    graded = [
        basis(f"en1992.6.5.strut.{mid}", strut / (b * width) / (strut_factor * nu_prime * fcd), ("ndp.en1992.strut-cracked",) + strength),
        basis(f"en1992.6.5.node-cct.{mid}", load / 2.0 / (b * plate) / (k2 * nu_prime * fcd), nodes),
        basis(f"en1992.6.5.node-ccc.{mid}", load / (b * plate) / (k1 * nu_prime * fcd), nodes),
    ]
    return rows + [{"id": g[0], "utilization": g[1], **(g[2] if len(g) > 2 else {})} for g in graded]


FIRE_CLASSES = (30, 60, 90, 120, 180, 240)
FIRE_TABLES = {
    "Beam": ((80, 120, 150, 200, 240, 280), (25, 40, 55, 65, 80, 90)),
    "BeamContinuous": ((80, 120, 150, 200, 240, 280), (15, 25, 35, 45, 60, 75)),
    "Column": ((200, 200, 300, 350, 350, 450), (25, 36, 45, 45, 63, 75)),
    "Wall": ((120, 130, 140, 160, 210, 270), (10, 10, 25, 35, 50, 60)),
    "TensionMember": ((80, 120, 150, 200, 240, 280), (25, 40, 55, 65, 80, 90)),
    "FlatSlab": ((150, 180, 200, 200, 200, 200), (10, 15, 25, 35, 45, 50)),
    "Slab": ((60, 80, 100, 120, 150, 175), (10, 20, 30, 40, 55, 65)),
    "SlabTwoWay": ((60, 80, 100, 120, 150, 175), (10, 10, 15, 20, 30, 40)),
}


AMPLE_WIDTHS = {False: (160, 200, 300, 300, 400, 500), True: (160, 200, 250, 300, 400, 500)}


def fire_rows(member, section, compressed):
    """🔥 Tabulated fire design (EN 1992-1-2 5.3 to 5.7): the least dimension and the axis distance, the smaller of the entered one and the area mean over the placed bars, each to its nearest heated face (5.2(15)), for a beam with one layer and a web up to `AMPLE_WIDTHS` also the side distance of the corner bars less 10 mm (a_sd, 5.6), for a tension member also the area 2 b_min² (5.5). A satisfied row stays open for a column that is compressed in fire, whose load level and effective length l_0,fi are not entered, for a wall, of which one side is heated, a two-way slab, whose side ratio is not entered, a ribbed slab, whose ribs are not compared, and concrete above C50/60 (6.4.3)."""
    fire, kind = member.get("fire"), member["kind"]
    if not fire:
        return []
    continuous = kind in ("Beam", "Bridge") and member["support"] in ("Continuous", "Fixed")
    table = {"Bridge": "Beam", "LiquidRetaining": "Wall", "RibbedSlab": "Slab"}.get(kind, kind)
    table = "BeamContinuous" if continuous else "SlabTwoWay" if kind == "Slab" and fire["slabSystem"] == "TwoWay" else table
    size, axis = (float(np.interp(float(fire["rating"][1:]), FIRE_CLASSES, column)) for column in FIRE_TABLES[table])
    every = kind in ("Column", "Wall", "TensionMember")
    lowest = [bar for bar in section.bars if every or bar[1] < section.zc]
    chord = lambda z: section.polygon.intersection(box(section.xmin - 1, z - 1e-6, section.xmax + 1, z + 1e-6)).bounds
    side = lambda y, z: min(y - chord(z)[0], chord(z)[2] - y)
    wall = kind in ("Wall", "LiquidRetaining")
    across = lambda z: min(z - section.zmin, section.zmax - z) if every or wall else z - section.zmin
    near = [(across(z) if wall or kind in ("Slab", "FlatSlab") else min(across(z), side(y, z)), a) for y, z, a in lowest]
    entered = fire["axisDistance"] * 1e3
    given = min(entered, sum(z * a for z, a in near) / sum(a for _, a in near)) if near else entered
    ample = float(np.interp(float(fire["rating"][1:]), FIRE_CLASSES, AMPLE_WIDTHS[continuous]))
    if kind in ("Beam", "Bridge") and near and all(abs(bar[1] - lowest[0][1]) < 1.0 for bar in lowest) and section.web_width() <= ample + 1e-6:
        given = min(given, min(side(y, z) for y, z, _ in lowest) - 10.0)
    slab = kind in ("Slab", "FlatSlab", "RibbedSlab", "LiquidRetaining")
    least = section.depth if slab else min(section.xmax - section.xmin, section.depth) if every else section.web_width()
    if kind == "TensionMember":
        least = min(least, math.sqrt(section.polygon.area / 2.0))
    assumed = table in ("Wall", "SlabTwoWay") or kind == "RibbedSlab" or section.c["fck"] > 50.0 or (table == "Column" and compressed)
    judged = lambda row_id, used: (row_id, used, {"status": "unverifiedBasis"}) if assumed and used <= 1.0 + 1e-9 else basis(row_id, used, ("ndp.en1992.r-01.1", "ndp.en1992.fire-tables"))
    return [judged(f"en1992.1-2.{key}.{member['id']}", need / max(have, 1e-9)) for key, need, have in (("a", axis, given), ("bmin", size, least))]


def self_check():
    """🔬 The truss against a least-squares equilibrium solve with numpy and the thin-walled geometry against the shapely inward mitre buffer."""
    span, height, depth, load = 2400.0, 1200.0, 1100.0, 1.0e6
    tie, strut, theta = truss(span, height, depth, load)
    z_tie, x_a, z_c = height / 2.0 - depth, 0.15 * height, height / 2.0 - 0.1 * height
    nodes = np.array([(x_a, z_tie), (span - x_a, z_tie), (span / 2.0, z_c)])
    members = [(0, 1), (0, 2), (1, 2)]
    a = np.zeros((6, 6))
    for k, (i, j) in enumerate(members):
        e = (nodes[j] - nodes[i]) / np.linalg.norm(nodes[j] - nodes[i])
        a[2 * i : 2 * i + 2, k] += e
        a[2 * j : 2 * j + 2, k] -= e
    a[0, 3], a[1, 4], a[3, 5] = 1.0, 1.0, 1.0
    solved = np.linalg.lstsq(a, np.array([0, 0, 0, 0, 0, -load], dtype=float), rcond=None)[0]
    t, a_k, u_k = torsion_wall(400.0, 800.0, 35.0, 8.0, 25.0)
    mitre = box(0, 0, 400.0, 800.0).buffer(-t / 2.0, join_style=2)
    return {"tie": tie, "tieLeastSquares": float(abs(solved[0])), "strut": strut, "strutLeastSquares": float(abs(solved[1])), "a_k": a_k, "a_kShapely": mitre.area, "u_k": u_k, "u_kShapely": mitre.length}

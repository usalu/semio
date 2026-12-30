"""📇️ Writes `en1992-registry-rows-2026-12-23.json`: the limits of EN 1992 that exist only as numbers in the program, as unverified rows for the NDP registry. It never touches the registry."""

import json
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
REGISTRY = next(p for p in HERE.parents if (p / "🧰️framework").is_dir()) / "✏️s/🔌️plugins/📕️norm/⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json"
ROWS = [
    ("asmin-tensile-factor", "1-1", "9.2.1.1(1)", "factor of f_ctm/f_yk in A_s,min", 0.26, ""),
    ("asmin-floor", "1-1", "9.2.1.1(1)", "least A_s,min/(b_t d)", 0.0013, ""),
    ("asmax-share", "1-1", "9.2.1.1(3)", "A_s,max/A_c", 0.04, "the German annex may give 0.08 (recollection); the program uses 0.04 for both, the stricter value"),
    ("col-asmin-floor", "1-1", "9.5.2(2)", "least A_s,min/A_c of a column", 0.002, ""),
    ("col-asmax-share", "1-1", "9.5.2(3)", "A_s,max/A_c of a column", 0.04, "at laps 0.08; the German annex may give 0.09 (recollection)"),
    ("col-asmax-share-lap", "1-1", "9.5.2(3)", "A_s,max/A_c of a column at laps", 0.08, ""),
    ("wall-asvmin-share", "1-1", "9.6.2(1)", "A_s,vmin/A_c of a wall", 0.002, "the German annex has its own rule (recollection)"),
    ("wall-asvmax-share", "1-1", "9.6.2(1)", "A_s,vmax/A_c of a wall", 0.04, ""),
    ("wall-link-share", "1-1", "9.6.4(1)", "A_sv/A_c above which a wall needs links", 0.02, ""),
    *[(f"ductility.k-min.{c}", "1-1", "Annex C, Table C.1", f"least k = f_t/f_yk, class {c.upper()}", k, "") for c, k in (("a", 1.05), ("b", 1.08), ("c", 1.15))],
    *[(f"ductility.eps-uk-min.{c}", "1-1", "Annex C, Table C.1", f"least eps_uk, class {c.upper()}", e, "") for c, e in (("a", 0.025), ("b", 0.05), ("c", 0.075))],
    ("bridge-sigma-c-char", "2", "7.2(102)", "sigma_c/f_ck in bridges", 0.6, "the program compares a frequent stress with it; the clause may mean the characteristic combination"),
    ("prestress-sigma-c-transfer", "1-1", "5.10.2.2(5)", "sigma_c/f_ck(t) at stressing", 0.6, ""),
    ("prestress-sigma-c-transfer-proven", "1-1", "5.10.2.2(5)", "sigma_c/f_ck(t) at stressing of pre-tensioned members with proof", 0.7, ""),
    ("lateral.slenderness-factor", "1-1", "5.9(3)", "factor of l_0t/b, persistent", 50.0, ""),
    ("lateral.slenderness-factor-transient", "1-1", "5.9(3)", "factor of l_0t/b, transient", 70.0, ""),
    ("lateral.aspect-max", "1-1", "5.9(3)", "h/b, persistent", 2.5, ""),
    ("lateral.aspect-max-transient", "1-1", "5.9(3)", "h/b, transient", 3.5, ""),
    ("min-eccentricity", "1-1", "6.1(4)", "least e_0 in mm", 20.0, "beside h/30"),
    ("bundle-count-max", "1-1", "8.9.1(2)", "bars of a bundle", 3.0, "4 in compression and at laps"),
    ("bundle-diameter-max", "1-1", "8.9.1(2)", "phi_n in mm", 55.0, ""),
    ("large-bar-surface-share", "1-1", "8.8(8)", "A_s,surf/A_ct,ext", 0.01, ""),
    ("bar-spacing-aggregate-allowance", "1-1", "8.2(2)", "k_2 in mm beside d_g", 5.0, ""),
    ("bar-spacing-min", "1-1", "8.2(2)", "least clear distance in mm", 20.0, ""),
    ("cover-ground.blinding", "1-1", "4.4.1.3(4)", "least cover on blinding in mm", 40.0, ""),
    ("cover-ground.soil", "1-1", "4.4.1.3(4)", "least cover against soil in mm", 75.0, ""),
    ("support-steel-share", "1-1", "9.2.1.4(1)", "support steel / span steel", 0.25, ""),
    ("links-spacing-max", "1-1", "9.2.2(6)", "s_l,max/d", 0.75, "the German annex has a table by shear level (recollection)"),
    ("torsion-link-perimeter-divisor", "1-1", "9.2.3(3)", "u/s_max of torsion links", 8.0, ""),
    ("slab-shear-thickness-min", "1-1", "9.3.2(1)", "slab thickness for links in mm", 200.0, ""),
    ("deep-beam-mesh-share", "1-1", "9.7(1)", "mesh per face / A_c", 0.001, "the German annex may give 0.075 % (recollection)"),
    ("deep-beam-mesh-min", "1-1", "9.7(1)", "least mesh per face in mm2/m", 150.0, ""),
    ("fatigue-shear.base", "1-1", "6.8.7(4)", "constant term", 0.5, ""),
    ("fatigue-shear.slope", "1-1", "6.8.7(4)", "slope with V_min/V_Rd,c", 0.45, ""),
    ("fatigue-shear.cap-c50", "1-1", "6.8.7(4)", "cap up to C50/60", 0.9, ""),
    ("fatigue-shear.cap-high", "1-1", "6.8.7(4)", "cap above C50/60", 0.8, ""),
    ("anchor-interaction-steel", "4", "7.2.3", "exponent for steel failure", 2.0, ""),
    ("anchor-interaction-concrete", "4", "7.2.3", "exponent for concrete failure", 1.5, ""),
    ("anchor-interaction-linear", "4", "7.2.3", "limit of the linear form", 1.2, ""),
]


def row(key, part, clause, symbol, value, note):
    """🧱️ One unverified registry entry in the shape of the registry."""
    evidence = "source not yet found (recollection). UNVERIFIED: number taken from the program, not read from the printed standard." + (f" Note: {note}." if note else "")
    return {"id": f"ndp.en1992.{key}", "code": "EN 1992", "part": part, "clause": clause, "symbol": symbol, "recommended": value, "naDe": value, "unit": "", "source": {"document": f"DIN EN 1992-{part}", "edition": "to be recorded at verification", "locator": clause}, "status": "unverified", "specRef": "coded limits 2026-12-23: value as used by the artifact", "asWritten": "", "evidence": evidence}


rows = sorted((row(*r) for r in ROWS), key=lambda e: e["id"])
known = {e["id"] for e in json.loads(REGISTRY.read_text(encoding="utf-8"))["entries"]}
ids = [e["id"] for e in rows]
assert len(set(ids)) == len(ids) and not known & set(ids), known & set(ids)
(HERE / "en1992-registry-rows-2026-12-23.json").write_text(json.dumps(rows, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
print(len(rows))

"""📇️ Adds to the NDP registry the EN 1994 limits and tables that the checks hold only as numbers in the code, all unverified. It edits only the JSON and leaves every other byte; the generator writes the tables afterwards. Without `--write` it only reports, `--preview <path>` writes the result to another file, a second run changes nothing."""

import json
import pathlib
import sys

NDP = next(p for p in pathlib.Path(__file__).resolve().parents if (p / "🧰️framework").is_dir()) / "✏️s/🔌️plugins/📕️norm/⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json"
ROWS = [
    ("1-1.connection.min-degree", "1-1", "EN 1994-1-1 6.6.1.2", "least degree of shear connection of equal flanges: max(1 - f_ref/f_y (constant - slope L), floor) up to the span limit [m], 1 above; f_ref [MPa]", "floor 0.4; span-limit 25; constant 0.75; slope 0.03; reference-strength 355"),
    ("1-1.crack.bar-spacing", "1-1", "EN 1994-1-1 7.4.3, Table 7.2", "largest bar spacing [mm] per steel stress [MPa] in the columns of w_k [mm], linear between the rows (coded from EN 1992-1-1 Table 7.3N)", "wk 0.4 0.3 0.2; 160 300 300 200; 200 300 250 150; 240 250 200 100; 280 200 150 50; 320 150 100 0; 360 100 50 0"),
    ("1-1.deflection.variable-divisor", "1-1", "EN 1990 A1.4.3", "span over the deflection from variable loads", 300.0),
    ("1-1.local-buckling.column", "1-1", "EN 1994-1-1 6.7.1, Table 6.3", "largest slenderness of the steel wall over ε", "filled 52; partially-encased 44; otherwise 40"),
    ("1-1.ltb.imperfection", "1-1", "EN 1993-1-1 6.3.2.2, Tables 6.3 and 6.4", "imperfection factor α_LT up to and above the limit of h/b, and the slenderness of the plateau", "rolled 0.21 0.34; welded 0.49 0.76; depth-limit 2; plateau 0.2"),
    ("1-1.materials.stud-fu-max", "1-1", "EN 1994-1-1 6.6.3.1", "largest f_u of a stud in P_Rd [MPa]", 500.0),
    ("1-1.patch.resistance", "1-1", "EN 1993-1-5 6 and 7.2", "resistance of the web to transverse forces: k_F = a + b (h_w/a)², F_cr factor, m_2 factor, slenderness from which m_2 counts, χ_F = c/λ_F, interaction factor and limit with bending", "buckling 6 2; critical 0.9; stretch 0.02; slenderness 0.5; reduction 0.5; interaction 0.8 1.4"),
    ("1-1.rebar.stress-share", "1-1", "EN 1992-1-1 7.2(5)", "largest steel stress over f_yk under the characteristic combination", 0.8),
    ("1-1.shear-buckling.eta", "1-1", "EN 1993-1-5 5.1(2)", "η up to and above the strength limit [MPa] and the factor of ε/η in the slenderness limit of the web", "eta 1.2 1; strength-limit 460; slenderness 72"),
    ("1-1.slab.min-thickness", "1-1", "EN 1994-1-1 9.2.1", "least overall and concrete thickness of a composite slab [mm]", "overall 80; concrete 50"),
    ("1-1.slab.min-top-reinforcement", "1-1", "EN 1994-1-1 9.8.1(2)", "least top reinforcement over a support of a slab over the concrete area above the ribs", 0.002),
    ("1-1.slab.punching", "1-1", "EN 1994-1-1 9.7.5 and 9.7.6 with EN 1992-1-1 6.2.2 and 6.4.4", "shear resistance of the slab: C_Rd,c γ_C, factor of v_min, size [mm] and limit of k, limit of ρ, distance of the critical perimeter over d_p", "strength 0.18; minimum 0.035; size 200; size-limit 2; ratio-limit 0.02; perimeter 2"),
    ("1-1.sheeting.deflection-divisor", "1-1", "EN 1994-1-1 9.6", "span over the deflection of the sheeting as formwork", 180.0),
    ("1-1.stud.max-spacing", "1-1", "EN 1994-1-1 6.6.5.5", "largest longitudinal stud spacing: factor of h_c and limit [mm]", "slab-factor 6; limit 800"),
    ("1-1.strain.limits", "1-1", "EN 1994-1-1 6.2.1.4", "strains of the moment-curvature calculation [‰]: end of the concrete parabola, concrete, steel", "parabola 2; concrete 3.5; steel 20"),
    ("1-2.critical-temperature", "1-2", "EN 1993-1-2 4.2.4", "critical temperature θ_cr = factor ln(1/(scale μ_0^exponent) - 1) + offset, μ_0 at least the minimum", "factor 39.19; scale 0.9674; exponent 3.833; offset 482; minimum 0.013"),
    ("1-2.slab.insulation-thickness", "1-2", "EN 1994-1-2 D.4", "least effective slab thickness of the insulation criterion [mm]", "R30 60; R60 80; R90 100; R120 120"),
    ("2.fatigue.damage-equivalence", "2", "EN 1994-2 6.8 with EN 1993-2 9.5.2", "damage equivalence factors of fatigue load model 3: spans [m] of the first and last value; λ_1 and λ_max in the span (λ_max falls up to its own span) and beside a support (with a middle value at the turning span); λ_v,1 of studs; lorries [10⁶] of the design life for which λ_2 λ_3 = 1; slopes of steel and studs; share of the span that counts as beside a support", "span 10 80; midspan 2.55 1.85; midspan-limit 2.5 2; midspan-limit-span 25; support 2 1.7 2.2; support-limit 1.8 2.7; support-turn 30; stud 1.55; crossings 50; steel-slope 5; stud-slope 8; zone 0.15"),
    ("2.fatigue.detail-categories", "2", "EN 1993-1-9 Tables 8.1 to 8.5", "detail category Δσ_C [MPa], its cycles [10⁶] and the slope of the curve", "stud-welded 80; shear-connector 71; reinforcement 90; flange-butt-weld 71; cycles 2; slope 3"),
    ("2.fatigue.stud-curve", "2", "EN 1994-2 6.8.3", "fatigue strength curve of a stud: Δτ_C [MPa], its cycles [10⁶] and the slope", "category 90; cycles 2; slope 8"),
    ("2.lm1.lanes", "2", "EN 1991-2 4.2.3 and 4.3.2, Table 4.2", "characteristic axle load [kN] and area load [kN/m²] of lanes 1 to 3 and the lane width [m]", "axle 300 200 100; area 9 2.5 2.5; width 3", "axle 240 160 80; area 9 2.5 2.5; width 3"),
]
UNREAD = "source not yet found (recollection of the clause); UNVERIFIED: not read from the printed standard, check it against the clause before release; the German value is the one the program uses, not looked up"


def block(entry):
    """🧱️ One entry as the registry writes it."""
    return "\n".join("  " + line for line in json.dumps(entry, ensure_ascii=False, indent=1).split("\n"))


def added(row):
    """🆕️ A row that awaits its reading of the print; the German value is the one the program uses for that annex, nobody has looked it up. A row with several values is written `name value …; name value …`, the form the program reads."""
    key, part, clause, symbol, value, german = (*row, row[-1])[:6]
    return {"id": f"ndp.en1994.{key}", "code": "EN 1994", "part": part, "clause": clause, "symbol": symbol, "recommended": value, "naDe": german, "unit": "", "source": {"document": clause.split(" ")[0] + " " + clause.split(" ")[1], "edition": "to be recorded at verification", "locator": clause}, "status": "unverified", "specRef": "audit of the EN 1994 limits, 2026-12-23: a number of the code without a registry entry", "asWritten": f"{symbol}: {value} as used by the artifact", "evidence": UNREAD}


def main():
    text = NDP.read_text(encoding="utf-8")
    ids = [e["id"] for e in json.loads(text)["entries"]]
    new = [added(row) for row in ROWS if f"ndp.en1994.{row[0]}" not in ids]
    for entry in new:
        after = min(i for i in ids if i > entry["id"])
        anchor = f'  {{\n   "id": "{after}",\n'
        assert text.count(anchor) == 1, after
        text = text.replace(anchor, f"{block(entry)},\n{anchor}")
        ids.append(entry["id"])
    assert [e["id"] for e in json.loads(text)["entries"]] == sorted(ids)
    if "--preview" in sys.argv:
        pathlib.Path(sys.argv[-1]).write_text(text, encoding="utf-8")
    if "--write" in sys.argv:
        NDP.write_text(text, encoding="utf-8")
    print("written:" if "--write" in sys.argv else "dry run:", f"{len(new)} rows added, {len(ids)} entries")


if __name__ == "__main__":
    main()

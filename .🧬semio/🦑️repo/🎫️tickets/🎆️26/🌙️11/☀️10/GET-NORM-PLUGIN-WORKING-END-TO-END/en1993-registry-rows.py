"""📇️ Writes `en1993-registry-rows-2026-12-23.json`: the numbers of EN 1993 that exist only in the program, as unverified rows for the NDP registry. It checks that every number stands in the Rust file named by its group and that no id exists yet. It never touches the registry."""

import json
import pathlib
import re

HERE = pathlib.Path(__file__).resolve().parent
NORM = next(p for p in HERE.parents if (p / "🧰️framework").is_dir()) / "✏️s/🔌️plugins/📕️norm"
REGISTRY = NORM / "⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json"
CHECKS = NORM / "🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks"
CASES = "📇️catalogue/🧮️evaluators/"

ANNEX = "nationally determined, the German value may differ"
GROUPS = [
    ("🧮️clauses/🔩️joints/🦀️.rs", "1-8", [
        *[(f"3.5.{k}-min", "Table 3.3", f"least {k} / d_0", v, "", "") for k, v in (("e1", 1.2), ("e2", 1.2), ("p1", 2.2), ("p2", 2.4))],
        ("3.5.e-max.t-factor", "Table 3.3", "factor of t in the largest e_1, e_2", 4.0, "", "valid for steel exposed to weather; the program applies it to every joint"),
        ("3.5.e-max.constant", "Table 3.3", "constant in the largest e_1, e_2", 40.0, "mm", "valid for steel exposed to weather; the program applies it to every joint"),
        ("3.5.p-max.t-factor", "Table 3.3", "factor of t in the largest p_1, p_2", 14.0, "", ""),
        ("3.5.p-max.cap", "Table 3.3", "largest p_1, p_2", 200.0, "mm", ""),
        *[(f"3.1.f-yb.{c.replace('.', '-')}", "Table 3.1", f"f_yb class {c}", v, "N/mm2", "") for c, v in (("4.6", 240.0), ("4.8", 320.0), ("5.6", 300.0), ("5.8", 400.0), ("6.8", 480.0), ("8.8", 640.0), ("10.9", 900.0))],
        *[(f"3.1.f-ub.{c.replace('.', '-')}", "Table 3.1", f"f_ub class {c}", v, "N/mm2", "") for c, v in (("4.6", 400.0), ("4.8", 400.0), ("5.6", 500.0), ("5.8", 500.0), ("6.8", 600.0), ("8.8", 800.0), ("10.9", 1000.0))],
        ("3.6.alpha-v", "Table 3.4", "alpha_v, shank or classes 4.6, 5.6, 8.8", 0.6, "", ""),
        ("3.6.alpha-v.brittle", "Table 3.4", "alpha_v, threads of the other classes", 0.5, "", ""),
        ("3.6.k2", "Table 3.4", "k_2", 0.9, "", ""),
        ("3.6.k2.countersunk", "Table 3.4", "k_2 of a countersunk bolt", 0.63, "", ""),
        ("3.6.punching", "Table 3.4", "factor of B_p,Rd", 0.6, "", ""),
        ("3.6.interaction", "Table 3.4", "divisor of the tension term with shear", 1.4, "", ""),
        ("3.6.bearing.k1-cap", "Table 3.4", "largest k_1", 2.5, "", ""),
        ("3.6.bearing.k1-edge", "Table 3.4", "factor of e_2/d_0 in k_1", 2.8, "", ""),
        ("3.6.bearing.k1-inner", "Table 3.4", "factor of p_2/d_0 in k_1", 1.4, "", ""),
        ("3.6.bearing.k1-constant", "Table 3.4", "constant subtracted in k_1", 1.7, "", ""),
        ("3.6.bearing.inner-constant", "Table 3.4", "constant subtracted in alpha_d of inner bolts", 0.25, "", ""),
        ("3.9.preload", "3.9.1(2)", "F_p,C / (f_ub A_s)", 0.7, "", ""),
        ("3.9.mu.a", "Table 3.7", "slip factor of class A", 0.5, "", "the program uses it as the largest slip factor a remedy proposes; the document enters the slip factor itself"),
        ("3.9.tension-relief", "3.9.2", "factor of F_t,Ed in the slip resistance", 0.8, "", ""),
        *[(f"4.5.beta-w.{g}", "Table 4.1", f"beta_w {g.upper()}", v, "", "") for g, v in (("s235", 0.8), ("s275", 0.85), ("s355", 0.9), ("s420", 1.0), ("s460", 1.0))],
        ("4.5.normal-stress", "4.5.3.2(6)", "factor of the limit of sigma_perp", 0.9, "", ""),
    ]),
    ("🧮️clauses/🪢️tension-components/🦀️.rs", "1-8", [
        ("3.13.pin-shear", "Table 3.10", "factor of F_v,Rd of a pin", 0.6, "", ""),
        ("3.13.pin-bearing", "Table 3.10", "factor of F_b,Rd of a pin", 1.5, "", ""),
        ("3.13.pin-bearing-ser", "Table 3.10", "factor of F_b,Rd,ser of a pin", 0.6, "", ""),
        ("3.13.pin-bending", "Table 3.10", "factor of M_Rd of a pin", 1.5, "", ""),
    ]),
    ("🔗️special-checks/🧩️plate-checks/🦀️.rs", "1-8", [
        ("6.2.5.grout-strength", "6.2.5(7)", "least grout strength / f_ck for beta_j = 2/3", 0.2, "", ""),
        ("6.2.5.grout-thickness", "6.2.5(7)", "largest grout thickness / smaller side of the base plate", 0.2, "", ""),
    ]),
    ("🧮️clauses/🧰️misc/🦀️.rs", "1-1", [
        ("6.4.4.spacing.back-to-back", "Table 6.9", "largest spacing / i_min, back to back", 15.0, "", "whether 15 or 70 applies depends on the entry `backToBack`"),
        ("6.4.4.spacing.star", "Table 6.9", "largest spacing / i_min, other members", 70.0, "", "the program uses it for every member that is not back to back; as remembered, the table gives it for star-battened angles"),
    ]),
    ("🧮️clauses/🧱️stability/🦀️.rs", "1-1", [
        *[(f"6.3.5.3.{k}", "6.3.5.3, Eq. 6.67", s, v, "", "clause number to be read in print") for k, s, v in (("i-z", "factor of i_z in L_m", 38.0), ("axial", "divisor of the axial term in L_m", 57.4), ("bending", "divisor of the bending term in L_m", 756.0))],
        *[(f"6.3.1.alpha.{c}", "Table 6.1", f"alpha curve {c}", v, "", "") for c, v in (("a0", 0.13), ("a", 0.21), ("b", 0.34), ("c", 0.49), ("d", 0.76))],
        ("6.3.1.plateau", "6.3.1.2(4)", "slenderness without buckling reduction", 0.2, "", ""),
        ("6.3.1.plateau-force", "6.3.1.2(4)", "N_Ed/N_cr without buckling reduction", 0.04, "", ""),
        *[(f"annex-b.{k}", c, s, v, "", "") for k, c, s, v in (
            ("k.slenderness-offset", "Table B.1", "subtracted slenderness, class 1 and 2", 0.2),
            ("k.cap", "Table B.1", "factor of n at the cap, class 1 and 2", 0.8),
            ("k.class-3", "Table B.1", "factor of n, class 3 and 4", 0.6),
            ("kzz.slope", "Table B.1", "factor of the slenderness in k_zz of I sections", 2.0),
            ("kzz.offset", "Table B.1", "subtracted slenderness in k_zz of I sections", 0.6),
            ("kzz.cap", "Table B.1", "factor of n at the cap of k_zz of I sections", 1.4),
            ("coupling", "Table B.1", "k_yz/k_zz and k_zy/k_yy, class 1 and 2", 0.6),
            ("coupling.class-3", "Table B.1", "k_zy/k_yy, class 3 and 4", 0.8),
            ("kzy.torsion", "Table B.2", "factor in k_zy, class 1 and 2", 0.1),
            ("kzy.torsion.class-3", "Table B.2", "factor in k_zy, class 3 and 4", 0.05),
            ("kzy.cm-offset", "Table B.2", "value subtracted from C_mLT", 0.25),
            ("kzy.low-slenderness", "Table B.2", "slenderness below which k_zy has its own form", 0.4),
            ("cm.linear-constant", "Table B.3", "constant of C_m, linear moments", 0.6),
            ("cm.linear-slope", "Table B.3", "factor of psi in C_m, linear moments", 0.4),
            ("cm.min", "Table B.3", "least C_m", 0.4),
            ("cm.sagging.udl", "Table B.3", "constant of C_m, distributed load", 0.95),
            ("cm.sagging.udl-slope", "Table B.3", "factor of alpha_h, distributed load", 0.05))],
        *[(f"annex-a.{k}", "Table A.1", s, v, "", "") for k, s, v in (
            ("w-max", "largest w_y, w_z", 1.5), ("lambda-0", "factor of the limit of lambda_0", 0.2),
            ("c.slenderness", "factor in C_yy, C_zz", 1.6), ("c.coupling", "factor in C_yz, C_zy", 14.0), ("k.coupling", "factor in k_yz, k_zy", 0.6),
            ("b-lt", "factor of b_LT", 0.5), ("c-lt", "factor of c_LT", 10.0), ("c-lt.offset", "constant in the divisor of c_LT", 5.0),
            ("d-lt", "factor of d_LT", 2.0), ("e-lt", "factor of e_LT", 1.7), ("de-lt.offset", "constant in the divisor of d_LT, e_LT", 0.1))],
    ]),
    ("🧮️clauses/🏷️classification/🦀️.rs", "1-1", [
        *[(f"t52.{k}", f"Table 5.2, sheet {n}", s, v, "", "") for k, n, s, v in (
            ("internal.compression.1", 1, "c/(t eps), class 1, internal part in compression", 33.0),
            ("internal.compression.2", 1, "c/(t eps), class 2, internal part in compression", 38.0),
            ("internal.compression.3", 1, "c/(t eps), class 3, internal part in compression", 42.0),
            ("internal.combined.1", 1, "numerator, class 1, alpha > 0.5", 396.0),
            ("internal.combined.2", 1, "numerator, class 2, alpha > 0.5", 456.0),
            ("internal.combined.slope", 1, "factor of alpha in the divisor, alpha > 0.5", 13.0),
            ("internal.combined-low.1", 1, "numerator, class 1, alpha <= 0.5", 36.0),
            ("internal.combined-low.2", 1, "numerator, class 2, alpha <= 0.5", 41.5),
            ("internal.psi.constant", 1, "constant of the divisor, class 3, psi > -1", 0.67),
            ("internal.psi.slope", 1, "factor of psi in the divisor, class 3, psi > -1", 0.33),
            ("internal.psi-low", 1, "factor, class 3, psi <= -1", 62.0),
            ("outstand.1", 2, "c/(t eps), class 1, outstand flange", 9.0),
            ("outstand.2", 2, "c/(t eps), class 2, outstand flange", 10.0),
            ("outstand.3", 2, "c/(t eps), class 3, outstand flange", 14.0),
            ("outstand.k-sigma", 2, "factor of sqrt(k_sigma), class 3, outstand flange", 21.0),
            ("chs.1", 3, "d/(t eps2), class 1, circular hollow section", 50.0),
            ("chs.2", 3, "d/(t eps2), class 2, circular hollow section", 70.0),
            ("chs.3", 3, "d/(t eps2), class 3, circular hollow section", 90.0),
            ("angle.h", 3, "h/(t eps), class 3, angle", 15.0),
            ("angle.b-h", 3, "(b + h)/(2 t eps), class 3, angle", 11.5))],
    ]),
    ("🧮️clauses/🧮️resistance/🦀️.rs", "1-1", [
        *[(f"6.2.{k}", c, s, v, "", "") for k, c, s, v in (
            ("biaxial.alpha", "6.2.9.1(6)", "alpha of I and H sections", 2.0),
            ("biaxial.beta-slope", "6.2.9.1(6)", "beta/n of I and H sections", 5.0),
            ("biaxial.beta-min", "6.2.9.1(6)", "least beta of I and H sections", 1.0),
            ("axial.web-share", "6.2.9.1(5), Eq. 6.36", "factor of a in M_N,y,Rd", 0.5),
            ("shear.neglect", "6.2.8(2)", "V_Ed/V_pl,Rd without reduction of the moment", 0.5))],
    ]),
    ("🧮️clauses/🧮️resistance/🦀️.rs", "1-5", [
        *[(f"5.{k}", c, s, v, "", "") for k, c, s, v in (
            ("lambda-w", "5.3(3), Eq. 5.6", "factor in the web slenderness", 37.4),
            ("chi-w.numerator", "Table 5.1", "numerator of chi_w", 0.83),
            ("chi-w.rigid-limit", "Table 5.1", "slenderness from which the end post matters", 1.08),
            ("k-tau.main", "Annex A.3", "k_tau, larger constant", 5.34),
            ("k-tau.side", "Annex A.3", "k_tau, smaller constant", 4.0))],
    ]),
    ("🧮️clauses/🧩️plated-ext/🦀️.rs", "1-5", [
        *[(k, c, s, v, "", "") for k, c, s, v in (
            ("5.flange-hinge.constant", "5.4(1)", "constant of c/a", 0.25),
            ("5.flange-hinge.slope", "5.4(1)", "factor of the flange term of c/a", 1.6),
            ("5.k-tau.stiffener", "Annex A.3", "factor of k_tau,sl", 9.0),
            ("5.k-tau.stiffener-min", "Annex A.3", "factor of the least k_tau,sl", 2.1),
            ("6.k-f.a.constant", "Figure 6.1", "constant of k_F, type a", 6.0),
            ("6.k-f.a.slope", "Figure 6.1", "factor of (h_w/a)2 in k_F, type a", 2.0),
            ("6.f-cr", "6.4(1), Eq. 6.5", "factor of F_cr", 0.9),
            ("6.chi-f", "6.4(1), Eq. 6.3", "numerator of chi_F", 0.5),
            ("6.m2", "6.5(1), Eq. 6.9", "factor of m_2", 0.02),
            ("6.m2.limit", "6.5(1)", "slenderness above which m_2 counts", 0.5),
            ("7.2.bending-factor", "7.2(1), Eq. 7.2", "factor of eta_1 in the interaction of transverse force and bending", 0.8),
            ("7.2.limit", "7.2(1), Eq. 7.2", "limit of eta_2 + 0.8 eta_1", 1.4),
            ("9.2.1.torsion", "9.2.1(8), Eq. 9.3", "factor of f_y/E for the least I_T/I_p", 5.3))],
        *[(f"8.k.{k}", "8(1), Eq. 8.1", f"k, {s}", v, "", "k is entered by the user; the number stands only in the description of the function") for k, s, v in (("plastic-rotation", "plastic hinge rotation", 0.3), ("plastic-moment", "plastic moment resistance", 0.4), ("elastic-moment", "elastic moment resistance", 0.55))],
    ]),
    ("🧮️clauses/🪟️effective-width/🦀️.rs", "1-5", [
        *[(f"4.4.{k}", c, s, v, "", "") for k, c, s, v in (
            ("lambda-p", "4.4(2)", "factor in the plate slenderness", 28.4),
            ("rho-internal.limit", "4.4(2), Eq. 4.2", "constant of the limit slenderness", 0.5),
            ("rho-internal.limit-root", "4.4(2), Eq. 4.2", "constant under the root of the limit slenderness", 0.085),
            ("rho-internal.psi", "4.4(2), Eq. 4.2", "factor of (3 + psi)", 0.055),
            ("rho-outstand.limit", "4.4(2), Eq. 4.3", "limit slenderness of an outstand part", 0.748),
            ("rho-outstand.constant", "4.4(2), Eq. 4.3", "constant of an outstand part", 0.188))],
    ]),
    ("📏️parts/🦀️.rs", "1-2", [
        ("4.2.4.critical.factor", "4.2.4(2), Eq. 4.22", "factor of the logarithm", 39.19, "", ""),
        ("4.2.4.critical.divisor", "4.2.4(2), Eq. 4.22", "factor of mu_0 term", 0.9674, "", ""),
        ("4.2.4.critical.exponent", "4.2.4(2), Eq. 4.22", "exponent of mu_0", 3.833, "", ""),
        ("4.2.4.critical.constant", "4.2.4(2), Eq. 4.22", "constant", 482.0, "C", ""),
        ("4.2.4.critical.mu-min", "4.2.4(2)", "least mu_0", 0.013, "", ""),
        ("2.2.emissivity", "2.2(2)", "surface emissivity of carbon steel", 0.7, "", ""),
    ]),
    ("🔗️special-checks/⏳️fatigue-fire-and-thin-walled-checks/🦀️.rs", "1-2", [
        ("4.2.3.6.class4", "4.2.3.6(1)", "critical temperature of class 4", 350.0, "C", ANNEX),
    ]),
    ("🧮️clauses/⏳️fatigue-fire/🦀️.rs", "1-2", [
        ("4.2.3.2.alpha", "4.2.3.2(2)", "factor of the imperfection in fire", 0.65, "", ""),
        ("4.2.5.time-step", "4.2.5.1(4)", "longest time step, unprotected steel", 5.0, "s", ""),
        ("3.2.2.density", "3.2.2(1)", "density of steel", 7850.0, "kg/m3", ""),
        ("4.2.5.protected.phi", "4.2.5.2(1), Eq. 4.27", "divisor of phi", 3.0, "", ""),
        ("4.2.5.protected.phi-gas", "4.2.5.2(1), Eq. 4.27", "divisor of phi in the gas term", 10.0, "", ""),
        *[(f"3.4.1.2.{k}", "3.4.1.2(1)", s, v, u, "") for k, s, v, u in (
            ("low.constant", "c_a below 600 C, constant", 425.0, "J/(kg K)"), ("low.linear", "c_a below 600 C, linear factor", 0.773, ""),
            ("low.quadratic", "c_a below 600 C, quadratic factor, subtracted", 0.00169, ""), ("low.cubic", "c_a below 600 C, cubic factor", 0.00000222, ""),
            ("peak-rise.constant", "c_a from 600 to 735 C, constant", 666.0, "J/(kg K)"), ("peak-rise.factor", "c_a from 600 to 735 C, numerator", 13002.0, ""), ("peak-rise.pole", "c_a from 600 to 735 C, pole", 738.0, "C"),
            ("peak-fall.constant", "c_a from 735 to 900 C, constant", 545.0, "J/(kg K)"), ("peak-fall.factor", "c_a from 735 to 900 C, numerator", 17820.0, ""), ("peak-fall.pole", "c_a from 735 to 900 C, pole", 731.0, "C"),
            ("high", "c_a from 900 C", 650.0, "J/(kg K)"))],
        *[(f"standard-fire.{k}", c, s, v, u, "a value of EN 1991-1-2 that the EN 1993 program holds; if EN 1991 registers it, cite that row") for k, c, s, v, u in (
            ("start", "3.2.1(1), Eq. 3.4", "start temperature", 20.0, "C"), ("factor", "3.2.1(1), Eq. 3.4", "factor of the logarithm", 345.0, "C"), ("time", "3.2.1(1), Eq. 3.4", "factor of the time in minutes", 8.0, "1/min"),
            ("convection", "3.2.1(2)", "coefficient of heat transfer by convection", 25.0, "W/(m2 K)"), ("stefan-boltzmann", "3.1(6)", "Stefan-Boltzmann constant", 0.0000000567, "W/(m2 K4)"))],
    ]),
    ("📏️parts/🦀️.rs", "1-4", [
        ("5.1.gamma-m0", "5.1(2)", "gamma_M0 of stainless steel", 1.1, "", ANNEX),
        ("5.1.gamma-m1", "5.1(2)", "gamma_M1 of stainless steel", 1.1, "", ANNEX),
    ]),
    ("🧮️clauses/🫙️shell-stability/🦀️.rs", "1-6", [
        ("1.1.thin-shell", "1.1", "least r/t of the scope", 20.0, "", ""),
    ]),
    (CASES + "🦀️.rs", "1-9", [
        ("8.frequent-range", "8(1)", "largest frequent range / f_y, and with 1/sqrt(3) for shear", 1.5, "", ""),
        *[(f"annex-b.{k}", f"Table B.1({n})", f"category, {s}", v, "N/mm2", "") for n, (k, s, v) in enumerate((
            ("ground-butt", "ground butt weld", 112.0), ("as-welded-butt", "butt weld as welded", 100.0), ("cruciform-full", "cruciform joint, full penetration", 100.0),
            ("fillet-non-load", "non-load-carrying fillet weld", 100.0), ("bracket-end", "bracket or stiffener end", 100.0), ("cover-plate-end", "cover plate end", 100.0), ("cruciform-fillet", "cruciform joint, load-carrying fillet weld", 90.0)), 1)],
        ("annex-b.toe-angle", "Table B.1", "largest weld toe angle", 60.0, "deg", ""),
        *[(f"t810.{n}", f"Table 8.10({n})", f"category, crane runway detail {n}", v, "N/mm2", "") for n, v in enumerate((160.0, 71.0, 36.0, 36.0, 71.0, 36.0, 36.0), 1)],
        ("t89.1.thin", "Table 8.9(1)", "category up to the thickness limit", 80.0, "N/mm2", ""), ("t89.1.thick", "Table 8.9(1)", "category above the thickness limit", 71.0, "N/mm2", ""),
        ("t89.1.limit", "Table 8.9(1)", "thickness limit", 12.0, "mm", ""), ("t89.2", "Table 8.9(2)", "category", 56.0, "N/mm2", ""),
        *[(f"t88.{k}", f"Table 8.8({n})", s, v, u, "") for k, n, s, v, u in (
            ("1-2.thin", "1), (2", "category up to the thickness limit", 80.0, "N/mm2"), ("1-2.thick", "1), (2", "category above the thickness limit", 71.0, "N/mm2"), ("1-2.limit", "1), (2", "thickness limit", 12.0, "mm"),
            ("3", 3, "category", 36.0, "N/mm2"), ("4", 4, "category", 71.0, "N/mm2"),
            ("5.ground", 5, "category, ground weld", 112.0, "N/mm2"), ("5.flat", 5, "category, flat weld", 90.0, "N/mm2"), ("5.as-welded", 5, "category, weld as welded", 80.0, "N/mm2"),
            ("6.vierendeel", 6, "category, Vierendeel model", 71.0, "N/mm2"), ("6.bridge-method", 6, "category, method of EN 1993-2", 112.0, "N/mm2"),
            ("7", 7, "category", 71.0, "N/mm2"), ("7.gap", 7, "largest gap and root face", 2.0, "mm"), ("8", 8, "category", 50.0, "N/mm2"), ("8.gap", 8, "largest gap", 0.5, "mm"))],
        *[(f"t{t}.{j}.{m}", f"Table 4.{t[1]}", f"k_1 {n}, {jn}, {m}", v, "", "") for t, n, rows in (
            ("41", "circular", ((1.5, None, 1.3), (1.5, 1.8, 1.4), (1.5, None, 1.2), (1.5, 1.65, 1.25))),
            ("42", "rectangular", ((1.5, None, 1.5), (1.5, 2.2, 1.6), (1.5, None, 1.3), (1.5, 2.0, 1.4))))
          for (j, jn), row in zip((("gap-k", "gap joint K"), ("gap-n", "gap joint N, KT"), ("overlap-k", "overlap joint K"), ("overlap-n", "overlap joint N, KT")), rows)
          for m, v in zip(("chord", "vertical", "diagonal"), row) if v is not None],
    ]),
    (CASES + "🔩️plain-fastened/🦀️.rs", "1-9", [
        *[(f"t81.{k}", f"Table 8.1({n})", s, v, u, "") for k, n, s, v, u in (
            ("1-3", "1), (2), (3", "category", 160.0, "N/mm2"), ("1-3.weathering", "1), (2), (3", "category, weathering steel", 140.0, "N/mm2"),
            ("4", 4, "category", 140.0, "N/mm2"), ("4.weathering", 4, "category, weathering steel", 125.0, "N/mm2"),
            ("5", 5, "category", 125.0, "N/mm2"), ("5.weathering", 5, "category, weathering steel", 112.0, "N/mm2"),
            ("shear", "6), (7), (15", "shear category", 100.0, "N/mm2"),
            ("8", 8, "category", 112.0, "N/mm2"), ("9-11", "9), (10), (11", "category", 90.0, "N/mm2"), ("12", 12, "category", 80.0, "N/mm2"), ("13", 13, "category", 50.0, "N/mm2"),
            ("14", 14, "category", 50.0, "N/mm2"), ("14.reference", 14, "reference diameter of the size effect", 30.0, "mm"), ("14.exponent", 14, "exponent of the size effect", 0.25, ""),
            ("holes.edge", "8) to (13", "least edge and end distance / d", 1.5, ""), ("holes.pitch", "8) to (13", "least pitch / d", 2.5, ""))],
    ]),
    (CASES + "🛠️built-up-weld/🦀️.rs", "1-9", [
        *[(f"t82.{k}", f"Table 8.2({n})", s, v, u, "") for k, n, s, v, u in (
            ("1-2", "1), (2", "category", 125.0, "N/mm2"), ("3", 3, "category", 112.0, "N/mm2"), ("4", 4, "category, no stop positions", 112.0, "N/mm2"), ("4.stops", 4, "category, with stop positions", 100.0, "N/mm2"),
            ("5-7", "5), (6), (7", "category", 100.0, "N/mm2"), ("8", 8, "category", 80.0, "N/mm2"), ("8.gap", 8, "largest g/h", 2.5, ""), ("9", 9, "category", 71.0, "N/mm2"), ("9.cope", 9, "largest height of the cope hole", 60.0, "mm"),
            ("10.ground", 10, "category, ground and tested", 125.0, "N/mm2"), ("10.unground", 10, "category, not ground", 112.0, "N/mm2"), ("10.stops", 10, "category, with stop positions", 90.0, "N/mm2"),
            ("11.thin", 11, "category up to the wall limit", 140.0, "N/mm2"), ("11.thick", 11, "category above the wall limit", 125.0, "N/mm2"), ("11.stops", 11, "category, with stop positions", 90.0, "N/mm2"), ("11.wall", 11, "wall limit", 12.5, "mm"))],
    ]),
    (CASES + "🪡️transverse-butt-weld/🦀️.rs", "1-9", [
        *[(f"t83.{k}", f"Table 8.3({n})", s, v, u, "") for k, n, s, v, u in (
            ("1-4", "1) to (4", "category", 112.0, "N/mm2"), ("5-8", "5) to (8", "category", 90.0, "N/mm2"), ("9-11", "9), (10), (11", "category", 80.0, "N/mm2"), ("12", 12, "category", 63.0, "N/mm2"),
            ("13", 13, "category, without test", 36.0, "N/mm2"), ("13.inspected", 13, "category, tested", 71.0, "N/mm2"), ("14-15", "14), (15", "category", 71.0, "N/mm2"), ("16", 16, "category", 50.0, "N/mm2"), ("17", 17, "category", 71.0, "N/mm2"), ("18", 18, "category", 40.0, "N/mm2"),
            ("taper", "4), (7), (11), (15), (16", "largest slope", 0.25, ""), ("taper.unequal", 17, "largest slope", 0.5, ""), ("reinforcement.profile", "5), (6), (7), (10", "largest reinforcement / weld width", 0.1, ""), ("reinforcement.as-welded", "9), (11", "largest reinforcement / weld width", 0.2, ""),
            ("backing.distance", "14) to (16", "least distance of the backing weld from the plate edge", 10.0, "mm"), ("offset.factor", 17, "factor of e/t_1", 6.0, ""), ("offset.exponent", 17, "exponent of t_2/t_1", 1.5, ""))],
    ]),
    (CASES + "🧱️attachment-fatigue/🦀️.rs", "1-9", [
        *[(f"t84.{k}", f"Table 8.4({n})", s, v, u, "") for k, n, s, v, u in (
            ("1.l50", 1, "category, l <= 50 mm", 80.0, "N/mm2"), ("1.l80", 1, "category, l <= 80 mm", 71.0, "N/mm2"), ("1.l100", 1, "category, l <= 100 mm", 63.0, "N/mm2"), ("1.long", 1, "category, l > 100 mm", 56.0, "N/mm2"),
            ("2", 2, "category", 71.0, "N/mm2"), ("2.angle", 2, "largest slope angle", 45.0, "deg"), ("3", 3, "category", 80.0, "N/mm2"), ("3.radius", 3, "least transition radius", 150.0, "mm"),
            ("4.large", 4, "category, large radius", 90.0, "N/mm2"), ("4.medium", 4, "category, medium radius", 71.0, "N/mm2"), ("4.small", 4, "category, small radius", 50.0, "N/mm2"), ("5", 5, "category", 40.0, "N/mm2"),
            ("6-8.l50", "6), (7), (8", "category, l <= 50 mm", 80.0, "N/mm2"), ("6-8.l80", "6), (7), (8", "category, l <= 80 mm", 71.0, "N/mm2"), ("9", 9, "category", 80.0, "N/mm2"))],
    ]),
    (CASES + "🪢️load-carrying-weld/🦀️.rs", "1-9", [
        *[(f"t85.1.{k}", "Table 8.5(1)", f"category, {s}", v, "N/mm2", "") for k, s, v in (
            ("l50", "l < 50 mm", 80.0), ("l80", "l <= 80 mm", 71.0), ("l100", "l <= 100 mm", 63.0), ("l120", "l <= 120 mm or t <= 20 mm", 56.0), ("l200", "l <= 200 mm or t <= 30 mm", 50.0), ("l300", "l <= 300 mm or t <= 50 mm", 45.0), ("long", "longer and thicker", 40.0))],
        *[(f"t85.6.{side}.{k}", "Table 8.5(6)", f"category, {sn}, {s}", v, "N/mm2", "") for side, sn, vs in (("thinner", "cover plate thinner than the flange", (56.0, 50.0, 45.0, 40.0)), ("thicker", "cover plate at least as thick", (50.0, 45.0, 40.0, 36.0))) for (k, s), v in zip((("t20", "t <= 20 mm"), ("t30", "t <= 30 mm"), ("t50", "t <= 50 mm"), ("t-over-50", "t > 50 mm")), vs)],
        *[(f"t85.{k}", f"Table 8.5({n})", s, v, u, "") for k, n, s, v, u in (
            ("misalignment", "1) to (3", "largest misalignment / thickness", 0.15, ""), ("3.root", 3, "category, weld root", 36.0, "N/mm2"), ("5", 5, "category", 45.0, "N/mm2"), ("4-9.end", "4), (5), (9", "least distance of the weld end", 10.0, "mm"),
            ("7", 7, "category", 56.0, "N/mm2"), ("7.length", 7, "least length of the reinforced weld / cover thickness", 5.0, ""), ("7.thickness", 7, "cover thickness from which a slope is needed", 20.0, "mm"), ("7.slope", 7, "largest slope", 0.25, ""),
            ("8-9.shear", "8), (9", "shear category", 80.0, "N/mm2"), ("11", 11, "category", 71.0, "N/mm2"), ("11.penetration", 11, "least penetration", 0.8, ""), ("12", 12, "category", 40.0, "N/mm2"))],
    ]),
    (CASES + "🛞️hollow-section/🦀️.rs", "1-9", [
        *[(f"t86.{k}", f"Table 8.6({n})", s, v, u, "") for k, n, s, v, u in (
            ("wall", "1) to (7", "largest wall thickness", 12.5, "mm"), ("wall-step", "3), (4), (6) to (9", "wall thickness at which the category changes", 8.0, "mm"),
            ("1", 1, "category", 71.0, "N/mm2"), ("1.diameter", 1, "diameter limit", 200.0, "mm"), ("2.flat", 2, "category, slot angle <= 45 deg", 71.0, "N/mm2"), ("2.steep", 2, "category, slot angle > 45 deg", 63.0, "N/mm2"),
            ("3.thin", 3, "category, t <= 8 mm", 71.0, "N/mm2"), ("3.thick", 3, "category, t > 8 mm", 90.0, "N/mm2"), ("4.thin", 4, "category, t <= 8 mm", 56.0, "N/mm2"), ("4.thick", 4, "category, t > 8 mm", 71.0, "N/mm2"), ("reinforcement", "3), (4", "largest reinforcement / weld dimension", 0.1, ""),
            ("5", 5, "category", 71.0, "N/mm2"), ("5.width", 5, "largest width of the attachment", 100.0, "mm"), ("6.thin", 6, "category, t <= 8 mm", 50.0, "N/mm2"), ("6.thick", 6, "category, t > 8 mm", 56.0, "N/mm2"),
            ("7.thin", 7, "category, t <= 8 mm", 45.0, "N/mm2"), ("7.thick", 7, "category, t > 8 mm", 50.0, "N/mm2"), ("8", 8, "category", 40.0, "N/mm2"), ("9", 9, "category", 36.0, "N/mm2"))],
    ]),
    (CASES + "🧱️lattice-node/🦀️.rs", "1-9", [
        *[(f"t87.{n}.{k}", f"Table 8.7({n})", s, v, u, "") for n, low, high, ratio in ((1, 45.0, 90.0, 2.0), (2, 36.0, 71.0, 2.0), (3, 56.0, 71.0, 1.4), (4, 50.0, 71.0, 1.4)) for k, s, v, u in (("low", "category, t_0/t_i = 1", low, "N/mm2"), ("high", "category at the upper thickness ratio", high, "N/mm2"), ("ratio", "upper thickness ratio t_0/t_i", ratio, ""))],
        *[(f"t87.{k}", "Table 8.7", s, v, u, "") for k, s, v, u in (
            ("wall", "largest wall thickness", 8.0, "mm"), ("slenderness", "largest b/t or d/t", 25.0, ""), ("angle-min", "least brace angle", 35.0, "deg"), ("angle-max", "largest brace angle", 50.0, "deg"),
            ("width.rhs", "largest chord width, rectangular", 200.0, "mm"), ("width.chs", "largest chord diameter, circular", 300.0, "mm"), ("beta-min.rhs", "least width ratio, rectangular", 0.4, ""), ("beta-min.chs", "least diameter ratio, circular", 0.25, ""),
            ("eccentricity-out", "largest eccentricity out of plane / chord width", 0.02, ""), ("overlap-min", "least overlap q/p", 0.3, ""))],
    ]),
    (CASES + "angle-one-leg.rs", "1-8", [
        *[(f"3.10.3.{k}", "Table 3.8", s, v, "", "") for k, s, v in (("beta-2.short", "beta_2, p_1 <= 2.5 d_0", 0.4), ("beta-3.short", "beta_3, p_1 <= 2.5 d_0", 0.5), ("beta.long", "beta_2 and beta_3, p_1 >= 5 d_0", 0.7), ("pitch", "p_1/d_0 at the start of the interpolation, and its length", 2.5))],
    ]),
    ("🧮️clauses/🏗️parts-2-6/🦀️.rs", "6", [
        ("5.7.1.l-eff", "Table 5.1", "factor of l_eff under a wheel, rail not fixed", 3.25, "", ""),
    ]),
    ("🧮️clauses/🧰️misc/🦀️.rs", "4-3", [
        ("ovalisation.stiffness", "not known", "factor of E I in the ovalisation (Spangler)", 8.0, "", "a formula of Spangler; whether EN 1993-4-3 gives it is not known"),
        ("ovalisation.soil", "not known", "factor of the soil modulus in the ovalisation (Spangler)", 0.061, "", "a formula of Spangler; whether EN 1993-4-3 gives it is not known"),
    ]),
]


def literals(path):
    """🔢️ Every number written in the Rust file."""
    return {float(n.replace("_", "")) for n in re.findall(r"(?:(?<![\w.])|(?<=\.\.)|(?<=\.\.=))\d[\d_]*(?:\.\d+)?(?:e-?\d+)?", (CHECKS / path).read_text(encoding="utf-8"))}


def row(part, key, clause, symbol, value, unit, note):
    """🧱️ One unverified registry entry in the shape of the registry."""
    fire = key.startswith("standard-fire.")
    document = "EN 1991-1-2" if fire else f"EN 1993-{part}"
    evidence = "source not yet found (recollection). UNVERIFIED: number taken from the program, not read from the printed standard; the German value is the EN value as the program uses it, not looked up." + (f" Note: {note}." if note else "")
    return {"id": f"ndp.en1993.{part}.{key}", "code": "EN 1993", "part": part, "clause": clause, "symbol": symbol, "recommended": value, "naDe": value, "unit": unit, "source": {"document": document, "edition": "to be recorded at verification", "locator": clause}, "status": "unverified", "specRef": "coded limits 2026-12-23: value as used by the artifact", "asWritten": "", "evidence": evidence}


missing = [(path, key, value) for path, _, entries in GROUPS for key, _, _, value, _, _ in entries if value not in literals(path)]
assert not missing, missing
rows = sorted((row(part, *entry) for _, part, entries in GROUPS for entry in entries), key=lambda e: e["id"])
ids = [e["id"] for e in rows]
known = {e["id"] for e in json.loads(REGISTRY.read_text(encoding="utf-8"))["entries"]}
assert len(set(ids)) == len(ids), sorted({i for i in ids if ids.count(i) > 1})
assert not known & set(ids), known & set(ids)
(HERE / "en1993-registry-rows-2026-12-23.json").write_text(json.dumps(rows, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
print(len(rows))

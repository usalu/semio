"""📇️ Writes the EN 1998 rows of the NDP registry: four rows of the combination-pattern task, five limits that the checks had only as numbers in the code, eleven rows whose value no standard gives and two new ones, as own assumptions, the split of the Youd et al. (2001) row into what EN 1998-5 Annex B gives and what the paper gives, the evidence of the disputed soil factors, and the removal of the bound on δ, which the program had derived itself. It edits only the JSON and leaves every other byte; the generator writes the tables afterwards. Without `--write` it only reports, `--preview <path>` writes the result to another file, a second run changes nothing."""

import json
import pathlib
import sys

NDP = next(p for p in pathlib.Path(__file__).resolve().parents if (p / "🧰️framework").is_dir()) / "✏️s/🔌️plugins/📕️norm/⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json"
KOLIAS = "B. Kolias, Eurocode 8 Part 2, JRC workshop Vienna 2010, slides 53 and 82: https://eurocodes.jrc.ec.europa.eu/sites/default/files/2022-06/2010_EN1998_Bridges_BKolias.pdf"
ROWS = [
    ("en1.elevation.setback-max", "1", "EN 1998-1 4.2.3.3(5)", "largest set-back per floor over the plan dimension below", 0.20, "source not yet found (recollection of EN 1998-1 4.2.3.3(5)a)"),
    ("en1.modal.independent-period-ratio", "1", "EN 1998-1 4.3.3.3.2(1)", "largest T_j/T_i of two independent modes, SRSS allowed", 0.9, "source not yet found (recollection of EN 1998-1 4.3.3.3.2)"),
    ("en1.nonstructural.gamma-a-min", "1", "EN 1998-1 4.3.5.3", "least γ_a of a non-structural element", 1.0, "source not yet found (recollection of EN 1998-1 4.3.5.3)"),
    ("en1.p-delta.theta-max", "1", "EN 1998-1 4.4.2.2(2)", "largest θ of the simplified amplification 1/(1-θ)", 0.2, "source not yet found (recollection of EN 1998-1 4.4.2.2(2))"),
    ("en1.plan.slenderness-max", "1", "EN 1998-1 4.2.3.2(5)", "largest plan slenderness λ = L_max/L_min", 4.0, "source not yet found (recollection of EN 1998-1 4.2.3.2(5))"),
    ("en1.q.elevation-irregularity", "1", "EN 1998-1 4.2.3.1(7), Table 4.1", "factor on q for a building irregular in elevation", 0.8, "source not yet found; P. Fajfar, Eurocode 8 workshop Lisbon 2011, slide 91, names no reduction for a regular elevation but gives no value (https://eurocodes.jrc.ec.europa.eu/sites/default/files/2022-06/S3_EC8-Lisbon_P%20FAJFAR.pdf)"),
    ("en1.rc.beam.compression-steel-share", "1", "EN 1998-1 5.4.3.1.2(4)", "least ρ′/ρ in the critical regions of a beam", 0.5, "source not yet found (recollection of EN 1998-1 5.4.3.1.2(4)a, which asks for half of the tension reinforcement in addition to the compression reinforcement required by the verification)"),
    ("en2.psi-21.normal", "2", "EN 1998-2 4.1.2(4)", "ψ_2,1 bridge with normal traffic, footbridge", 0.0, KOLIAS),
    ("en2.psi-21.rail", "2", "EN 1998-2 4.1.2(4)", "ψ_2,1 railway bridge", 0.3, KOLIAS),
    ("en2.psi-21.road-severe", "2", "EN 1998-2 4.1.2(4)", "ψ_2,1 road bridge with severe traffic", 0.2, KOLIAS),
    ("en5.slope.min-safety-factor", "5", "EN 1998-5 4.1.3.3", "least factor of safety of a slope with design strengths", 1.0, "source not yet found (recollection of EN 1998-5 4.1.3.3: the limit state is reached at 1.0 once the strengths carry their partial factors)"),
]
SPREADING = ("Youd, Hansen and Bartlett (2002)", "EN 1998-5 gives no slope limit for lateral spreading", "EN 1998-5 nennt keine Neigungsgrenze für das seitliche Fließen")
NIKOLAOU = ("the kinematic pile moment follows the regression of Nikolaou et al. (2001), as EN 1998-5 gives no closed form", "das kinematische Pfahlmoment folgt der Regression von Nikolaou et al. (2001), da EN 1998-5 keine geschlossene Formel nennt")
OWN = {
    "en5.liquefaction.ru.alpha": ("this repository takes α = 0.7 for sand from Seed, Martin and Lysmer (1976) for the pore pressure build-up, as EN 1998-5 gives no such law", "dieses Repository nimmt für den Porenwasserdruckaufbau α = 0,7 für Sand nach Seed, Martin und Lysmer (1976) an, da EN 1998-5 kein solches Gesetz nennt"),
    "en5.liquefaction.ru.cycle-exponent": ("this repository takes the cyclic strength exponent b = 0.34 for sand from Idriss and Boulanger, as EN 1998-5 gives none", "dieses Repository nimmt den Exponenten der zyklischen Festigkeit b = 0,34 für Sand nach Idriss und Boulanger an, da EN 1998-5 keinen nennt"),
    "en5.liquefaction.spreading.max-slope-percent": (f"{SPREADING[1]}; this repository ends the model at 6 %, as {SPREADING[0]} do, and treats steeper ground as a flow slide", f"{SPREADING[2]}; dieses Repository beendet das Modell bei 6 % wie Youd, Hansen und Bartlett (2002) und behandelt steileres Gelände als Fließrutschung"),
    "en5.liquefaction.spreading.min-slope-percent": (f"{SPREADING[1]}; this repository starts the model at 0.1 %, as {SPREADING[0]} do, and treats flatter ground as level", f"{SPREADING[2]}; dieses Repository beginnt das Modell bei 0,1 % wie Youd, Hansen und Bartlett (2002) und behandelt flacheres Gelände als eben"),
    "en5.pile.liquefied.fixity-factor": ("EN 1998-5 gives no depth to fixity; this repository fixes the pile one characteristic length 1/β below the liquefied layer", "EN 1998-5 nennt keine Einspanntiefe; dieses Repository spannt den Pfahl eine charakteristische Länge 1/β unter der verflüssigten Schicht ein"),
    "en5.pile.liquefied.length-factor": ("EN 1998-5 gives no effective length in liquefied soil; this repository takes a column hinged at both ends, K = 1, as Bhattacharya et al. (2004)", "EN 1998-5 nennt keine Knicklänge im verflüssigten Boden; dieses Repository nimmt einen beidseitig gelenkigen Stab mit K = 1 an wie Bhattacharya et al. (2004)"),
    "en6.interaction.max-period-lengthening": ("no limit from EN 1998-6 is known to this repository; it accepts a fixed-base model of a tower while the foundation lengthens T_1 by at most 20 %", "diesem Repository ist keine Grenze aus EN 1998-6 bekannt; es lässt das starr eingespannte Turmmodell zu, solange die Gründung T_1 um höchstens 20 % verlängert"),
    "ref.pile.nikolaou-2001.coefficient": NIKOLAOU,
    "ref.pile.nikolaou-2001.length-exponent": NIKOLAOU,
    "ref.pile.nikolaou-2001.modulus-exponent": NIKOLAOU,
    "ref.pile.nikolaou-2001.velocity-exponent": NIKOLAOU,
}
YOUD = "ref.liquefaction.youd-2001"
ABRUPT = ("EN 1998-1 4.2.3.3(3) only asks that stiffness and mass change without abrupt steps and, as far as this repository knows, gives no number", "EN 1998-1 4.2.3.3(3) verlangt nur, dass sich Steifigkeit und Masse ohne sprunghafte Änderungen ändern, und nennt nach Kenntnis dieses Repositorys keine Zahl")
ASSUMED = [
    ("en1.elevation.mass-ratio-max", "1", "EN 1998-1 4.2.3.3(3)", "largest seismic mass of a storey over that of the storey below", 1.5, (f"{ABRUPT[0]}; this repository takes 1.5, the mass irregularity of ASCE 7 as recalled", f"{ABRUPT[1]}; dieses Repository nimmt 1,5 an, die Massenunregelmäßigkeit nach ASCE 7 aus dem Gedächtnis")),
    ("en1.elevation.soft-storey-share", "1", "EN 1998-1 4.2.3.3(3)", "least stiffness of a storey over that of the storey above", 0.7, (f"{ABRUPT[0]}; this repository takes 0.70, the soft storey of ASCE 7 as recalled", f"{ABRUPT[1]}; dieses Repository nimmt 0,70 an, das weiche Geschoss nach ASCE 7 aus dem Gedächtnis")),
]
SPLIT = [
    ("en5.liquefaction.annex-b.procedure", "5", "EN 1998-5 Annex B", "Annex B procedure", "cyclic stress ratio against (N1)60, reference magnitude 7.5, factor CM for other magnitudes", "source not yet found (recollection of EN 1998-5 Annex B); the check follows this procedure but takes the curve, the magnitude factor and the fines correction from Youd et al. (2001)"),
    (f"{YOUD}.depth-reduction", "5", "Youd et al. 2001", "depth reduction r_d", "1 - 0.00765 z to 9.15 m, 1.174 - 0.0267 z to 23 m, 0.744 - 0.008 z to 30 m, 0.5 below", ("EN 1998-5 Annex B uses no depth reduction; this repository applies r_d of Youd et al. (2001) only in the comparison check", "EN 1998-5 Anhang B verwendet keine Tiefenabminderung; dieses Repository setzt r_d nach Youd et al. (2001) nur im Vergleichsnachweis an")),
    (f"{YOUD}.resistance", "5", "Youd et al. 2001", "liquefaction resistance", "clean-sand curve CRR 7.5, MSF = 10^2.24 / M^2.56, fines correction of (N1)60", ("this repository takes the resistance curve, the magnitude scaling and the fines correction of Youd et al. (2001) in place of the chart and the factor CM of EN 1998-5 Annex B", "dieses Repository nimmt die Widerstandskurve, die Magnitudenskalierung und die Feinkornkorrektur nach Youd et al. (2001) anstelle des Diagramms und des Beiwerts CM von EN 1998-5 Anhang B")),
]
DISPUTED = {"na4.bt.s": ("B-T", 1.25, 1.00), "na4.ct.s": ("C-T", 1.50, 1.25)}
GONE = ("en.torsion.simplified-bound",)
UNREAD = "; UNVERIFIED: not read from the printed standard, check it against the clause before release"


def block(entry):
    """🧱️ One entry as the registry writes it."""
    return "\n".join("  " + line for line in json.dumps(entry, ensure_ascii=False, indent=1).split("\n"))


def added(row):
    """🆕️ A row that awaits its reading of the print."""
    key, part, clause, symbol, value, evidence = row
    return {"id": f"ndp.en1998.{key}", "code": "EN 1998", "part": part, "clause": clause, "symbol": symbol, "recommended": value, "naDe": value, "unit": "", "source": {"document": "DIN EN 1998-1/NA:2023-11", "edition": "to be recorded at verification", "locator": clause}, "status": "unverified", "specRef": "combination patterns 2026-12-22: value written with its evidence note, not checked against the licensed edition", "asWritten": f"{symbol} = {value} as used by the artifact", "evidence": f"{evidence}{UNREAD}"}


def owned(entry, reason):
    """✋️ `entry` as an own assumption with its value unchanged."""
    sentence = [text[0].upper() + text[1:] + "." for text in reason]
    note = entry["evidence"].removesuffix(UNREAD)
    return entry | {"source": {"basis": "ownAssumption", "reason": dict(zip(("en", "de"), sentence))}, "specRef": "assumption used by the artifact", "asWritten": f"Assumed {entry['symbol']} = {entry['recommended']}", "evidence": f"Assumption of this repository, not a norm value. {note[0].upper()}{note[1:]}. It can never be verified against a print."}


def assumed(row):
    """✋️ A new own assumption with its reason in both languages."""
    return owned(added((*row[:5], "The value comes from recollection of another code")), row[5])


def split(row):
    """🌊️ A row of the split: a norm value with its evidence, or an own assumption with its reason in both languages."""
    entry = added((*row[:5], "Taken from Youd et al. (2001)" if isinstance(row[5], tuple) else row[5]))
    entry = owned(entry, row[5]) if isinstance(row[5], tuple) else entry
    return entry | {"specRef": "split of ndp.en1998.ref.liquefaction.youd-2001, 2026-12-22", "asWritten": f"{row[3]}: {row[4]}"}


def disputed(entry, ground, used, other):
    """⚠️ `entry` with the contradiction between registry and specification spelled out."""
    return entry | {"evidence": f"CONTRADICTION, not settled: the registry and the code use S = {used:.2f} for ground {ground}, the specification of this repository names S = {other:.2f} (DIN EN 1998-1/NA:2011); review-en1998-en1999.md item 18. S multiplies the spectrum, so the larger value in use gives the larger seismic action and is on the safe side. Every leading check that uses it says so. Check Table NA.4 of the licensed edition before release."}


def main():
    text = NDP.read_text(encoding="utf-8")
    entries = {e["id"]: e for e in json.loads(text)["entries"]}
    new, turned = [make(row) for make, rows in ((added, ROWS), (assumed, ASSUMED), (split, SPLIT)) for row in rows if f"ndp.en1998.{row[0]}" not in entries], 0
    changed = {key: disputed(entries[f"ndp.en1998.{key}"], *facts) for key, facts in DISPUTED.items()}
    for key, reason in OWN.items():
        entry = entries[f"ndp.en1998.{key}"]
        if "basis" not in entry["source"]:
            assert text.count(block(entry)) == 1, key
            text, turned = text.replace(block(entry), block(owned(entry, reason))), turned + 1
    for entry in new:
        after = entries[min(i for i in entries if i > entry["id"])]
        anchor = f'  {{\n   "id": "{after["id"]}",\n'
        assert text.count(anchor) == 1, after["id"]
        text, entries[entry["id"]] = text.replace(anchor, f"{block(entry)},\n{anchor}"), entry
    for key, entry in changed.items():
        old = block(entries[f"ndp.en1998.{key}"])
        assert text.count(old) == 1, key
        turned += old != block(entry)
        text = text.replace(old, block(entry))
    if whole := entries.pop(f"ndp.en1998.{YOUD}", None):
        assert text.count(block(whole) + ",\n") == 1
        text = text.replace(block(whole) + ",\n", "")
    for key in GONE:
        if row := entries.pop(f"ndp.en1998.{key}", None):
            assert text.count(block(row) + ",\n") == 1, key
            text, turned = text.replace(block(row) + ",\n", ""), turned + 1
    ids = [e["id"] for e in json.loads(text)["entries"]]
    assert ids == sorted(entries)
    if "--preview" in sys.argv:
        pathlib.Path(sys.argv[-1]).write_text(text, encoding="utf-8")
    if "--write" in sys.argv:
        NDP.write_text(text, encoding="utf-8")
    print("written" if "--write" in sys.argv else "dry run:", f"{len(new)} rows added, {turned} rows changed or removed, {len(ids)} entries")


if __name__ == "__main__":
    main()

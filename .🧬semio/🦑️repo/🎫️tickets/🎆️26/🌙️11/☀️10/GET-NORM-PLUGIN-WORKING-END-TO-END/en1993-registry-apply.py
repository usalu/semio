"""🗂️ Applies the EN 1993 registry turn: own-assumption sources for the bolt load-deformation constants, rows for the class 4 effective section and the fire reduction, and the Rust and oracle code that cites them. `python3 -I <script> <registry.json> <✳️any folder of EN 1993>`; run the registry generator afterwards. Refuses to run twice."""

import json, pathlib, sys

registry, subset = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
own = lambda en, de: {"basis": "ownAssumption", "reason": {"en": en, "de": de}}
norm = {"document": "EN 1993-1-2", "edition": "to be recorded at verification", "locator": "source not yet found"}

LAW = "EN 1993-1-8 3.12 prescribes no load-deformation law for a bolt; this repository uses the curve R = R_ult (1 - exp(-mu delta))^lambda of Crawford and Kulak (1971)", "EN 1993-1-8 3.12 schreibt kein Last-Verformungs-Gesetz für eine Schraube vor; dieses Repository verwendet die Kurve R = R_ult (1 - exp(-mu delta))^lambda nach Crawford und Kulak (1971)"
SOURCES = {f"ndp.en1993.1-8.3.12.ic.{key}": own(f"{LAW[0]} with {en}.", f"{LAW[1]} mit {de}.") for key, en, de in (("mu", "mu = 10 per mm", "mu = 10 je mm"), ("lambda", "lambda = 0.55", "lambda = 0,55"), ("delta-max", "a deformation of 8.64 mm at the farthest bolt", "einer Verformung von 8,64 mm an der äußersten Schraube"))}


def row(key, part, clause, symbol, value, source, written, evidence):
    return {"id": f"ndp.en1993.{key}", "code": "EN 1993", "part": part, "clause": clause, "symbol": symbol, "recommended": value, "naDe": value, "unit": "", "source": source, "status": "unverified", "specRef": "combination-patterns-task-2026-12-22.md", "asWritten": written, "evidence": evidence}


ROWS = [
    row("1-1.class4-effective-section", "1-1", "6.2.2.5", "effective section of class 4", "estimated effective section", own("The effective properties and centroid shifts of the class 4 section are not fully established; the resistance is an estimate of this repository.", "Die wirksamen Querschnittswerte und Schwerpunktverschiebungen des Querschnitts der Klasse 4 sind nicht vollständig bestimmt; der Widerstand ist eine Schätzung dieses Repositorys."), "Basis of every class 4 member resistance", "Assumption of this repository, not a norm value."),
    row("1-2.eta-fi.general", "1-2", "2.4.2(3)", "eta_fi", 0.65, norm, "Reduction of the ultimate effects to the fire situation", "Recalled, not compared with a printed edition; source not yet found."),
    row("1-2.eta-fi.storage", "1-2", "2.4.2(3)", "eta_fi with storage loads (category E)", 0.7, norm, "Reduction of the ultimate effects to the fire situation with storage loads", "Recalled, not compared with a printed edition; source not yet found."),
]

CHECKS = "🧬️schema/💡️inferences/⚖️checks/"
EDITS = [
    (CHECKS + "🧮️combinations/🦀️.rs", [
        ("acts on the member or its frame. Source of both values not yet found, no registry row yet.", "acts on the member or its frame."),
        ("    if storage { 0.7 } else { 0.65 }\n", "    semio_s_plugin_norm_compliance::ndp_number(if storage { \"ndp.en1993.1-2.eta-fi.storage\" } else { \"ndp.en1993.1-2.eta-fi.general\" }, document.annex)\n"),
    ]),
    (CHECKS + "🔗️special-checks/⏳️fatigue-fire-and-thin-walled-checks/🦀️.rs", [
        ("let eta_fi = fire_load_reduction(document, &member.id);", "let (eta_fi, eta_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| fire_load_reduction(document, &member.id));"),
        ("                    .ndps(&reduction_reads)\n                    .utilization(force_n(n_fi_ed)", "                    .ndps(&reduction_reads)\n                    .ndps(&eta_reads)\n                    .utilization(force_n(n_fi_ed)"),
    ]),
    (CHECKS + "🧱️member-checks/🧾️vid-checks/🧪️fatigue-fire-vids/🦀️.rs", [
        ("let eta_fi = fire_load_reduction(document, &member.id);", "let (eta_fi, eta_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| fire_load_reduction(document, &member.id));"),
        ("ndps: uls_ndps(&combos) })", "ndps: [uls_ndps(&combos), eta_reads].concat() })"),
    ]),
    (CHECKS + "🧱️member-checks/🦀️.rs", [
        ("""        for mut check in uls.checks {
            if class4_basis::needs_effective_section(class, &check.id) && !matches!(check.status, semio_s_plugin_norm_compliance::CheckStatus::NotApplicable | semio_s_plugin_norm_compliance::CheckStatus::Info) {
                check.explanation = loc(
                    &format!("Effective class 4 section properties and centroid shifts are not fully established; this estimated result is not a verified resistance. {}", check.explanation.en),
                    &format!("Wirksame Querschnittswerte und Schwerpunktverschiebungen der Klasse 4 sind nicht vollständig bestimmt; dieses Schätzergebnis ist kein verifizierter Widerstand. {}", check.explanation.de),
                );
                if check.status != semio_s_plugin_norm_compliance::CheckStatus::Fail {
                    check.status = semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis;
                    check.remedies.clear();
                }
            }
            report.push(check);
        }
""", """        for check in uls.checks {
            let estimated = class4_basis::needs_effective_section(class, &check.id);
            report.push(if estimated { check.citing(&["ndp.en1993.1-1.class4-effective-section"]) } else { check });
        }
"""),
    ]),
    ("🧬️schema/🧪️tests/⚖️compliance/🦀️.rs", [
        ("    assert!(bending.utilization > 1.0 && bending.status == CheckStatus::Fail && !bending.remedies.is_empty(), \"{bending:?}\");\n", "    assert!(bending.utilization > 1.0 && bending.status == CheckStatus::Fail && !bending.remedies.is_empty(), \"{bending:?}\");\n    assert!(bending.ndps().iter().any(|id| id == \"ndp.en1993.1-1.class4-effective-section\") && bending.explanation.en.contains(\"not fully established\") && bending.explanation.de.contains(\"nicht vollständig bestimmt\"), \"{bending:?}\");\n"),
    ]),
    ("🔮️oracles/🚦️check-outcome/🧭️families/🐍️.py", [
        ('i.startswith(("ndp.en1993.1-2.t31.ky.", "ndp.en1993.1-2.t31.ke."))] + action_cites', 'i.startswith(("ndp.en1993.1-2.t31.ky.", "ndp.en1993.1-2.t31.ke."))] + ["ndp.en1993.1-2.eta-fi." + ("storage" if eta_fi == 0.7 else "general")] + action_cites'),
    ]),
]

document = json.loads(registry.read_text(encoding="utf8"))
known = {entry["id"]: entry for entry in document["entries"]}
if any(added["id"] in known for added in ROWS): sys.exit("already applied")
texts = {}
for name, changes in EDITS:
    text = (subset / name).read_text(encoding="utf8")
    for old, new in changes:
        if text.count(old) != 1: sys.exit(f"{name}: expected once, found {text.count(old)}: {old[:80]}")
        text = text.replace(old, new)
    texts[name] = text
for key, source in SOURCES.items():
    known[key]["source"] = source
document["entries"] = sorted(document["entries"] + ROWS, key=lambda entry: entry["id"])
registry.write_text(json.dumps(document, ensure_ascii=False, indent=1) + "\n", encoding="utf8")
for name, text in texts.items():
    (subset / name).write_text(text, encoding="utf8")
print(f"{len(ROWS)} rows added, {len(SOURCES)} sources changed, {len(texts)} files edited")

import re,sys,json,glob
exec(open(sys.argv[0].replace('limits2.py','limits.py'),encoding='utf-8').read().split('# formulas')[0])
# tie beam
E_=I+'⚖️part-evaluators/🦀️.rs'; t=rd(E_)
i=t.index('    let mut d = CheckResult::assess(format!("en1998.5.{}.displacement", t.id)'); j=t.index('    report.push(d.build());\n',i)
t=t[:i]+'''    let d = CheckResult::assess(format!("en1998.5.{}.displacement", t.id), "DIN EN 1998-5", clause(), SubjectRef::new(&t.id, format!("{path}.displacementLimit"), lc(&t.id, &t.id)), lc("Tie beam relative displacement", "Relative Verschiebung des Fundamentbalkens")).annex(annex);
    let source = t.displacement_limit_source.trim();
    let basis = [
        Need::new(&t.id, &path, "displacementLimit", "admissible relative displacement", "zulässige Relativverschiebung", t.displacement_limit),
        Need::new(&t.id, &path, "displacementLimitSource", "source of the admissible displacement", "Quelle der zulässigen Verschiebung", if source.is_empty() { 0.0 } else { 1.0 }),
    ];
    let mut d = d.utilization(q_len(t.relative_displacement.abs()), floor_limit(q_len(t.displacement_limit))).explanation(lc(
        &format!("d={:.4} m between the footings against the entered limit {:.4} m, source “{source}”, over the span {:.2} m; the program does not check the source", t.relative_displacement, t.displacement_limit, t.span),
        &format!("d={:.4} m zwischen den Fundamenten gegen die eingegebene Grenze {:.4} m, Quelle „{source}“, auf der Spannweite {:.2} m; das Programm prüft die Quelle nicht", t.relative_displacement, t.displacement_limit, t.span),
    ));
    if !basis.iter().all(Need::is_met) {
        d = open(d, &basis);
    } else if t.relative_displacement.abs() > t.displacement_limit {
        d = d.remedy(Remedy::advisory(SubjectRef::new(&t.id, format!("{path}.relativeDisplacement"), lc("Relative displacement", "Relativverschiebung")), lc("Reduce the relative displacement of the footings, or design the tie beam for the larger one and enter the limit with its source.", "Relativverschiebung der Fundamente verringern oder den Fundamentbalken für die größere bemessen und die Grenze mit ihrer Quelle eingeben.")));
    } else {
        d = confirm(d, &[Need::new(&t.id, &path, "relativeDisplacement", "relative ground displacement of the two footings", "relative Bodenverschiebung der beiden Fundamente", t.relative_displacement.abs())]);
    }
'''+t[j:]
wr(E_,t)
# documents: the examples name the source of their limit, seismic-open-inputs keeps it missing
SRC='Structural calculation, section 4'; n=0
for p in glob.glob(S+'**/*.json',recursive=True):
    if '🧬️mutations' in p or '🪶️sqlite' in p or 'seismic-open-inputs' in p: continue
    t=rd(p); u=re.sub(r'("displacementLimitSource": ?)""',lambda m:m[1]+json.dumps(SRC),t)
    if u!=t: wr(p,u); n+=1; print('  source',p.split('✳️any/')[-1])
p=S+'🖼️assets/🏢️seismic-showcase/🏢️seismic-showcase/🗣️.dsl.semio'; ed(p,('0.01m 0.03m ""','0.01m 0.03m "'+SRC+'"'))
print('documents with a source',n)
# spec trace, JSON and its Rust twin carry the same sentences
for p in(S+'🧭️spec-trace/🔣️.json',S+'🧭️spec-trace/🦀️.rs'):
    ed(p,('the repository spec gives the displacement limit only as \'d = 0.6 ag S/g ... L\' with an elided term, so the limit is an input and not guessed;','the repository spec gives the displacement limit only as \'d = 0.6 ag S/g ... L\' with an elided term, so the limit is an input with its source, and the check stays open without one;'),
     ('mit ausgelassenem Term an, die Grenze ist daher eine Eingabe und wird nicht geraten;','mit ausgelassenem Term an, die Grenze ist daher eine Eingabe mit Quelle, ohne die der Nachweis offen bleibt;'),
     ('foundation stiffness ratio k_foundation / k_soil with the rigidity limit 1.5 and the radiation damping credited from it;','foundation stiffness ratio k_foundation / k_soil and the radiation damping that follows from it, for information, because no limit of the ratio is known to the repository;'),
     ('Steifigkeitsverhältnis k_Gründung / k_Boden mit der Starrheitsgrenze 1,5 und der daraus angerechneten Abstrahlungsdämpfung;','Steifigkeitsverhältnis k_Gründung / k_Boden und die daraus folgende Abstrahlungsdämpfung zur Information, weil dem Repository keine Grenze des Verhältnisses bekannt ist;'),
     ('the entered ratio must be at least 1.0, because isolation cannot shorten the period.','the entered ratio, from which the behaviour factor of the bridge follows, for information; without it the row stays open.'),
     ('das eingegebene Verhältnis muss mindestens 1,0 sein, weil eine Isolation die Periode nicht verkürzen kann.','das eingegebene Verhältnis, aus dem der Verhaltensbeiwert der Brücke folgt, zur Information; ohne die Eingabe bleibt die Zeile offen.'))
ed(S+'🧭️spec-trace/🔣️.json',('     ".planDims",\n',''))
ed(S+'🧭️spec-trace/🦀️.rs',('".planDims", ',''))
# oracles
O=S+'🔮️oracles/🚦️check-outcome/🐍️.py'
ed(O,('PLAN_GAP = ["ndp.en1998.en1.plan-gap-ratio"]\n','PLAN_GAP = ["ndp.en1998.en1.plan-gap-ratio"]\nSLENDERNESS = ["ndp.en1998.en1.plan.slenderness-max"]\nSETBACK = ["ndp.en1998.en1.elevation.setback-max"]\nABRUPT = ["ndp.en1998.en1.elevation.soft-storey-share", "ndp.en1998.en1.elevation.mass-ratio-max"]\nTHETA_MAX = ["ndp.en1998.en1.p-delta.theta-max"]\nCOMPRESSION_STEEL = ["ndp.en1998.en1.rc.beam.compression-steel-share"]\nSLOPE_SAFETY = "ndp.en1998.en5.slope.min-safety-factor"\n'),
 ('        out(f"en1998.5.{t[\'id\']}.displacement", abs(t["relativeDisplacement"]) / t["displacementLimit"])\n','        if t["displacementLimit"] > 0 and t["displacementLimitSource"].strip():\n            out(f"en1998.5.{t[\'id\']}.displacement", abs(t["relativeDisplacement"]) / t["displacementLimit"])\n        else:\n            opened(f"en1998.5.{t[\'id\']}.displacement")\n'),
 ('def tie_beams(doc, a_g, s, out, cited):','def tie_beams(doc, a_g, s, out, cited, opened):'),('against its admissible value."""\n    coefficient','against its admissible value, which counts only with a source."""\n    coefficient'),
 ('    tie_beams(doc, a_g, s, out, cited)\n','    tie_beams(doc, a_g, s, out, cited, lambda key: rows.append({"id": key, "utilization": 0.0, "status": "unverifiedBasis"}))\n'),
 ('    seismic_slopes(doc, a_g, s, cited)\n','    seismic_slopes(doc, a_g, s, lambda key, value: out(key, value, action + [SLOPE_SAFETY]))\n'),
 ('            out(f"en1998.1.{bid}.t1Given", b["t1GivenS"] / max(1.5 * ct_period, 1e-9))','            rows.append({"id": f"en1998.1.{bid}.t1Given", "utilization": 0.0, "status": "info", "value": t1} if b["t1GivenS"] > 0 else {"id": f"en1998.1.{bid}.t1Given", "utilization": 1.0, "status": "fail"})'),
 ('        smaller = min(lx, ly)\n        out(f"en1998.1.{bid}.planDims", min(0.01 / smaller, 1e6) if smaller > 0 else 1e6)\n',''),
 ('out(key, min(u, 1e9), psi_ids(','out(key, min(u, 1e9), ABRUPT + psi_ids('),
 ('max(lx, ly) / min(lx, ly) / 4)','max(lx, ly) / min(lx, ly) / 4, SLENDERNESS)'),('b.get("setbackRatio", 0.0), 0.0) / 0.20)','b.get("setbackRatio", 0.0), 0.0) / 0.20, SETBACK)'),
 ('min(theta / 0.2, 1e9), demand)','min(theta / 0.2, 1e9), demand + THETA_MAX)'),
 ('min(0.5 / ratio, 1e6) if ratio > 0 else 1e6)','min(0.5 / ratio, 1e6) if ratio > 0 else 1e6, COMPRESSION_STEEL)'),
 ('                    out(f"{base_id}.rc.rhoPrimeAbs", min(m["rhoPrime"] / max(m["rho"], 1e-6), 1e6))\n                    out(f"{base_id}.rc.noSteelClass", m["steelSectionClass"] / 0.5)\n',''),
 ('                        out(f"{base_id}.rc.omegaWdBeam", m["omegaWd"] / 0.30)','                        rows.append({"id": f"{base_id}.rc.omegaWdBeam", "utilization": 0.0, "status": "info", "value": m["omegaWd"]})'),
 ('def load_categories(doc):','''def implausible_entries(doc):
    """🚫️ One failing row per entered plan side below 1 cm, which no building has, and per steel section class on a reinforced concrete member."""
    row = lambda kind, path: {"id": f"en1998.integrity.{kind}.{path}", "utilization": 1.0, "status": "fail"}
    sides = [row("plan", f"buildings[id={b['id']}].{field}") for b in doc.get("buildings", []) for field in ("planWidthM", "planLengthM") if b[field] != 0 and b[field] < 0.01]
    return sides + [row("steelClass", f"buildings[id={b['id']}].members[id={m['id']}].steelSectionClass") for b in doc.get("buildings", []) for m in b.get("members", []) if m["material"].lower() in ("rc", "concrete") and m["steelSectionClass"] != 0]


def load_categories(doc):'''))
t=rd(O); m=re.findall(r'.*centres_beyond_plan\(doc\).*\n',t); print(m)
c=[l for l in m if not l.startswith('def')]; assert len(c)==1; wr(O,t.replace(c[0],c[0].replace('centres_beyond_plan(doc)','centres_beyond_plan(doc) + implausible_entries(doc)')))
A=S+'🔮️oracles/🌍️site-and-structures/🐍️.py'
ed(A,('''row(out, f"en1998.2.{br['id']}.periodRatio", ratio(1.0, br["periodRatio"]), "pass" if br["periodRatio"] >= 1.0 else "fail")''','''row(out, f"en1998.2.{br['id']}.periodRatio", 0.0, "info", br["periodRatio"])'''),
 ('        util = ratio(1.5, r)\n',''),('''.radiationDamping", max(util, 1.0) if r < 1.5 else util, "fail" if r < 1.5 - 1e-12 else "pass")''','''.radiationDamping", 0.0, "info", r)'''))
B=S+'🔮️oracles/🪨️geotechnical-details/🐍️.py'
ed(B,('math.pi / (beta * length), "pass" if beta * length >= math.pi else "fail")','math.pi / (beta * length) if long else 0.0, "pass" if long else "unverifiedBasis")'),
 ('    fixed = f["pileHeadFixed"] >= 0.5\n    row(','    fixed, long = f["pileHeadFixed"] >= 0.5, beta * length >= math.pi\n    row('),
 ('long pile beta L >= pi (`pile.length`)','long pile beta L >= pi (`pile.length`), outside of which neither the length nor a passing moment gets a verdict'),
 ('''    row(out, f"en1998.5.{f['id']}.pile.moment", min(util, 1.0e6), verdict(util, unverified(contrast_ids + kinematic_ids, annex)))''','''    judged = verdict(util, unverified(contrast_ids + kinematic_ids, annex))
    row(out, f"en1998.5.{f['id']}.pile.moment", *((min(util, 1.0e6), judged) if long or judged == "fail" else (0.0, "unverifiedBasis")))'''))
N=S+'🔮️oracles/🕳️missing-inputs/🐍️.py'
ed(N,('''    for t in doc.get("tieBeams", []):\n        out(''','''    for b in doc.get("bridges", []):
        out(f"en1998.2.{b['id']}.periodRatio", b["periodRatio"])
    for f in doc.get("foundations", []):
        out(f"en1998.5.{f['id']}.radiationDamping", f["kFoundation"], f["kSoil"])
    for t in doc.get("tieBeams", []):
        out('''))

O = A / "🔮️oracles/🚦️check-outcome/🐍️.py"
sub(O, (
'''def divide(demand, capacity):
    return demand / capacity if capacity > 0 else None
''', '''CAP = 1.0e6


def divide(demand, capacity):
    """➗️ Demand over capacity; without a capacity any demand fails with the largest ratio a report shows."""
    return min(demand / capacity, CAP) if capacity > 0 else CAP if demand > 0 else 0.0
''', 1), (
'''def missing_inputs(doc):''', '''def zero_psi(doc, variable):
    """0️⃣ Whether a justified project value sets a combination factor of the action to 0 against the annex (EN 1990 A1.1: a deviation is a choice, a forgotten value is none); the later row of a factor wins."""
    annex, chosen = "De" if doc["annex"] == "De" else "En", {}
    names = {"", variable["id"], variable["category"], variable["group"], comp.category(variable["category"], doc["altitudeM"])}
    for row in doc["factorOverrides"]:
        if row["factor"].startswith("psi") and row["target"].strip() in names and row["justification"].strip() and 0 <= row["value"] <= 1:
            chosen[row["factor"]] = row["value"]
    return any(value == 0 != comp.psi_of(annex, comp.category(variable["category"], doc["altitudeM"]))[int(name[3:])] for name, value in chosen.items())


def unknown_actions(doc, member):
    """🕳️ The classes of the declared actions whose part in the combinations is not known (EN 1990 6.4.3.1: a combination holds every action that can occur at the same time): no entry for the member, no magnitude, snow without the altitude that selects its factors (Table A1.1), a factor of 0 that may be forgotten. An influence of 0 says that the action does not reach the member."""
    influence = {}
    for effect in doc["effects"]:
        if effect["memberId"] == member["id"]:
            influence.setdefault(effect["actionId"], effect["influence"])
    classes = set()
    for name, table, size in (("G", "permanents", "gk"), ("Q", "variables", "qk"), ("A", "accidentals", "ad"), ("E", "seismics", "aEk")):
        for action in doc[table]:
            if influence.get(action["id"]) == 0:
                continue
            snow = name == "Q" and action["category"].startswith("snow") and action["category"] in ("snow", "snow_high") and doc["altitudeM"] == 0
            if action["id"] not in influence or action[size] == 0 or snow or name == "Q" and zero_psi(doc, action):
                classes.add(name)
    return classes


def left_open(doc):
    """⚖️ The checks that rest on a forgotten entry: met, they prove nothing and stay open; failed, they stay failed, because the known part alone exceeds the limit."""
    rows = set()
    for m in doc["members"]:
        mid, unknown = m["id"], unknown_actions(doc, m)
        if unknown & {"G", "Q"}:
            rows |= {f"en1990.{family}.{mid}.{equation}{side}" for family in ("str", "geo") for equation in ("6.10", "6.10a", "6.10b") for side in ("", ".min")}
            rows |= {f"en1990.{row}{side}" for row in (f"geo.{mid}.set-c", f"a2.transient.{mid}", *(f"sls.{mid}.{equation}" for equation in ("6.14b", "6.15b", "6.16b"))) for side in ("", ".min")}
            rows |= {f"en1990.equ.destab.{mid}", f"en1990.equ.stab.{mid}"}
        if "Q" in unknown:
            rows.add(f"en1990.fat.{mid}")
        for equation, design in (("6.11b", "A"), ("6.12b", "E")):
            if unknown & {"G", "Q", design}:
                rows |= {f"en1990.{equation}.{mid}{part}{side}" for part in ("", ".geo") for side in ("", ".min")}
        if 0 in (m["deflectionW1"], m["deflectionW3"]):
            rows.add(f"en1990.a14.deflection.{mid}")
        if m["deflectionW3"] == 0:
            rows.add(f"en1990.a14.deflection-w3.{mid}")
    for sls in doc["bridgeSls"]:
        rows |= {f"en1990.a2.{key}.{sls['memberId']}.{sls['id']}" for key, field in (("acceleration", "deckAcceleration"), ("twist", "deckTwist"), ("deflection", "bridgeDeflection")) if sls[field] == 0}
    for analysis in doc["reliabilityAnalyses"]:
        if analysis["actionMean"] == 0 or analysis["secondActionMean"] == 0 and analysis["secondActionSd"] > 0:
            rows.add(f"en1990.annex-c.form.{analysis['id']}")
    for series in doc["testSeries"]:
        if series["stdDev"] == 0 and series["variationKnown"] <= 0:
            rows.add(f"en1990.annex-d.{series['id']}")
        if series["theoryVariation"] == 0:
            rows.add(f"en1990.annex-d.{series['id']}.standard")
    return rows


def missing_inputs(doc):''', 1), (
'''    for m in doc["members"]:
        mid, sls = m["id"], decks.get(m["id"])
''', '''    if doc["designWorkingLifeYears"] == 0 and doc["designWorkingLifeCategory"] in DWL:
        rows |= dict.fromkeys(["en1990.table-2.1.design-working-life"] + ["en1990.a2.working-life"] * (kind != "building"), "unverifiedBasis")
    if any(zero_psi({**doc, "factorOverrides": [row]}, variable) for row in doc["factorOverrides"] for variable in doc["variables"]):
        rows |= {f"en1990.override.{row['id']}": "unverifiedBasis" for row in doc["factorOverrides"] if any(zero_psi({**doc, "factorOverrides": [row]}, variable) for variable in doc["variables"])}
    for m in doc["members"]:
        mid, sls = m["id"], decks.get(m["id"])
        if not any(action["value"] for action in actions_of(doc, m)):
            rows[f"en1990.actions.{mid}"] = "unverifiedBasis" if unknown_actions(doc, m) else "notApplicable"
        else:
            criteria = {f"en1990.sls.{mid}.{equation}": m[field] > 0 for equation, field in (("6.14b", "slsLimitChar"), ("6.15b", "slsLimitFreq"), ("6.16b", "slsLimitQp"))}
            rows |= {key: "unverifiedBasis" if any(criteria.values()) else "notApplicable" for key, entered in criteria.items() if not entered}
''', 1), (
'''        elif min(analysis["resistanceSd"], analysis["actionSd"]) < 0:''', '''        elif min(analysis["resistanceSd"], analysis["actionSd"]) <= 0 or doc["referencePeriodYears"] <= 0:''', 1), (
'''        if series["required"] <= 0 or series["sampleSize"] < 3 and series["variationKnown"] <= 0:''', '''        if series["required"] <= 0 or not determinate(series):''', 1), (
'''def xd_ok(series):''', '''def determinate(series):
    """🧪️ Whether Table D1 has a k_n for the series: one test with a known coefficient of variation, three without."""
    return series["sampleSize"] >= (1 if series["variationKnown"] > 0 else 3) and series["mean"] > 0 and series["conversionFactor"] > 0


def xd_ok(series):''', 1), (
'''    base = comp.snapshot(doc)
''', '''    complete = {**doc, "testSeries": [series for series in doc["testSeries"] if determinate(series)], "reliabilityAnalyses": [analysis for analysis in doc["reliabilityAnalyses"] if min(analysis["resistanceSd"], analysis["actionSd"]) > 0], "fatigueSpectra": [bin for bin in doc["fatigueSpectra"] if min(bin["detailCategory"], bin["stressRange"], bin["cycles"]) > 0], "referencePeriodYears": doc["referencePeriodYears"] if doc["referencePeriodYears"] > 0 else 50.0}
    base = comp.snapshot(complete)
''', 1), (
'''        if (doc["structureKind"] == "footbridge" or rail) and sls["deckAccelerationLimit"] > 0:
            put(f"en1990.a2.acceleration.{key}", abs(sls["deckAcceleration"]) / sls["deckAccelerationLimit"])
        if rail and sls["deckTwistLimit"] > 0:
            put(f"en1990.a2.twist.{key}", abs(sls["deckTwist"]) / sls["deckTwistLimit"])
''', '''        if (doc["structureKind"] == "footbridge" or rail) and (sls["deckAccelerationLimit"] > 0 or sls["deckAcceleration"] != 0):
            put(f"en1990.a2.acceleration.{key}", divide(abs(sls["deckAcceleration"]), sls["deckAccelerationLimit"]))
        if rail and (sls["deckTwistLimit"] > 0 or sls["deckTwist"] != 0):
            put(f"en1990.a2.twist.{key}", divide(abs(sls["deckTwist"]), sls["deckTwistLimit"]))
''', 1), (
'''            STATUS[f"en1990.actions.missing.{mid}"] = "warning"
        for kind, field in''', '''            STATUS[f"en1990.actions.missing.{mid}"] = "unverifiedBasis"
        if not any(action["value"] for action in actions_of(doc, m)):
            base = {key: value for key, value in base.items() if not re.search(rf"\\.{re.escape(mid)}(\\.|$)", key) or ".fat.damage." in key}
        for kind, field in''', 1), (
'''key.endswith(("6.10", "6.10a", "6.10b", ".min")) and m[field] > 0:
                    put(key, value / m[field])''', '''key.endswith(("6.10", "6.10a", "6.10b", ".min")) and not key.startswith(f"en1990.geo.{mid}.set-c"):
                    put(key, divide(value, m[field]))''', 1), (
'''        acts = actions_of(doc, m)
        w = comp.worst(comp.combos(acts, "6.10", annex, domain, "equ", kfi), True)
        dst, stb = w[0], -w[1]
        put(f"en1990.equ.destab.{mid}", divide(max(dst - stb, 0.0), m["rdEquDestab"]))
        put(f"en1990.equ.stab.{mid}", divide(dst, m["rdEquStab"] + stb))
        if m["deflectionLimitRatio"] > 0 and m["span"] > 0:
''', '''        acts = actions_of(doc, m)
        if any(action["value"] for action in acts):
            w = comp.worst(comp.combos(acts, "6.10", annex, domain, "equ", kfi), True)
            dst, stb = w[0], -w[1]
            put(f"en1990.equ.destab.{mid}", divide(max(dst - stb, 0.0), m["rdEquDestab"]))
            put(f"en1990.equ.stab.{mid}", divide(dst, m["rdEquStab"] + stb))
        if m["deflectionLimitRatio"] > 0 and m["span"] > 0:
''', 1), (
'''            if m["deflectionLimitRatioW3"] > 0:
                put(''', '''        if m["deflectionLimitRatioW3"] > 0 and m["span"] > 0:
            put(''', 1), (
'''        if m["vibrationFrequencyMin"] > 0 and m["vibrationFrequency"] > 0:
            put(f"en1990.a14.vibration.{mid}", m["vibrationFrequencyMin"] / m["vibrationFrequency"])
        if m["rdFat"] > 0:
''', '''        if m["vibrationFrequencyMin"] > 0:
            put(f"en1990.a14.vibration.{mid}", divide(m["vibrationFrequencyMin"], m["vibrationFrequency"]))
        if m["rdFat"] > 0 and f"en1990.fat.{mid}" in base:
''', 1), (
'''        if xd:
            put(f"en1990.annex-d.{series['id']}", series["required"] / xd)
''', '''        if xd is not None:
            put(f"en1990.annex-d.{series['id']}", divide(series["required"], xd))
''', 1), (
'''        if beta:
            b1, b50 = comp.BETA[rc]
            put(f"en1990.annex-c.form.{analysis['id']}", comp.beta_target(b1, b50, doc["referencePeriodYears"]) / beta)
    if doc["betaComputed"] > 0:
        put("en1990.annex-c.beta", base["_limit.en1990.annex-c.beta"] / doc["betaComputed"])
''', '''        second = analysis["secondActionSd"]
        if beta is not None and second > 0:
            normal = {analysis[f"{name}Distribution"] for name in ("resistance", "action", "secondAction")} == {"normal"}
            beta = (analysis["resistanceMean"] - analysis["actionMean"] - analysis["secondActionMean"]) / math.sqrt(analysis["resistanceSd"] ** 2 + analysis["actionSd"] ** 2 + second**2) if normal else None
        if beta is not None:
            b1, b50 = comp.BETA[rc]
            put(f"en1990.annex-c.form.{analysis['id']}", divide(comp.beta_target(b1, b50, complete["referencePeriodYears"]), beta))
    put("en1990.annex-c.beta", divide(base["_limit.en1990.annex-c.beta"], doc["betaComputed"]))
''', 1), (
'''    for key, value in rows.items():
        verdict = STATUS.get(key, "pass" if value <= 1.0 + 1e-9 else "warning" if key.startswith(RECOMMENDED) else "fail")
''', '''    forgotten = left_open(doc)
    for key, value in rows.items():
        verdict = STATUS.get(key, "pass" if value <= 1.0 + 1e-9 else "warning" if key.startswith(RECOMMENDED) else "fail")
        if key in forgotten and value <= 1.0 + 1e-9 and verdict in ("pass", "warning"):
            verdict = "unverifiedBasis"
''', 1))
sub(A / "🧪️tests/🚄️rail-and-overrides-en1990-1/🐍️.py", (
'''            status = "warning"
''', '''            status = "warning" if value else "unverifiedBasis"
''', 1))

def document(name): return json.loads((F / name / "🔣️.json").read_text())
def forget(row, **values): row.update(values)
building = document("annex-en-610ab-pass")
building.update(projectId="forgotten-entries-building", altitudeM=0.0, designWorkingLifeYears=0.0)
building["variables"].append({"id": "S-roof", "category": "snow", "qk": 10000.0, "group": ""})
building["effects"] = [effect for effect in building["effects"] if effect["actionId"] != "G-inf"] + [{"memberId": "beam-B1", "actionId": "S-roof", "influence": 1.0}]
forget(building["members"][0], deflectionW1=0.0, deflectionW3=0.0, slsLimitChar=100000.0, slsLimitFreq=0.0)
forget(building["reliabilityAnalyses"][0], actionMean=0.0)
forget(building["testSeries"][0], stdDev=0.0)
building["cases"] = [{"id": "case-e90-24", "labelEn": "Serviceability of buildings", "labelDe": "Gebrauchstauglichkeit Hochbau", "entryId": "E90.24", "numbers": [{"id": "span", "value": 6.0}, {"id": "w1", "value": 0.0}, {"id": "w2", "value": 3.0}, {"id": "w3", "value": 11.25}], "texts": []}]
rail = document("missing-inputs-rail")
rail.update(projectId="forgotten-entries-rail", designWorkingLifeYears=0.0, designWorkingLifeCategory=5, effects=[])
rail["factorOverrides"] = [{"id": "ov-psi0-wind", "factor": "psi0", "target": "Q-wind", "value": 0.0, "justification": "Site study"}]
forget(rail["bridgeSls"][0], deckTwist=0.0, bridgeDeflection=0.0, bridgeDeflectionLimit=0.03)
for name, doc in (("forgotten-entries-building", building), ("forgotten-entries-rail", rail)):
    pending[F / name / "🔣️.json"] = json.dumps(doc, ensure_ascii=False, indent=2) + "\n"

for name in ("material-pass", "analysis-pass", "geometry-pass"):
    path = F.parent / "🚄️rail-and-overrides" / name / "🔣️.json"
    source, plausible = path.read_text(), document("annex-all-pass")["testSeries"][0]
    doc = json.loads(source)
    assert json.dumps(doc, ensure_ascii=False, indent=2) == source.rstrip("\n"), name
    doc["testSeries"][0].update({key: plausible[key] for key in ("sampleSize", "mean", "stdDev", "variationKnown", "conversionFactor", "required")})
    pending[path] = json.dumps(doc, ensure_ascii=False, indent=2) + source[len(source.rstrip("\n")):]

G = A / "🧪️tests/🚦️check-outcome-en1990-1/🥒️.feature"
rows = [("forgotten-entries-building", check, status, value) for check, status, value in (
    ("en1990.actions.missing.beam-B1", "unverifiedBasis", "0"), ("en1990.str.beam-B1.6.10a", "unverifiedBasis", "0.585"), ("en1990.geo.beam-B1.set-c", "unverifiedBasis", "0.513666667"),
    ("en1990.equ.stab.beam-B1", "unverifiedBasis", "0.8675"), ("en1990.6.11b.beam-B1", "unverifiedBasis", "0.5"), ("en1990.6.12b.beam-B1.geo", "unverifiedBasis", "0.506666667"),
    ("en1990.a2.transient.beam-B1", "unverifiedBasis", "0.435"), ("en1990.sls.beam-B1.6.14b", "fail", "1.37"), ("en1990.sls.beam-B1.6.15b", "unverifiedBasis", "0"),
    ("en1990.a14.deflection.beam-B1", "unverifiedBasis", "0.0416666667"), ("en1990.a14.deflection-w3.beam-B1", "unverifiedBasis", "0"), ("en1990.table-2.1.design-working-life", "unverifiedBasis", "0"),
    ("en1990.annex-c.form.rel-1", "unverifiedBasis", "0.488546503"), ("en1990.annex-d.tes-1", "unverifiedBasis", "0.694444444"))]
rows += [("forgotten-entries-rail", check, "unverifiedBasis", "0") for check in (
    "en1990.actions.beam-B1", "en1990.actions.missing.beam-B1", "en1990.a2.working-life", "en1990.a2.acceleration.beam-B1.bri-1", "en1990.a2.twist.beam-B1.bri-1", "en1990.a2.deflection.beam-B1.bri-1", "en1990.override.ov-psi0-wind")]
sub(G, (
"an action without an effect row for a member, which counts as zero, while an entered 0 does not warn;", "", 1), (
"unverifiedBasis where the check would pass or warn but cites", "unverifiedBasis where the check would pass or warn but rests on an entry that is missing or 0 and can be forgotten (an action without an effect row, a magnitude, a deflection, a mean value), while an entered influence of 0 states that the action does not reach the member; unverifiedBasis also where it cites", 1),
*[(f"| warn-act-0{n} | shared://🚦️check-outcome/{doc}/🔣️.json | en1990.actions.missing.beam-B1 | warning |", f"| warn-act-0{n} | shared://🚦️check-outcome/{doc}/🔣️.json | en1990.actions.missing.beam-B1 | unverifiedBasis |", 1) for n, doc in ((1, "traffic-groups-warning"), (2, "traffic-group-table-warning"))])
pending[G] = pending[G].rstrip("\n") + "\n" + "".join(f"      | {'fail' if status == 'fail' else 'pass'}-zero-{n:02d} | shared://🚦️check-outcome/{doc}/🔣️.json | {check} | {status} | {value} | 1e-6 |\n" for n, (doc, check, status, value) in enumerate(rows, 1))

C = I / "🧪️tests/🔬️compliance-report/🦀️.rs"
sub(C, (
'''    assert_eq!(status_of(&report, "en1990.actions.beam-B1"), CheckStatus::NotApplicable);
    assert_eq!(status_of(&report, "en1990.actions.missing.beam-B1"), CheckStatus::Warning);
''', '''    assert_eq!(status_of(&report, "en1990.actions.beam-B1"), CheckStatus::UnverifiedBasis);
    assert_eq!(status_of(&report, "en1990.actions.missing.beam-B1"), CheckStatus::UnverifiedBasis);
''', 1), (
'''/// 🕳️ A missing effect row warns and names the actions; an entered zero is a statement, not a gap, and changes no other check.
#[test]
fn an_action_without_an_effect_row_warns_and_an_entered_zero_does_not() {''', '''/// 🕳️ A missing effect row leaves the combinations open and names the actions; an entered zero is a statement, not a gap, and changes no utilisation.
#[test]
fn an_action_without_an_effect_row_leaves_the_combinations_open_and_an_entered_zero_does_not() {''', 1), (
'''.expect("warning");
    assert_eq!((check.status, check.utilization, check.evidence_only), (CheckStatus::Warning, 0.0, true));
''', '''.expect("missing effects");
    assert_eq!((check.status, check.utilization, check.evidence_only), (CheckStatus::UnverifiedBasis, 0.0, true));
''', 1), (
'''.map(|check| (check.id.clone(), check.status, check.utilization)).collect::<Vec<_>>();
    let filled''', '''.map(|check| (check.id.clone(), check.utilization)).collect::<Vec<_>>();
    let filled''', 1), (
'''    assert_eq!(verdicts(&filled), verdicts(&report));
''', '''    assert_eq!(verdicts(&filled), verdicts(&report));
    assert!(report.checks.iter().any(|check| check.id.starts_with("en1990.str.beam-B1") && check.explanation.en.contains("missing or 0 for Q-wind.")));
    assert!(filled.checks.iter().all(|check| !check.explanation.en.contains("missing or 0 for")), "a stated 0 opens nothing");
''', 1), (
'''fn an_entered_zero_beside_a_limit_passes_and_is_named_in_both_languages() {''', '''fn an_entered_zero_beside_a_limit_stays_open_and_is_named_in_both_languages() {''', 1), (
'''    for id in ["en1990.a2.deflection.beam-B1.bri-1", "en1990.a14.deflection-w3.beam-B1"] {''', '''    for (id, field) in [("en1990.a2.deflection.beam-B1.bri-1", "bridgeDeflection"), ("en1990.a14.deflection-w3.beam-B1", "deflectionW3")] {''', 1), (
'''        assert!(matches!(check.status, CheckStatus::Pass | CheckStatus::UnverifiedBasis), "{id}: {:?}", check.status);
        assert!(check.explanation.en.contains("The entered value is 0.") && check.explanation.de.contains("Der eingetragene Wert ist 0."), "{id}: {:?}", check.explanation);
''', '''        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{id}");
        assert!(check.explanation.en.contains(&format!("missing or 0 for {field}.")) && check.explanation.de.contains(&format!("oder ist 0 für {field}.")), "{id}: {:?}", check.explanation);
''', 1), (
'''/// 🏷️ A document named `-pass`''', '''/// 🕳️ Every check that rests on a forgotten entry stays open, explains itself in both languages and names the field.
#[test]
fn forgotten_entries_leave_the_checks_open_and_name_the_field() {
    let building = [
        ("en1990.str.beam-B1.6.10a", "effects"),
        ("en1990.str.beam-B1.6.10a", "altitudeM"),
        ("en1990.geo.beam-B1.set-c", "effects"),
        ("en1990.equ.stab.beam-B1", "effects"),
        ("en1990.6.11b.beam-B1", "effects"),
        ("en1990.6.12b.beam-B1.geo", "effects"),
        ("en1990.a2.transient.beam-B1", "effects"),
        ("en1990.actions.missing.beam-B1", "effects"),
        ("en1990.sls.beam-B1.6.15b", "slsLimitFreq"),
        ("en1990.a14.deflection.beam-B1", "deflectionW1"),
        ("en1990.a14.deflection-w3.beam-B1", "deflectionW3"),
        ("en1990.table-2.1.design-working-life", "designWorkingLifeYears"),
        ("en1990.annex-c.form.rel-1", "actionMean"),
        ("en1990.annex-d.tes-1", "stdDev"),
        ("en1990.e90.24.w-net-fin.case-e90-24", "w1"),
    ];
    let rail = [
        ("en1990.actions.beam-B1", "effects"),
        ("en1990.table-2.1.design-working-life", "designWorkingLifeYears"),
        ("en1990.a2.working-life", "designWorkingLifeYears"),
        ("en1990.a2.acceleration.beam-B1.bri-1", "deckAcceleration"),
        ("en1990.a2.twist.beam-B1.bri-1", "deckTwist"),
        ("en1990.a2.deflection.beam-B1.bri-1", "bridgeDeflection"),
        ("en1990.override.ov-psi0-wind", "factorOverrides"),
    ];
    for (name, rows) in [("forgotten-entries-building", &building[..]), ("forgotten-entries-rail", &rail[..])] {
        let report = evaluate(&missing_input_document(name));
        for (id, field) in rows {
            let check = report.checks.iter().find(|check| check.id == *id).unwrap_or_else(|| panic!("{name}: {id} is missing"));
            assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{name}: {id}");
            assert!(check.remedies.iter().any(|remedy| remedy.target.path.contains(field)), "{name}: {id} names {field}: {:?}", check.remedies);
            assert!(check.explanation.en != check.explanation.de && !check.explanation.de.is_empty(), "{name}: {id}");
        }
    }
}

/// ⚖️ A forgotten entry softens no failure that the entered values prove alone.
#[test]
fn a_proven_failure_stays_a_failure_beside_a_forgotten_entry() {
    let mut doc = missing_input_document("forgotten-entries-building");
    let member = &mut doc.members[0];
    (member.rd_str, member.rd_geo, member.rd_equ_stab, member.deflection_w2) = (1.0e4, 1.0e4, 0.0, 0.5);
    doc.reliability_analyses[0].resistance_mean = 1.0e4;
    doc.test_series[0].required = 100.0;
    doc.cases[0].numbers.iter_mut().find(|number| number.id == "w2").expect("w2").value = 300.0;
    let report = evaluate(&doc);
    for id in ["en1990.str.beam-B1.6.10a", "en1990.geo.beam-B1.set-c", "en1990.equ.stab.beam-B1", "en1990.6.11b.beam-B1", "en1990.sls.beam-B1.6.14b", "en1990.a14.deflection.beam-B1", "en1990.annex-c.form.rel-1", "en1990.annex-d.tes-1", "en1990.e90.24.w-net-fin.case-e90-24"] {
        assert_eq!(status_of(&report, id), CheckStatus::Fail, "{id}");
    }
}

/// 🌨️ The altitude decides the ψ factors of snow: 0 leaves the combinations with snow open, a stated altitude and an influence of 0 do not.
#[test]
fn snow_without_an_altitude_leaves_the_combinations_open() {
    let mut doc = missing_input_document("forgotten-entries-building");
    let named = |doc: &En1990Snapshot| evaluate(doc).checks.iter().any(|check| check.id == "en1990.str.beam-B1.6.10a" && check.remedies.iter().any(|remedy| remedy.target.path == "altitudeM"));
    assert!(named(&doc));
    doc.altitude_m = 120.0;
    assert!(!named(&doc));
    doc.altitude_m = 0.0;
    doc.effects.iter_mut().filter(|effect| effect.action_id == "S-roof").for_each(|effect| effect.influence = 0.0);
    assert!(!named(&doc));
}

/// 🏷️ A document named `-pass`''', 1))

README = next(parent for parent in A.parents if parent.name == "⚖️en1990") / "README.md"
if README.is_file():
    sub(README, (
"An action without an effect row for the member counts as zero and gives a warning that names it; enter 0 for an action that does not reach the member.",
"An entry that is missing or 0 and may be forgotten (an action without an effect row or magnitude, the altitude beside snow, a deflection, a criterion C_d, a mean value) never makes a check pass: the check stays open as \"Unverified basis\" and names the field, unless the other entries already prove a failure. An influence of 0 says that the action does not reach the member.", 1), (
"Eine Einwirkung ohne Wirkungszeile für das Bauteil zählt als null und ergibt eine Warnung, die sie nennt; für eine Einwirkung, die das Bauteil nicht erreicht, 0 eintragen.",
"Ein Eintrag, der fehlt oder 0 ist und vergessen sein kann (eine Einwirkung ohne Wirkungszeile oder Größe, die Höhe neben Schnee, eine Durchbiegung, ein Kriterium C_d, ein Mittelwert), lässt keinen Nachweis bestehen: Der Nachweis bleibt als \"Ungeprüfte Grundlage\" offen und nennt das Feld, es sei denn, die übrigen Einträge belegen bereits, dass er nicht erfüllt ist. Ein Einfluss von 0 sagt, dass die Einwirkung das Bauteil nicht erreicht.", 1))

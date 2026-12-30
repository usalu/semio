"""✂️ Cuts `en1990-reads.patch` from the tree it is started in: the EN 1990 checks read and cite the 53 rows of `en1990-registry-rows-2026-12-23.json`. Usage from the repository root: python3 en1990-reads-patch.py <patch file>. Changes nothing in the tree."""
import pathlib, re, subprocess, sys, tempfile
NORM = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/"
A = NORM + "🏅️standards/🔖️1/🪆️subsets/✳️any/"
I = A + "🧬️schema/💡️inferences/"
C = I + "⚖️checks/"
READS = "semio_s_plugin_norm_compliance::record_ndp_reads"

def calls(text, name, annex):
    return re.sub(rf"(?<![\w`.]){name}\((?=[^)])(?!annex)", f"{name}({annex}, ", text)

edits = {}
edits[C + "📜️ndp-tables/🦀️.rs"] = [
(r'''/// 📕️ Why a met comparison with a value that only the code holds stays open: it has no registry entry and was not compared with the printed standard.
pub fn coded_value_note(source_en: &str, source_de: &str) -> LocalizedCopy {
    LocalizedCopy::new(format!("The check stays open: the value of {source_en} is not in the registry of normative values and has not been compared with the printed standard."), format!("Der Nachweis bleibt offen: Der Wert aus {source_de} steht nicht im Register der Normwerte und ist nicht mit der gedruckten Norm verglichen."))
}

''', ''),
(r'''/// 📅 EN 1990 Table 2.1 indicative design working life [years] of a category.
pub fn design_working_life_indicative(category: u8) -> Option<(f64, f64)> {
    match category {
        1 => Some((10.0, 10.0)),
        2 => Some((10.0, 30.0)),
        3 => Some((15.0, 30.0)),
        4 => Some((50.0, 50.0)),
        5 => Some((100.0, 100.0)),
        _ => None,
    }
}

/// 👷 Annex B Tables B4 and B5: the recommended DSL and IL level of a reliability class.
pub fn annex_b_levels(reliability_class: u8) -> Option<(u8, u8)> {
    matches!(reliability_class, 1..=3).then_some((reliability_class, reliability_class))
}
''', r'''/// 📅 EN 1990 Table 2.1 indicative design working life [years] of a category, the registry rows `ndp.en1990.working-life.category-<n>.<min|max>`.
pub fn design_working_life_indicative(annex: AnnexChoice, category: u8) -> Option<(f64, f64)> {
    let bound = |side: &str| ndp(annex, &format!("ndp.en1990.working-life.category-{category}.{side}"));
    matches!(category, 1..=5).then(|| (bound("min"), bound("max")))
}

/// 🌉️ The design working life [years] of a bridge (A2.1(1)).
pub fn bridge_working_life(annex: AnnexChoice) -> f64 {
    ndp(annex, "ndp.en1990.a2.working-life")
}

/// 👷 Annex B Tables B4 (`dsl`) and B5 (`il`): the recommended level of a reliability class, `None` outside RC1..RC3.
pub fn annex_b_level(annex: AnnexChoice, table: &str, reliability_class: u8) -> Option<f64> {
    semio_s_plugin_norm_compliance::ReliabilityClass::from_number(reliability_class).map(|class| ndp(annex, &format!("ndp.en1990.annex-b.{table}.rc{}", class.number())))
}

/// 🪜️ The reliability class that belongs to a consequence class (Annex B.3), `None` outside CC1..CC3.
pub fn reliability_class_of(annex: AnnexChoice, consequence_class: u8) -> Option<f64> {
    annex_b_level(annex, "rc-of-cc", consequence_class)
}
'''),
]
edits[C + "📈️reliability-math/🦀️.rs"] = [
('outside, ±1.0 for the dominant and ±0.4 for the other variable.', 'outside, the registry rows `ndp.en1990.form.alpha_dominant` and `ndp.en1990.form.alpha_other` for the dominant and the other variable.'),
('''    } else if ratio >= hi {
        (0.4, -1.0)
    } else {
        (1.0, -0.4)
    }
''', '''    } else {
        let (dominant, other) = (ndp(annex, "ndp.en1990.form.alpha_dominant"), ndp(annex, "ndp.en1990.form.alpha_other"));
        if ratio >= hi { (other, -dominant) } else { (dominant, -other) }
    }
'''),
('''const KN_NODES: [f64; 11] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 20.0, 30.0, f64::INFINITY];
const KN_V_KNOWN: [f64; 11] = [2.31, 2.01, 1.89, 1.83, 1.80, 1.77, 1.74, 1.72, 1.68, 1.67, 1.64];
const KN_V_UNKNOWN: [f64; 11] = [f64::NAN, f64::NAN, 3.37, 2.63, 2.33, 2.18, 2.00, 1.92, 1.76, 1.73, 1.64];

''', '''/// 🏷️ The columns of Tables D1 and D2: the last part of the registry id and the number of tests n.
const FRACTILE_NODES: [(&str, f64); 11] = [("n-1", 1.0), ("n-2", 2.0), ("n-3", 3.0), ("n-4", 4.0), ("n-5", 5.0), ("n-6", 6.0), ("n-8", 8.0), ("n-10", 10.0), ("n-20", 20.0), ("n-30", 30.0), ("n-inf", f64::INFINITY)];

/// 📈️ The factor of the registry rows `ndp.en1990.annex-d.<table>.<column>` for n test results, interpolated linearly in 1/n between two columns; it reads only the columns it uses.
fn fractile_factor(annex: AnnexChoice, table: &str, n: f64) -> Option<f64> {
    let at = |node: usize| ndp(annex, &format!("ndp.en1990.annex-d.{table}.{}", FRACTILE_NODES[node].0));
    if let Some(node) = FRACTILE_NODES.iter().position(|(_, count)| *count == n) {
        return Some(at(node));
    }
    let window = (0..FRACTILE_NODES.len() - 1).find(|low| n >= FRACTILE_NODES[*low].1 && n <= FRACTILE_NODES[low + 1].1)?;
    let inverse = |count: f64| if count.is_finite() { 1.0 / count } else { 0.0 };
    let (first, last) = (inverse(FRACTILE_NODES[window].1), inverse(FRACTILE_NODES[window + 1].1));
    let (low, high) = (at(window), at(window + 1));
    Some(low + (inverse(n) - first) / (last - first) * (high - low))
}

'''),
]
KN_OLD = re.compile(r'pub fn k_n\(n: f64, v_known: bool\) -> Option<f64> \{\n.*?\n\}\n\nconst KD_V_KNOWN[^\n]*\n\n', re.S)
KD_OLD = re.compile(r'pub fn k_d_n\(n: f64, v_known: bool\) -> Option<f64> \{\n.*?\n\}\n', re.S)
def math(text):
    text, one = KN_OLD.subn('''pub fn k_n(annex: AnnexChoice, n: f64, v_known: bool) -> Option<f64> {
    if n < 1.0 || (!v_known && n < 3.0) {
        return None;
    }
    fractile_factor(annex, if v_known { "k-n.v-known" } else { "k-n.v-unknown" }, n)
}

''', text)
    text, two = KD_OLD.subn('''pub fn k_d_n(annex: AnnexChoice, n: f64, v_known: bool) -> Option<f64> {
    if !v_known || n < 1.0 {
        return None;
    }
    fractile_factor(annex, "k-d-n.v-known", n)
}
''', text)
    assert (one, two) == (1, 1)
    for old, new in (("k_n(n as f64, false)", "k_n(annex, n as f64, false)"), ("k_n(f64::INFINITY, false)", "k_n(annex, f64::INFINITY, false)"), ("k_n(f64::from(sample_size), known)", "k_n(annex, f64::from(sample_size), known)"),
        ("pub fn standard_evaluation(results", "pub fn standard_evaluation(annex: AnnexChoice, results"), ("pub fn test_design_value(distribution", "pub fn test_design_value(annex: AnnexChoice, distribution")):
        assert text.count(old) == 1, old
        text = text.replace(old, new)
    return text
edits[C + "📇️catalogue/🦀️.rs"] = [
('''    pub basis: Option<LocalizedCopy>,
}
''', '''    pub basis: Option<LocalizedCopy>,
    pub registry_free: bool,
}
'''),
('open: Vec::new(), basis: None }', 'open: Vec::new(), basis: None, registry_free: false }'),
('''    /// 🚧️ Names an entered bound that is not positive''', '''    /// 🆓️ Marks an outcome that compares no registry value, so that it does not cite the ones its entry reads for other outcomes.
    fn without_registry(mut self) -> Self {
        self.registry_free = true;
        self
    }
    /// 🚧️ Names an entered bound that is not positive'''),
('''    let base = |key: &str, en: &str, de: &str| {
''', '''    let free: Vec<String> = evaluated.iter().flat_map(|(outcomes, _)| outcomes).filter(|outcome| outcome.registry_free).map(|outcome| outcome.key.clone()).collect();
    let base = |key: &str, en: &str, de: &str| {
'''),
('cited.iter().chain(read.iter())', 'cited.iter().chain(read.iter().filter(|_| !free.iter().any(|name| name == key)))'),
('''    let gamma_f = c.o("gamma_f",''', '''    let expected = reliability_class_of(c.annex, cc as u8).ok_or("cc must be 1..3")?;
    let gamma_f = c.o("gamma_f",'''),
('DIM, (rc - cc).abs(),', 'DIM, (rc - expected).abs(),'),
('format!("RC{} against CC{} (Annex B.3)", rc as u8, cc as u8)).steps_de(format!("RC{} gegenüber CC{} (Anhang B.3)", rc as u8, cc as u8))', 'format!("RC{} against CC{} (Annex B.3){}", rc as u8, cc as u8, if rc == expected { String::new() } else { format!(": the recommended class RC{expected} is not met") })).steps_de(format!("RC{} gegenüber CC{} (Anhang B.3){}", rc as u8, cc as u8, if rc == expected { String::new() } else { format!(": Die empfohlene Klasse RC{expected} ist nicht eingehalten") }))'),
('.resting_on(Some(coded_value_note("Annex B.3 (RC of a CC)", "Anhang B.3 (RC einer CC)")))', ''),
('design_working_life_indicative(category)', 'design_working_life_indicative(c.annex, category)'),
('f(years), f(lo))).resting_on(Some(coded_value_note("Table 2.1", "Tabelle 2.1"))))', 'f(years), f(lo))))'),
('f(years), f(hi))).resting_on(Some(coded_value_note("Table 2.1", "Tabelle 2.1"))))', 'f(years), f(hi))))'),
('''    let (dsl_req, il_req) = annex_b_levels(rc as u8).ok_or("rc must be 1..3")?;
    let mut out = Vec::new();
    for (key, en, de, required, table) in [("dsl", "Design supervision level", "Entwurfsüberwachung", dsl_req, ("Table B4", "Tabelle B4")), ("il", "Inspection level", "Ausführungsüberwachung", il_req, ("Table B5", "Tabelle B5"))] {
''', '''    let mut out = Vec::new();
    for (key, en, de) in [("dsl", "Design supervision level", "Entwurfsüberwachung"), ("il", "Inspection level", "Ausführungsüberwachung")] {
        let required = annex_b_level(c.annex, key, rc as u8).ok_or("rc must be 1..3")?;
'''),
('DIM, provided, f64::from(required), format!', 'DIM, provided, required, format!'),
('out.push(Outcome::advisory(key, en, de, DIM, provided, required, format!("{} {} vs recommended level {} for RC{}", key.to_uppercase(), f(provided), required, rc as u8)).resting_on(Some(coded_value_note(table.0, table.1))));', '''let (name, level) = (key.to_uppercase(), f(provided));
        let unmet = provided < required;
        let steps = format!("{name} {level} vs recommended level {required} for RC{}{}", rc as u8, if unmet { ": the recommended value is not met" } else { "" });
        let steps_de = format!("{name} {level} gegenüber empfohlener Stufe {required} für RC{}{}", rc as u8, if unmet { ": Der empfohlene Wert ist nicht eingehalten" } else { "" });
        out.push(Outcome::advisory(key, en, de, DIM, provided, required, steps).steps_de(steps_de));'''),
('standard_evaluation(&results,', 'standard_evaluation(c.annex, &results,'),
('k_n(n, v_known)', 'k_n(c.annex, n, v_known)'),
('k_d_n(n, true)', 'k_d_n(c.annex, n, true)'),
('f(n))).steps_de(format!("n = {}: Das Ergebnis beruht auf dem angenommenen V", f(n))));', 'f(n))).steps_de(format!("n = {}: Das Ergebnis beruht auf dem angenommenen V", f(n))).without_registry());'),
]
edits[I + "🧮️partial-factor-sets/🦀️.rs"] = [
('''    if !matches!(document.consequence_class, 1..=3) {
        return;
    }
    let equal = document.consequence_class == document.reliability_class.number();
''', f'''    let (expected, read) = {READS}(|| reliability_class_of(document.annex, document.consequence_class));
    let Some(expected) = expected else {{ return }};
    let equal = expected == f64::from(document.reliability_class.number());
'''),
('''"Zuverlässigkeitsklasse aus Schadensfolgeklasse"))
        .annex(document.annex);''', '''"Zuverlässigkeitsklasse aus Schadensfolgeklasse"))
        .ndps(&read)
        .annex(document.annex);'''),
('format!("CC{} gives RC{} by default; RC{} is an explicit Annex B.3 override.", document.consequence_class, document.consequence_class,', 'format!("CC{} gives RC{expected:.0} by default; RC{} is an explicit Annex B.3 override.", document.consequence_class,'),
('format!("CC{} ergibt standardmäßig RC{}; RC{} ist eine ausdrückliche Abweichung nach Anhang B.3.", document.consequence_class, document.consequence_class,', 'format!("CC{} ergibt standardmäßig RC{expected:.0}; RC{} ist eine ausdrückliche Abweichung nach Anhang B.3.", document.consequence_class,'),
('check = open_basis(check, text, coded_value_note("Annex B.3 (RC of a CC)", "Anhang B.3 (RC einer CC)"));', 'check = check.explanation(text);'),
('''        check = check.status(CheckStatus::Warning).explanation(text).remedy(Remedy::one_of(
            subject,
            vec![format!("RC{}", document.consequence_class)],
            copy(format!("Set the reliability class to RC{}, the default of CC{} (Annex B.3), or keep the override with a justification.", document.consequence_class, document.consequence_class), format!("Zuverlässigkeitsklasse auf RC{} setzen, den Standard von CC{} (Anhang B.3), oder die Abweichung begründet beibehalten.", document.consequence_class, document.consequence_class)),
        ));
''', '''        let recommended = format!("RC{expected:.0}");
        let action = copy(format!("Set the reliability class to {recommended}, the default of CC{} (Annex B.3), or keep the override with a justification.", document.consequence_class), format!("Zuverlässigkeitsklasse auf {recommended} setzen, den Standard von CC{} (Anhang B.3), oder die Abweichung begründet beibehalten.", document.consequence_class));
        let text = unmet_recommendation(text, &format!("RC{}", document.reliability_class.number()), &recommended, &action);
        check = check.status(CheckStatus::Warning).explanation(text).remedy(Remedy::one_of(subject, vec![recommended], action));
'''),
]
TITLE = 'copy("Bridge design working life 100 a", "Brücken-Nutzungsdauer 100 a")'
edits[I + "🌍️working-life-and-bridge-annexes/🦀️.rs"] = [
('''    let Some((lo, hi)) = design_working_life_indicative(category) else {
''', f'''    let (indicative, range) = {READS}(|| design_working_life_indicative(document.annex, category));
    let (life, basis) = {READS}(|| bridge_working_life(document.annex));
    let bridge_title = || copy(format!("Bridge design working life {{life:.0}} a"), format!("Brücken-Nutzungsdauer {{life:.0}} a"));
    let Some((lo, hi)) = indicative else {{
'''),
('ClauseId::new("EN 1990", "A2.1", "A2.1(1)"), ' + TITLE + ', document.annex', 'ClauseId::new("EN 1990", "A2.1", "A2.1(1)"), bridge_title(), document.annex'),
('''        .utilization(q_dim(years), q_dim(hi))
        .annex(document.annex);''', '''        .ndps(&range)
        .utilization(q_dim(years), q_dim(hi))
        .annex(document.annex);'''),
('builder = open_basis(builder, text, coded_value_note("Table 2.1", "Tabelle 2.1"));', 'builder = builder.explanation(text);'),
('builder = builder.status(CheckStatus::Warning).explanation(text).remedy(Remedy::exactly(years_subject.clone(), q_dim(years), q_dim(required), copy(format!("Set design working life years to {required:.0} a."), format!("Nutzungsdauer auf {required:.0} a setzen."))));', '''let action = copy(format!("Set design working life years to {required:.0} a."), format!("Nutzungsdauer auf {required:.0} a setzen."));
        let text = unmet_recommendation(text, &format!("{years} a"), &format!("[{lo:.0}; {hi:.0}] a"), &action);
        builder = builder.status(CheckStatus::Warning).explanation(text).remedy(Remedy::exactly(years_subject.clone(), q_dim(years), q_dim(required), action));'''),
('let hundred = (years - 100.0).abs() < 1e-6;', 'let met = (years - life).abs() < 1e-6;'),
('years_subject.clone(), ' + TITLE + ')', 'years_subject.clone(), bridge_title())'),
('            .utilization(q_dim(years.min(100.0)), q_dim(100.0))', '            .ndps(&basis)\n            .utilization(q_dim(years.min(life)), q_dim(life))'),
('format!("Bridges are designed for 100 a unless', 'format!("Bridges are designed for {life:.0} a unless'),
('format!("Brücken werden für 100 a bemessen', 'format!("Brücken werden für {life:.0} a bemessen'),
('if hundred {', 'if met {'),
('bridge = open_basis(bridge, text, coded_value_note("A2.1(1)", "A2.1(1)"));', 'bridge = bridge.explanation(text);'),
('bridge = bridge.status(CheckStatus::Warning).explanation(text).remedy(Remedy::exactly(years_subject, q_dim(years), q_dim(100.0), copy("Set the design working life of the bridge to 100 a (Annex A2.1(1)) or specify the deviation in the project.", "Nutzungsdauer der Brücke auf 100 a setzen (Anhang A2.1(1)) oder die Abweichung im Projekt festlegen.")));', '''let action = copy(format!("Set the design working life of the bridge to {life:.0} a (Annex A2.1(1)) or specify the deviation in the project."), format!("Nutzungsdauer der Brücke auf {life:.0} a setzen (Anhang A2.1(1)) oder die Abweichung im Projekt festlegen."));
            let text = unmet_recommendation(text, &format!("{years} a"), &format!("{life:.0} a"), &action);
            bridge = bridge.status(CheckStatus::Warning).explanation(text).remedy(Remedy::exactly(years_subject, q_dim(years), q_dim(life), action));'''),
('''    let Some((dsl_req, il_req)) = annex_b_levels(document.reliability_class.number()) else { return };
''', ''),
('for (id, path, prefix, declared, required, title_en, title_de, table) in [', 'for (id, path, prefix, declared, key, title_en, title_de, table) in ['),
('document.supervision_level.as_str(), dsl_req, "Design supervision level vs RC", "Entwurfsüberwachung gegenüber RC", ("Table B4", "Tabelle B4"))', 'document.supervision_level.as_str(), "dsl", "Design supervision level vs RC", "Entwurfsüberwachung gegenüber RC", "Table B4")'),
('document.inspection_level.as_str(), il_req, "Inspection level vs RC", "Ausführungsüberwachung gegenüber RC", ("Table B5", "Tabelle B5"))', 'document.inspection_level.as_str(), "il", "Inspection level vs RC", "Ausführungsüberwachung gegenüber RC", "Table B5")'),
('''        let subject = SubjectRef::new(document.project_id.clone(), path, copy(title_en, title_de));
''', f'''        let (required, read) = {READS}(|| annex_b_level(document.annex, key, document.reliability_class.number()));
        let Some(required) = required else {{ return }};
        let subject = SubjectRef::new(document.project_id.clone(), path, copy(title_en, title_de));
'''),
('"Annex B", table.0), subject.clone(), copy(title_en, title_de)).annex(document.annex);', '"Annex B", table), subject.clone(), copy(title_en, title_de)).ndps(&read).annex(document.annex);'),
('format!("{prefix}{required}")', 'format!("{prefix}{required:.0}")'),
('q_dim(f64::from(level)), q_dim(f64::from(required))', 'q_dim(f64::from(level)), q_dim(required)'),
('if level < required {', 'if f64::from(level) < required {'),
('level_check.status(CheckStatus::Warning).explanation(text).remedy(remedy(format!("Raise {path} to {recommendation}."), format!("{path} auf {recommendation} anheben."))).build()', '''let action = copy(format!("Raise {path} to {recommendation}."), format!("{path} auf {recommendation} anheben."));
                    let text = unmet_recommendation(text, declared, &recommendation, &action);
                    level_check.status(CheckStatus::Warning).explanation(text).remedy(remedy(action.en, action.de)).build()'''),
('open_basis(level_check, text, coded_value_note(table.0, table.1)).build()', 'level_check.explanation(text).build()'),
]
edits[I + "🧰️report-helpers/🦀️.rs"] = [
('/// ⚖️ Explains a combination check and leaves it open', '''/// 📏️ The text of a recommendation that is not met: the declared and the recommended value and the action, so that a row that is open because of its unverified basis still shows the deviation.
pub(super) fn unmet_recommendation(text: LocalizedCopy, declared: &str, recommended: &str, action: &LocalizedCopy) -> LocalizedCopy {
    copy(
        format!("{} The recommended value is not met: declared {declared}, recommended {recommended}. {}", text.en, action.en),
        format!("{} Der empfohlene Wert ist nicht eingehalten: angegeben {declared}, empfohlen {recommended}. {}", text.de, action.de),
    )
}

/// ⚖️ Explains a combination check and leaves it open'''),
]
edits[I + "📊️annex-analyses/🦀️.rs"] = [
('''/// 📕️ Explains the comparison of a test evaluation; a met one stays open while the fractile factors of Table D1 have no registry entry.
fn settle_tests(builder: CheckBuilder, design: f64, required: f64, text: LocalizedCopy) -> CheckBuilder {
    if reaches(design, required) { open_basis(builder, text, coded_value_note("Table D1 (k_n)", "Tabelle D1 (k_n)")) } else { builder.explanation(text) }
}

''', ''),
('''    match test_design_value(series.distribution''', f'''    let ((evaluated, kn), read) = {READS}(|| {{
        let evaluated = test_design_value(document.annex, series.distribution'''),
('series.variation_known, series.conversion_factor) {\n', '''series.variation_known, series.conversion_factor);
        (evaluated, k_n(document.annex, f64::from(series.sample_size), series.variation_known > 0.0).unwrap_or(f64::NAN))
    });
    match evaluated {
'''),
('''            let kn = k_n(f64::from(series.sample_size), series.variation_known > 0.0).unwrap_or(f64::NAN);
''', ''),
('clause, subject.clone(), title).minimum(q_dim(design), q_dim(series.required)).annex(document.annex);\n            builder = settle_tests(builder, design, series.required, name_forgotten(open, copy(\n                format!("X_d', 'clause, subject.clone(), title).ndps(&read).minimum(q_dim(design), q_dim(series.required)).annex(document.annex);\n            builder = builder.explanation(name_forgotten(open, copy(\n                format!("X_d'),
('clause, subject.clone(), title).minimum(q_dim(design), q_dim(series.required)).annex(document.annex);\n            builder = settle_tests(builder, design, series.required, name_forgotten(open, copy(\n                format!("n = {n}', 'clause, subject.clone(), title).ndps(&read).minimum(q_dim(design), q_dim(series.required)).annex(document.annex);\n            builder = builder.explanation(name_forgotten(open, copy(\n                format!("n = {n}'),
('    if let Some(kd) = k_d_n(f64::from(series.sample_size), series.variation_known > 0.0) {\n', f'    let (factor, read) = {READS}(|| k_d_n(document.annex, f64::from(series.sample_size), series.variation_known > 0.0));\n    if let Some(kd) = factor {{\n'),
('''                .informative(q_dim(direct))
''', '''                .ndps(&read)
                .informative(q_dim(direct))
'''),
('let fit = pairs.and_then(|p| standard_evaluation(&p, series.theory_variation, series.theory_mean).map(|fit| (p.len(), fit)));', f'let (fit, read) = {READS}(|| pairs.and_then(|p| standard_evaluation(document.annex, &p, series.theory_variation, series.theory_mean).map(|fit| (p.len(), fit))));'),
]
S = A + "🎬️scene/"
edits[S + "📊️analyses/🦀️.rs"] = [('test_design_value(series', 'test_design_value(d.annex, series')]
edits[S + "📊️ranking-and-reliability/🦀️.rs"] = [('standard_evaluation(&results', 'standard_evaluation(document.annex, &results')]
edits[S + "🕹️handles/🦀️.rs"] = [('test_design_value(series', 'test_design_value(d.annex, series'), ('checks::k_n(f64', 'checks::k_n(d.annex, f64')]
edits[S + "📈️diagrams/🦀️.rs"] = [
('fn test_marker(report: &CheckReport,', 'fn test_marker(annex: norm::AnnexChoice, report: &CheckReport,'),
('test_marker(report, s)', 'test_marker(document.annex, report, s)'),
('k_n(f64::from(series', 'k_n(annex, f64::from(series'),
('test_design_value(series', 'test_design_value(annex, series'),
('k_n(*n, true)', 'k_n(document.annex, *n, true)'),
('k_n(*n, false)', 'k_n(document.annex, *n, false)'),
('''    let line = |values: &[f64]| KN_NODES''', '''    let asymptote = k_n(document.annex, f64::INFINITY, true).unwrap_or(f64::NAN);
    let line = |values: &[f64]| KN_NODES'''),
('label: loc("n → ∞: 1.64", "n → ∞: 1,64"), axis: AxisRef::Y, value: 1.64,', 'label: loc(&format!("n → ∞: {asymptote:.2}"), &format!("n → ∞: {asymptote:.2}").replace(\'.\', ",")), axis: AxisRef::Y, value: asymptote,'),
]
ORACLE = A + "🔮️oracles/"
edits[ORACLE + "📜️citation/🐍️.py"] = [
('''    if head == "annex-c" and tail.startswith("alpha."):
        return ["ndp.en1990.form.ratio_lo", "ndp.en1990.form.ratio_hi", "ndp.en1990.form.alpha_r", "ndp.en1990.form.alpha_e"]
''', '''    if head == "annex-c" and tail.startswith("alpha."):
        analysis = next(row for row in doc["reliabilityAnalyses"] if row["id"] == tail.removeprefix("alpha."))
        inside = 0.16 < analysis["actionSd"] / analysis["resistanceSd"] < 7.6
        return [f"ndp.en1990.form.{name}" for name in ("ratio_lo", "ratio_hi", *(("alpha_r", "alpha_e") if inside else ("alpha_dominant", "alpha_other")))]
    if check == "en1990.table-2.1.design-working-life":
        return [f"ndp.en1990.working-life.category-{doc['designWorkingLifeCategory']}.{side}" for side in ("min", "max")]
    if check == "en1990.a2.working-life":
        return ["ndp.en1990.a2.working-life"]
    if check in ("en1990.annex-b.dsl", "en1990.annex-b.il"):
        return [f"ndp.en1990.{head}.{tail}.rc{doc['reliabilityClass'][2:]}"]
    if check == "en1990.annex-b.rc-vs-cc":
        return [f"ndp.en1990.annex-b.rc-of-cc.rc{doc['consequenceClass']}"]
    if head == "annex-d":
        return fractiles(doc, tail)
'''),
('''def cited(doc, check, category):
''', '''def fractiles(doc, tail):
    """🧪️ The columns of Table D1 (or D2 for the direct design value) a series rests on: the column of its number of tests or the two around it; the evaluation of pairs also takes the last column. The notice on fewer than three tests rests on none."""
    series = next(row for row in doc["testSeries"] if tail in (row["id"], *(f"{row['id']}.{name}" for name in ("direct", "standard", "sample"))))
    part, known = tail.removeprefix(series["id"]), series["variationKnown"] > 0
    if part == ".sample":
        return []
    count = sum(1 for pair in series["pairs"].split(";") if pair.strip()) if part == ".standard" else series["sampleSize"]
    if count < (1 if known and part != ".standard" else 3):
        return []
    table = "k-d-n.v-known" if part == ".direct" else "k-n.v-known" if known and part != ".standard" else "k-n.v-unknown"
    columns = (1, 2, 3, 4, 5, 6, 8, 10, 20, 30)
    used = {count} if count in columns else {max(n for n in columns if n < count), next((n for n in columns if n > count), "inf")}
    return [f"ndp.en1990.annex-d.{table}.n-{n}" for n in used | ({"inf"} if part == ".standard" else set())]


def cited(doc, check, category):
'''),
]
edits[ORACLE + "🚦️check-outcome/🐍️.py"] = [
('Table 2.1, A2.1(1), Tables B3 to B5 and D1 are not in the registry of normative values, the unfavourable side', 'the unfavourable side'),
('return ("en1990.table-2.1.", "en1990.a2.working-life", "en1990.annex-b.rc-vs-cc", "en1990.annex-b.dsl", "en1990.annex-b.il", "en1990.annex-d.", "en1990.e11.geometry.", *interpolated)', 'return ("en1990.e11.geometry.", *interpolated)'),
('''def self_check():
''', '''def registry_tables():
    """📇️ The tables of this oracle beside the registry rows the program reads, both written from the clauses."""
    pairs = [(f"working-life.category-{number}.{side}", years) for number, span in DWL.items() for side, years in zip(("min", "max"), span)]
    pairs += [("a2.working-life", 100), ("form.alpha_dominant", 1.0), ("form.alpha_other", 0.4)]
    pairs += [(f"annex-b.{key}.rc{number}", number) for key in ("dsl", "il", "rc-of-cc") for number in (1, 2, 3)]
    pairs += [(f"annex-d.k-n.v-known.n-{n}", k) for n, k in [*zip(comp.KN_NODES, comp.KN_KNOWN), ("inf", comp.KN_INF)]]
    pairs += [(f"annex-d.k-n.v-unknown.n-{n}", k) for n, k in [*comp.KN_UNKNOWN.items(), ("inf", comp.KN_INF)]]
    pairs += [(f"annex-d.k-d-n.v-known.n-{n}", k) for n, k in [*zip(KD_NODES, KD_D2), ("inf", KD_INFINITY)]]
    return pairs


def self_check():
'''),
('''    assert not broken_names(), broken_names()
''', '''    assert not broken_names(), broken_names()
    assert len(registry_tables()) == 53
    for name, value in registry_tables():
        row = citation.entries()[f"ndp.en1990.{name}"]
        assert row["recommended"] == row["naDe"] == value, (name, row["recommended"], row["naDe"], value)
'''),
]
FEATURE = A + "🧪️tests/🚦️check-outcome-en1990-1/🥒️.feature"
edits[FEATURE] = [(f"| {row} | shared://🚦️check-outcome/{doc}/🔣️.json | {check} | warning |", f"| {row} | shared://🚦️check-outcome/{doc}/🔣️.json | {check} | unverifiedBasis |") for row, doc, check in (
    ("fail-23", "annex-limits-fail", "en1990.annex-b.dsl"), ("fail-24", "annex-limits-fail", "en1990.annex-b.il"), ("fail-26", "annex-limits-fail", "en1990.table-2.1.design-working-life"),
    ("pass-v30-6", "bridge-life-rc-warning", "en1990.a2.working-life"), ("pass-v30-7", "bridge-life-rc-warning", "en1990.annex-b.rc-vs-cc"))]
edits[NORM + "README.md"] = [("all 270 EN 1990 values", "all 323 EN 1990 values"), ("Alle 270 Werte zu EN 1990", "Alle 323 Werte zu EN 1990")]
TESTS = I + "🧪️tests/🔬️compliance-report/🦀️.rs"
edits[TESTS] = [
('assert_eq!(status_of(&short, "en1990.a2.working-life"), CheckStatus::Warning, "50 years are less than the 100 years of a bridge");', '''let life = short.checks.iter().find(|check| check.id == "en1990.a2.working-life").expect("working life of a bridge");
    assert_eq!((life.status, life.utilization, life.remedies.len()), (CheckStatus::UnverifiedBasis, 0.5, 1), "50 years are less than the 100 years of a bridge, an unverified row");'''),
('"{id}: met, but the coded table is not in the registry"', '"{id}: met, but the registry row is not verified"'),
('"met with a k_n of Table D1 that is not in the registry"', '"met with a k_n of Table D1 that is not verified"'),
('assert_eq!(status_of(&report, "en1990.table-2.1.design-working-life"), CheckStatus::Warning);', '''let life = report.checks.iter().find(|check| check.id == "en1990.table-2.1.design-working-life").expect("Table 2.1");
    assert!(life.status == CheckStatus::UnverifiedBasis && !life.remedies.is_empty(), "outside the category, against unverified rows");'''),
('/// 📜️ A met check on a value that is only in the code stays open and says so in both languages.\n#[test]\nfn a_met_check_on_an_unregistered_value_stays_open() {', '/// 📜️ A met check on an unverified registry row stays open and names the row in both languages.\n#[test]\nfn a_met_check_on_an_unverified_row_stays_open() {'),
('assert!(check.explanation.en.contains("not in the registry") && check.explanation.de.contains("nicht im Register"), "{id}: {:?}", check.explanation);', '''assert!(!check.ndps().is_empty() && check.ndps().iter().all(|row| check.explanation.en.contains(row.as_str()) && check.explanation.de.contains(row.as_str())), "{id}: {:?}", check.explanation);'''),
('/// 🕳️ Every check that rests on a forgotten entry stays open, explains itself in both languages and names the field.\n', r'''/// 📇️ The rows of the tables the program once held as numbers.
fn table_rows() -> Vec<&'static semio_s_plugin_norm_compliance::NdpEntry> {
    let tables = ["ndp.en1990.working-life.", "ndp.en1990.a2.working-life", "ndp.en1990.annex-b.", "ndp.en1990.annex-d.", "ndp.en1990.form.alpha_dominant", "ndp.en1990.form.alpha_other"];
    semio_s_plugin_norm_compliance::NDP_TABLE.iter().filter(|entry| tables.iter().any(|table| entry.id.starts_with(table))).collect()
}

/// 🔖️ Every row of these tables is cited by the check that compares with it, and by no neighbour.
#[test]
fn every_row_of_the_coded_tables_is_cited_by_its_check() {
    use semio_s_artifact_norm_en1990_model::ReliabilityClass;
    let mut seen = std::collections::BTreeSet::new();
    let mut cites = |doc: &En1990Snapshot, id: &str, expected: &[String]| {
        let report = evaluate(doc);
        let check = report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("missing {id}"));
        let own: std::collections::BTreeSet<String> = check.ndps().iter().filter(|row| table_rows().iter().any(|entry| entry.id == row.as_str())).cloned().collect();
        assert_eq!(own, expected.iter().cloned().collect(), "{id}");
        seen.extend(own);
    };
    let mut doc = analysed();
    doc.structure_kind = StructureKind::RoadBridge;
    for category in 1..=5 {
        doc.design_working_life_category = category;
        cites(&doc, "en1990.table-2.1.design-working-life", &["min", "max"].map(|side| format!("ndp.en1990.working-life.category-{category}.{side}")));
        cites(&doc, "en1990.a2.working-life", &["ndp.en1990.a2.working-life".into()]);
    }
    for (number, class) in [ReliabilityClass::RC1, ReliabilityClass::RC2, ReliabilityClass::RC3].map(|class| (class.number(), class)) {
        (doc.reliability_class, doc.consequence_class) = (class, number);
        for (id, table) in [("en1990.annex-b.dsl", "dsl"), ("en1990.annex-b.il", "il"), ("en1990.annex-b.rc-vs-cc", "rc-of-cc")] {
            cites(&doc, id, &[format!("ndp.en1990.annex-b.{table}.rc{number}")]);
        }
    }
    let columns = |table: &str, names: &[&str]| names.iter().map(|name| format!("ndp.en1990.annex-d.{table}.n-{name}")).collect::<Vec<_>>();
    let samples: [(u32, &[&str]); 12] = [(1, &["1"]), (2, &["2"]), (3, &["3"]), (4, &["4"]), (5, &["5"]), (6, &["6"]), (7, &["6", "8"]), (8, &["8"]), (10, &["10"]), (20, &["20"]), (30, &["30"]), (50, &["30", "inf"])];
    for (count, names) in samples {
        doc.test_series[0].sample_size = count;
        doc.test_series[0].variation_known = 0.1;
        cites(&doc, "en1990.annex-d.TS-1", &columns("k-n.v-known", names));
        cites(&doc, "en1990.annex-d.TS-1.direct", &columns("k-d-n.v-known", names));
        if count >= 3 {
            doc.test_series[0].variation_known = 0.0;
            cites(&doc, "en1990.annex-d.TS-1", &columns("k-n.v-unknown", names));
        } else {
            cites(&doc, "en1990.annex-d.TS-1.sample", &[]);
        }
    }
    (doc.test_series[0].pairs, doc.test_series[0].theory_mean) = ("412:400;388:380;455:430".into(), 400.0);
    cites(&doc, "en1990.annex-d.TS-1.standard", &columns("k-n.v-unknown", &["3", "inf"]));
    doc.reliability_analyses[1].action_sd = 0.1 * doc.reliability_analyses[1].resistance_sd;
    cites(&doc, "en1990.annex-c.alpha.RA-2", &["ndp.en1990.form.alpha_dominant".into(), "ndp.en1990.form.alpha_other".into()]);
    assert_eq!(seen, table_rows().iter().map(|entry| entry.id.to_string()).collect());
    assert_eq!(seen.len(), 53);
}

/// 🔖️ The catalogue entries cite the same rows; the notice on fewer than three tests compares with none and stays a warning.
#[test]
fn the_catalogue_cites_the_rows_of_the_coded_tables() {
    let case = Case::new("rows", AnnexChoice::En);
    let cites = |entry: &str, case: &Case, key: &str, row: &str| {
        let checks = evaluate_case(entry, case);
        let check = checks.iter().find(|check| check.id.contains(&format!(".{key}."))).unwrap_or_else(|| panic!("missing {entry} {key}"));
        assert!(check.ndps().iter().any(|id| id == row), "{entry} {key}: {:?}", check.ndps());
    };
    cites("E90.02", &case.clone().with_n("cc", 3.0), "rc-vs-cc", "ndp.en1990.annex-b.rc-of-cc.rc3");
    cites("E90.03", &case.clone().with_n("category", 4.0).with_n("years", 50.0), "years-max", "ndp.en1990.working-life.category-4.max");
    for (key, row) in [("dsl", "ndp.en1990.annex-b.dsl.rc2"), ("il", "ndp.en1990.annex-b.il.rc2")] {
        cites("E90.05", &case.clone().with_n("rc", 2.0).with_n("dsl", 2.0).with_n("il", 2.0), key, row);
    }
    let few = case.with_n("n", 2.0).with_n("mean", 100.0).with_n("v", 0.1).with_n("v_known", 1.0);
    cites("E90.30", &few, "k-n", "ndp.en1990.annex-d.k-n.v-known.n-2");
    cites("E90.30", &few, "k-d-n", "ndp.en1990.annex-d.k-d-n.v-known.n-2");
    let notice = evaluate_case("E90.30", &few).into_iter().find(|check| check.id.contains(".few-tests.")).expect("few tests");
    assert!(notice.status == CheckStatus::Warning && notice.ndps().is_empty(), "{:?}", notice.ndps());
}

/// 📏️ A recommendation that is not met on an unverified row is open, and its text still names the deviation, both values and the action in both languages; the utilisation and the remedy stay.
#[test]
fn an_unmet_recommendation_on_an_unverified_row_says_so() {
    let mut doc = analysed();
    doc.structure_kind = StructureKind::RoadBridge;
    (doc.design_working_life_category, doc.design_working_life_years) = (5, 60.0);
    (doc.consequence_class, doc.reliability_class) = (2, semio_s_artifact_norm_en1990_model::ReliabilityClass::RC3);
    (doc.supervision_level, doc.inspection_level) = (SupervisionLevel::Dsl1, InspectionLevel::Il1);
    let report = evaluate(&doc);
    for (id, declared, recommended, utilization) in [
        ("en1990.table-2.1.design-working-life", "60 a", "[100; 100] a", 0.6),
        ("en1990.a2.working-life", "60 a", "100 a", 0.6),
        ("en1990.annex-b.dsl", "DSL1", "DSL3", 3.0),
        ("en1990.annex-b.il", "IL1", "IL3", 3.0),
        ("en1990.annex-b.rc-vs-cc", "RC3", "RC2", 0.0),
    ] {
        let check = report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{id}");
        assert!((check.utilization - utilization).abs() < 1e-12, "{id}: {}", check.utilization);
        assert!(check.explanation.en.contains(&format!("The recommended value is not met: declared {declared}, recommended {recommended}.")), "{id}: {}", check.explanation.en);
        assert!(check.explanation.de.contains(&format!("Der empfohlene Wert ist nicht eingehalten: angegeben {declared}, empfohlen {recommended}.")), "{id}: {}", check.explanation.de);
        let remedy = check.remedies.first().unwrap_or_else(|| panic!("{id} has no remedy"));
        assert!(check.explanation.en.contains(&remedy.action.en) && check.explanation.de.contains(&remedy.action.de), "{id}");
    }
}

/// 🔢️ The numbers written in the body of `function`, with those in texts only if `texts`.
fn written_numbers(source: &str, function: &str, texts: bool) -> Vec<f64> {
    let start = source.find(&format!("fn {function}(")).unwrap_or_else(|| panic!("no function {function}"));
    let body = &source[start..start + source[start..].find("\n}\n").expect("end of the function")];
    let read = body.split('"').enumerate().filter(|(index, _)| texts || index % 2 == 0).map(|(_, part)| part).collect::<Vec<_>>().join(" ");
    read.split(|sign: char| !(sign.is_alphanumeric() || sign == '.' || sign == '_')).filter_map(|word| word.trim_end_matches('.').parse().ok()).collect()
}

/// 🚫️ No function that reads or compares these rows holds one of their numbers itself, neither in the code nor, for the working life, in a text.
#[test]
fn no_check_holds_a_number_of_the_coded_tables() {
    let tables = include_str!("../../⚖️checks/📜️ndp-tables/🦀️.rs");
    let maths = include_str!("../../⚖️checks/📈️reliability-math/🦀️.rs");
    let bridge = include_str!("../../🌍️working-life-and-bridge-annexes/🦀️.rs");
    let factors = include_str!("../../🧮️partial-factor-sets/🦀️.rs");
    let analyses = include_str!("../../📊️annex-analyses/🦀️.rs");
    let catalogue = include_str!("../../⚖️checks/📇️catalogue/🦀️.rs");
    let scanned: &[(&str, &str, &[&str], bool)] = &[
        (tables, "design_working_life_indicative", &["ndp.en1990.working-life."], true),
        (tables, "bridge_working_life", &["ndp.en1990.a2.working-life"], true),
        (tables, "annex_b_level", &["ndp.en1990.annex-b."], false),
        (tables, "reliability_class_of", &["ndp.en1990.annex-b."], false),
        (maths, "annex_c_alphas", &["ndp.en1990.form.alpha_dominant", "ndp.en1990.form.alpha_other"], true),
        (maths, "fractile_factor", &["ndp.en1990.annex-d."], true),
        (maths, "k_n", &["ndp.en1990.annex-d.k-n.v-known."], true),
        (maths, "k_d_n", &["ndp.en1990.annex-d.k-d-n."], true),
        (maths, "standard_evaluation", &["ndp.en1990.annex-d.k-n.v-known.", "ndp.en1990.annex-d.k-n.v-unknown.n-3", "ndp.en1990.annex-d.k-n.v-unknown.n-inf"], true),
        (maths, "test_design_value", &["ndp.en1990.annex-d."], true),
        (bridge, "push_design_working_life", &["ndp.en1990.working-life.", "ndp.en1990.a2.working-life"], true),
        (bridge, "push_annex_b_dsl_il", &["ndp.en1990.annex-b."], false),
        (factors, "push_rc_vs_cc", &["ndp.en1990.annex-b."], false),
        (analyses, "push_test_series", &["ndp.en1990.annex-d."], true),
        (analyses, "push_test_details", &["ndp.en1990.annex-d."], true),
        (analyses, "push_test_standard", &["ndp.en1990.annex-d."], true),
        (catalogue, "e90_03", &["ndp.en1990.working-life."], true),
        (catalogue, "e90_30", &["ndp.en1990.annex-d."], true),
    ];
    for (source, function, prefixes, texts) in scanned {
        let rows: Vec<_> = table_rows().into_iter().filter(|entry| prefixes.iter().any(|prefix| entry.id.starts_with(prefix))).collect();
        assert!(!rows.is_empty(), "{function}");
        let numbers = written_numbers(source, function, *texts);
        for entry in rows {
            let value = semio_s_plugin_norm_compliance::ndp_number_opt(entry.id, AnnexChoice::En).expect("a number");
            assert!(!numbers.contains(&value), "{function} holds {value} of {} itself", entry.id);
        }
    }
}

/// 🕳️ Every check that rests on a forgotten entry stays open, explains itself in both languages and names the field.
'''),
]
SCHEMA_TESTS = A + "🧬️schema/🧪️tests/⚖️compliance/🦀️.rs"
WIRING = I + "🧪️tests/🎯️oracle-wiring/🦀️.rs"
def tests(text):
    for name in ("k_n", "k_d_n"):
        text = calls(text, name, "AnnexChoice::En")
    return text.replace("standard_evaluation(&[", "standard_evaluation(AnnexChoice::En, &[")
def wiring(text):
    text = re.sub(r"(?<!\w)k_n\(n as", "k_n(semio_s_plugin_norm_compliance::AnnexChoice::En, n as", text)
    return text.replace('test_design_value("normal"', 'test_design_value(semio_s_plugin_norm_compliance::AnnexChoice::En, "normal"')
transforms = {C + "📈️reliability-math/🦀️.rs": math, TESTS: tests, SCHEMA_TESTS: tests, WIRING: wiring}

def changed(path, text):
    if path == TESTS:
        text = tests(text)
    elif path in transforms:
        text = transforms[path](text)
    for old, new in edits.get(path, []):
        assert text.count(old) == 1, (path[-70:], text.count(old), old[:140])
        text = text.replace(old, new)
    return text

out = []
with tempfile.TemporaryDirectory() as folder:
    old, new = pathlib.Path(folder, "old"), pathlib.Path(folder, "new")
    for path in sorted({*edits, *transforms}):
        before = pathlib.Path(path).read_text(encoding="utf8")
        after = changed(path, before)
        assert after != before, path
        old.write_text(before, encoding="utf8"), new.write_text(after, encoding="utf8")
        diff = subprocess.run(["diff", "-u", str(old), str(new)], capture_output=True, text=True, encoding="utf8").stdout.split("\n")
        out.append("\n".join([f"--- a/{path}", f"+++ b/{path}", *diff[2:]]))
pathlib.Path(sys.argv[1]).write_text("".join(out), encoding="utf8")
print(len(out), "files")

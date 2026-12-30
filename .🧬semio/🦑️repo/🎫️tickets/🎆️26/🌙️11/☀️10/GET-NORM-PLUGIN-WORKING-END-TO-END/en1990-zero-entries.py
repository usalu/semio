"""🕳️ Applies the zero-entry fixes of EN 1990 to the ✳️any folder $A: a missing entry or an entry of 0 never makes a check pass. Rust, oracle, fixtures, feature rows, tests and labels in one batch."""
import json, os
from pathlib import Path
A = Path(os.environ["A"]); I = A / "🧬️schema/💡️inferences"; F = A / "🧪️tests/🧫️fixtures/🚦️check-outcome"
pending = {}
def sub(path, *pairs):
    text = pending.get(path) or path.read_text()
    for old, new, count in pairs:
        assert text.count(old) == count, (path.parent.name, text.count(old), old[:110])
        text = text.replace(old, new)
    pending[path] = text

sub(I / "🧰️report-helpers/🦀️.rs", (
'''    pub remedy_en: &'a str,
    pub remedy_de: &'a str,
}
''', '''    pub remedy_en: &'a str,
    pub remedy_de: &'a str,
    pub open: Vec<&'a OpenAction>,
}
''', 1), (
'''/// ✅️ One effect-versus-resistance check; a failing''',
'''/// 🕳️ An action whose part in the combinations of a member is not known, with the field to fill in.
pub(super) struct OpenAction {
    pub class: ActionClass,
    pub name: String,
    pub field: SubjectRef,
    pub action: LocalizedCopy,
}

/// 🕳️ The declared actions that the combinations of a member leave out or reduce because of an entry that is missing or 0: no effect row, the magnitude 0, the altitude 0 beside a snow load, an override ψ = 0. An entered influence of 0 states that the action does not reach the member and opens nothing.
pub(super) fn open_actions(document: &En1990Snapshot, member: &Member) -> Vec<OpenAction> {
    let permanents = document.permanents.iter().map(|action| (if action.kind == semio_s_artifact_norm_en1990_model::PermanentKind::Prestress { ActionClass::Prestress } else { ActionClass::Permanent }, "permanents", "gk", &action.id, action.gk));
    let variables = document.variables.iter().map(|action| (ActionClass::Variable, "variables", "qk", &action.id, action.qk));
    let accidentals = document.accidentals.iter().map(|action| (ActionClass::Accidental, "accidentals", "ad", &action.id, action.ad));
    let seismics = document.seismics.iter().map(|action| (ActionClass::Seismic, "seismics", "aEk", &action.id, action.a_ek));
    let field = |path: String| SubjectRef::new(&member.id, path, member_label(member));
    let mut open = Vec::new();
    for (class, table, key, id, magnitude) in permanents.chain(variables).chain(accidentals).chain(seismics) {
        let Some(effect) = document.effects.iter().find(|effect| effect.member_id == member.id && effect.action_id == *id) else {
            open.push(OpenAction { class, name: id.clone(), field: field("effects".into()), action: copy(format!("Enter the influence of {id} on '{}'; enter 0 if it does not reach the member.", member.id), format!("Die Wirkung von {id} auf '{}' eintragen; 0, wenn sie das Bauteil nicht erreicht.", member.id)) });
            continue;
        };
        if effect.influence == 0.0 {
            continue;
        }
        if magnitude == 0.0 {
            open.push(OpenAction { class, name: id.clone(), field: field(format!("{table}[id={id}].{key}")), action: copy(format!("Enter the magnitude of {id}."), format!("Die Größe von {id} eintragen.")) });
        }
        if class != ActionClass::Variable {
            continue;
        }
        if document.altitude_m == 0.0 && document.variables.iter().any(|variable| variable.id == *id && matches!(variable.category.as_str(), "snow" | "snow_high")) {
            open.push(OpenAction { class, name: format!("{id} (altitudeM)"), field: SubjectRef::new(document.project_id.clone(), "altitudeM", copy("Site altitude", "Standort-Höhe über NN")), action: copy("Enter the altitude of the site; it decides the ψ factors of snow.", "Die Höhe des Standorts eintragen; sie bestimmt die ψ-Beiwerte für Schnee.") });
        }
        if let Some(row) = factor_overrides::zero_psi_row(document, id) {
            open.push(OpenAction { class, name: format!("{id} ({} = 0)", row.factor), field: field(format!("factorOverrides[id={}].value", row.id)), action: copy(format!("Enter the project value of {} in the override {}.", row.factor, row.id), format!("Den Projektwert von {} in der Überschreibung {} eintragen.", row.factor, row.id)) });
        }
    }
    open
}

/// 🧮️ The open actions that take part in a combination: permanent and variable ones always, the design action of an accidental or seismic situation only there.
pub(super) fn open_in(open: &[OpenAction], design: Option<ActionClass>) -> Vec<&OpenAction> {
    open.iter().filter(|action| matches!(action.class, ActionClass::Permanent | ActionClass::Prestress | ActionClass::Variable) || Some(action.class) == design).collect()
}

/// 🕳️ Adds to the text of a met check which entries leave it open.
pub(super) fn name_open_entries(names: &[&str], text: LocalizedCopy) -> LocalizedCopy {
    let listed = names.join(", ");
    copy(format!("{} The check stays open: the entry is missing or 0 for {listed}. A 0 can be meant or forgotten.", text.en), format!("{} Der Nachweis bleibt offen: Der Eintrag fehlt oder ist 0 für {listed}. Eine 0 kann gemeint oder vergessen sein.", text.de))
}

/// 🕳️ Leaves a met check open: its verdict is `unverifiedBasis`, and every field to fill in gets a remedy.
pub(super) fn leave_open(builder: CheckBuilder, fields: impl IntoIterator<Item = (SubjectRef, LocalizedCopy)>) -> CheckBuilder {
    fields.into_iter().fold(builder.status(CheckStatus::UnverifiedBasis), |builder, (subject, action)| builder.remedy(Remedy::advisory(subject, action)))
}

/// ⚖️ Explains a combination check and leaves it open while it is met only without the open actions; a failed check stays failed.
pub(super) fn settle_combination(builder: CheckBuilder, effect: f64, resistance: f64, open: &[&OpenAction], text: LocalizedCopy) -> CheckBuilder {
    let met = effect <= resistance || resistance > 0.0 && within_limit(effect / resistance);
    if !met || open.is_empty() {
        return builder.explanation(text);
    }
    let names: Vec<&str> = open.iter().map(|action| action.name.as_str()).collect();
    leave_open(builder.explanation(name_open_entries(&names, text)), open.iter().map(|action| (action.field.clone(), action.action.clone())))
}

/// ✅️ One effect-versus-resistance check; a failing''', 1), (
'''.utilization(q_force(self.effect), q_force(self.resistance)).annex(self.annex).explanation(self.explanation);
''', '''.utilization(q_force(self.effect), q_force(self.resistance)).annex(self.annex);
        builder = settle_combination(builder, self.effect, self.resistance, &self.open, self.explanation);
''', 1), (
'''/// 0️⃣ Adds to the text of a limit check that the compared value was entered as 0, because a passing ratio of 0 alone does not show it.
pub(super) fn name_entered_zero(value: f64, text: LocalizedCopy) -> LocalizedCopy {
    if value == 0.0 {
        copy(format!("{} The entered value is 0.", text.en), format!("{} Der eingetragene Wert ist 0.", text.de))
    } else {
        text
    }
}

''', '', 1))

R = I / "⛓️referential-integrity/🦀️.rs"
sub(R, (
'''/// 🕳️ Warns when the document declares actions for which the member has no effect row: the combinations count them as zero, which can hide a load.''',
'''/// 🕳️ Names the declared actions for which the member has no effect row: the combinations count them as zero, which can hide a load, so they stay open.''', 1), (
'''.evidence_only(semio_s_plugin_norm_compliance::CheckStatus::Warning)
            .annex(document.annex)
            .explanation(copy(
                format!("Member '{}' has no effect row for''', '''.evidence_only(CheckStatus::UnverifiedBasis)
            .annex(document.annex)
            .explanation(copy(
                format!("Member '{}' has no effect row for''', 1), (
'''pub(super) fn push_member_without_actions(report: &mut CheckReport, document: &En1990Snapshot, member: &Member) {
    report.push(not_applicable(
        format!("en1990.actions.{}", member.id),
        "EN 1990",
        ClauseId::new("EN 1990", "§6.4", "actions"),
        member_subject(member, "rdStr"),
        copy("Member actions", "Bauteilwirkungen"),
''', '''/// 🈳️ A member without any acting effect: not applicable when the entries say so, open while an entry of a declared action is missing or 0.
pub(super) fn push_member_without_actions(report: &mut CheckReport, document: &En1990Snapshot, member: &Member, open: &[OpenAction]) {
    let id = format!("en1990.actions.{}", member.id);
    let clause = ClauseId::new("EN 1990", "§6.4", "actions");
    let title = copy("Member actions", "Bauteilwirkungen");
    if !open.is_empty() {
        let names: Vec<&str> = open.iter().map(|action| action.name.as_str()).collect();
        let text = copy(format!("No action with an effect on member '{}' is known, so no combination is verified.", member.id), format!("Für Bauteil '{}' ist keine Einwirkung mit einer Wirkung bekannt, deshalb ist keine Kombination nachgewiesen.", member.id));
        return report.push(missing_input(id, "EN 1990", clause, title, document.annex, CheckStatus::UnverifiedBasis, open.iter().map(|action| (action.field.clone(), action.action.clone())).collect(), name_open_entries(&names, text)));
    }
    report.push(not_applicable(
        id,
        "EN 1990",
        clause,
        member_subject(member, "rdStr"),
        title,
''', 1))

sub(I / "📋️compliance-evaluation/🦀️.rs", (
'''        let actions = member_actions(document, &member.id);
''', '''        let actions = member_actions(document, &member.id);
        let open = open_actions(document, member);
''', 1), ("push_member_without_actions(&mut report, document, member);", "push_member_without_actions(&mut report, document, member, &open);", 1),
*[(f"push_{name}(&mut report, document, member, &actions);", f"push_{name}(&mut report, document, member, &actions, &open);", 1) for name in ("uls_str_geo", "geo_set_c", "uls_equ", "accidental", "seismic", "sls_action_effects", "fat", "execution_situation")])

signature = lambda name: (f"fn {name}(report: &mut CheckReport, document: &En1990Snapshot, member: &Member, actions: &[Action]", f"fn {name}(report: &mut CheckReport, document: &En1990Snapshot, member: &Member, actions: &[Action], open: &[OpenAction]", 1)
U = I / "🏗️ultimate-limit-state/🦀️.rs"
sub(U, *map(signature, ("push_uls_str_geo", "push_geo_set_c", "push_uls_equ", "design_action_check", "push_accidental", "push_seismic")), (
'''" für die umgekehrte Wirkung" } else { "" }),
''', '''" für die umgekehrte Wirkung" } else { "" }),
                        open: open_in(open, None),
''', 1), (
'''                remedy_de: "R_d,GEO für Satz C erhöhen",
''', '''                remedy_de: "R_d,GEO für Satz C erhöhen",
                open: open_in(open, None),
''', 1), (
'''            remedy_de: &format!("R_d,EQU (entstabilisierend) von {} erhöhen", member.label_de),
''', '''            remedy_de: &format!("R_d,EQU (entstabilisierend) von {} erhöhen", member.label_de),
            open: open_in(open, None),
''', 1), (
'''        .utilization(q_force(dst), q_force(capacity))
        .annex(document.annex)
        .explanation(copy(format!("E_d,dst = {dst:.1} N ({}) vs E_d,stb + R_d = {stb:.1} + {:.1} N", describe(&combination), member.rd_equ_stab), format!("E_d,dst = {dst:.1} N ({}) gegenüber E_d,stb + R_d = {stb:.1} + {:.1} N", describe(&combination), member.rd_equ_stab)));
''', '''        .utilization(q_force(dst), q_force(capacity))
        .annex(document.annex);
    let text = copy(format!("E_d,dst = {dst:.1} N ({}) vs E_d,stb + R_d = {stb:.1} + {:.1} N", describe(&combination), member.rd_equ_stab), format!("E_d,dst = {dst:.1} N ({}) gegenüber E_d,stb + R_d = {stb:.1} + {:.1} N", describe(&combination), member.rd_equ_stab));
    builder = settle_combination(builder, dst, capacity, &open_in(open, None), text);
''', 1), (
'''                remedy_de: &format!("R_d,{family} für Gl. {} erhöhen", equation.label()),
''', '''                remedy_de: &format!("R_d,{family} für Gl. {} erhöhen", equation.label()),
                open: open_in(open, Some(design)),
''', 1), (
"if assumed && resistance > 0.0 && within_limit(direction * total / resistance) {", "if assumed && resistance > 0.0 && within_limit(direction * total / resistance) && open_in(open, Some(design)).is_empty() {", 1), (
"design_action_check(report, document, member, actions, Equation", "design_action_check(report, document, member, actions, open, Equation", 2))
sub(I / "📐️annex-criteria/🦀️.rs", signature("push_execution_situation"), (
'''                remedy_de: &format!("R_d,STR von {} für den Bauzustand erhöhen", member.label_de),
''', '''                remedy_de: &format!("R_d,STR von {} für den Bauzustand erhöhen", member.label_de),
                open: open_in(open, None),
''', 1))

S = I / "📏️serviceability-and-fatigue/🦀️.rs"
sub(S, signature("push_sls_action_effects"), signature("push_fat"), (
'''    for (equation, field, limit) in [(Equation::Characteristic''', '''    let stated = [member.sls_limit_char, member.sls_limit_freq, member.sls_limit_qp].iter().any(|limit| *limit > 0.0);
    for (equation, field, limit) in [(Equation::Characteristic''', 1), (
'''        if limit <= 0.0 {
            report.push(not_applicable(id, "EN 1990 SLS"''', '''        if limit <= 0.0 && stated {
            report.push(missing_input(id, "EN 1990 SLS", clause, copy(title.0, title.1), document.annex, CheckStatus::UnverifiedBasis, vec![(subject, copy("Enter the serviceability criterion C_d of this combination.", "Das Gebrauchstauglichkeitskriterium C_d dieser Kombination eintragen."))], copy("Another combination of the member has a criterion C_d, this one has 0. The 0 can be meant or forgotten, so the combination is not verified.", "Eine andere Kombination des Bauteils hat ein Kriterium C_d, diese hat 0. Die 0 kann gemeint oder vergessen sein, deshalb ist die Kombination nicht nachgewiesen.")));
            continue;
        }
        if limit <= 0.0 {
            report.push(not_applicable(id, "EN 1990 SLS"''', 1), (
'''                    remedy_de: &format!("Kriterium C_d von {} ({}) erhöhen", member.label_de, equation.label()),
''', '''                    remedy_de: &format!("Kriterium C_d von {} ({}) erhöhen", member.label_de, equation.label()),
                    open: open_in(open, None),
''', 1), (
'''            remedy_de: "R_d,FAT erhöhen",
''', '''            remedy_de: "R_d,FAT erhöhen",
            open: open.iter().filter(|action| action.class == ActionClass::Variable).collect(),
''', 1), (
'''"FAT resistance not applicable for this member.", "FAT-Widerstand für dieses Bauteil nicht anwendbar."''', '''"No fatigue resistance R_d,FAT is entered for this member.", "Für dieses Bauteil ist kein Ermüdungswiderstand R_d,FAT eingetragen."''', 1), (
'''    let limit = member.span / ratio;
    let mut builder''', '''    let limit = member.span / ratio;
    let parts = [("deflectionW1", member.deflection_w1), ("deflectionW3", member.deflection_w3)];
    let open: Vec<&str> = parts.iter().filter(|(name, part)| *part == 0.0 && (key == "deflection" || *name == field) && within_limit(value.abs() / limit)).map(|(name, _)| *name).collect();
    let text = copy(
        format!("{:.1} mm vs L/{ratio:.0} = {:.1} mm (L = {:.2} m).", value * 1000.0, limit * 1000.0, member.span),
        format!("{:.1} mm gegenüber L/{ratio:.0} = {:.1} mm (L = {:.2} m).", value * 1000.0, limit * 1000.0, member.span),
    );
    let mut builder''', 1), (
'''.annex(document.annex).explanation(name_entered_zero(value, copy(
        format!("{:.1} mm vs L/{ratio:.0} = {:.1} mm (L = {:.2} m).", value * 1000.0, limit * 1000.0, member.span),
        format!("{:.1} mm gegenüber L/{ratio:.0} = {:.1} mm (L = {:.2} m).", value * 1000.0, limit * 1000.0, member.span),
    )))
''', '''.annex(document.annex).explanation(if open.is_empty() { text } else { name_open_entries(&open, text) })
''', 1), (
'''        }));
    }
    report.push(builder.build());
}

pub(super) fn push_sls_deflection''', '''        }));
    }
    if !open.is_empty() {
        builder = leave_open(builder, open.iter().map(|name| (member_subject(member, name), copy("Enter this part of the deflection.", "Diesen Anteil der Durchbiegung eintragen."))));
    }
    report.push(builder.build());
}

pub(super) fn push_sls_deflection''', 1))

W = I / "🌍️working-life-and-bridge-annexes/🦀️.rs"
sub(W, (
'''    let within = years + 1e-9 >= lo''', '''    if years == 0.0 {
        let entry = || vec![(years_subject.clone(), copy("Enter the design working life in years.", "Die Nutzungsdauer in Jahren eintragen."))];
        let text = || copy("No design working life is entered.", "Es ist keine Nutzungsdauer eingetragen.");
        report.push(missing_input("en1990.table-2.1.design-working-life".into(), "EN 1990 §2.3", clause, copy("Design working life Table 2.1", "Nutzungsdauer Tabelle 2.1"), document.annex, CheckStatus::UnverifiedBasis, entry(), text()));
        if document.structure_kind.is_bridge() {
            report.push(missing_input("en1990.a2.working-life".into(), "EN 1990 Annex A2", ClauseId::new("EN 1990", "A2.1", "A2.1(1)"), copy("Bridge design working life 100 a", "Brücken-Nutzungsdauer 100 a"), document.annex, CheckStatus::UnverifiedBasis, entry(), text()));
        }
        return;
    }
    let within = years + 1e-9 >= lo''', 1), (
'''        .explanation(name_entered_zero(value, copy(format!("{value:.4} vs limit {limit:.4}."), format!("{value:.4} gegenüber Grenze {limit:.4}."))));
''', '''        .explanation(name_forgotten_value(value, field, copy(format!("{value:.4} vs limit {limit:.4}."), format!("{value:.4} gegenüber Grenze {limit:.4}."))));
''', 1), (
'''        .explanation(name_entered_zero(value, copy(
''', '''        .explanation(name_forgotten_value(value, "bridgeDeflection", copy(
''', 1), (
'''    if value.abs() > limit {
        builder = builder.remedy(within_magnitude(subject, kind''', '''    if value == 0.0 {
        builder = leave_open(builder, forgotten_value(subject));
    } else if value.abs() > limit {
        builder = builder.remedy(within_magnitude(subject, kind''', 1), (
'''    if value.abs() > limit {
        builder = builder.remedy(within_magnitude(subject, QuantityKind::Length''', '''    if value == 0.0 {
        builder = leave_open(builder, forgotten_value(subject));
    } else if value.abs() > limit {
        builder = builder.remedy(within_magnitude(subject, QuantityKind::Length''', 1), (
'''fn a2_limit(''', '''/// 0️⃣ The text of a bridge check whose compared value is 0 beside a limit.
fn name_forgotten_value(value: f64, field: &str, text: LocalizedCopy) -> LocalizedCopy {
    if value == 0.0 { name_open_entries(&[field], text) } else { text }
}

/// 🕳️ The field and the remedy of a bridge value of 0 beside a limit.
fn forgotten_value(subject: SubjectRef) -> [(SubjectRef, LocalizedCopy); 1] {
    [(subject, copy("Enter the computed value.", "Den berechneten Wert eintragen."))]
}

fn a2_limit(''', 1))

N = I / "📊️annex-analyses/🦀️.rs"
sub(N, (
'''    let (pf, pf_target) = (form.failure_probability(), phi_cdf(-target));
    let mut builder''', '''    let (pf, pf_target) = (form.failure_probability(), phi_cdf(-target));
    let open = forgotten_means(analysis, form.beta >= target);
    let mut builder''', 1), (
'''    let alpha_second = annex_c_secondary_alpha(document.annex, alpha_lead);
    let mut builder''', '''    let alpha_second = annex_c_secondary_alpha(document.annex, alpha_lead);
    let open = forgotten_means(analysis, form.beta >= target);
    let mut builder''', 1), (
'''        .minimum(q_dim(form.beta), q_dim(target))
        .annex(document.annex)
        .explanation(copy(
''', '''        .minimum(q_dim(form.beta), q_dim(target))
        .annex(document.annex)
        .explanation(name_forgotten(&open, copy(
''', 2), (
'''form.design_e, document.reliability_class.number()),
        ));
''', '''form.design_e, document.reliability_class.number()),
        )));
''', 1), (
'''document.reliability_class.number(), lead + 1),
        ));
''', '''document.reliability_class.number(), lead + 1),
        )));
''', 1), (
'''    report.push(builder.build());
    push_annex_c_derived(''', '''    report.push(open_analysis(builder, analysis, &open).build());
    push_annex_c_derived(''', 1), (
'''Streuung σ_R, σ_E1 oder σ_E2 verringern oder die Verteilungen ändern.")),
        });
    }
    report.push(builder.build());
''', '''Streuung σ_R, σ_E1 oder σ_E2 verringern oder die Verteilungen ändern.")),
        });
    }
    report.push(open_analysis(builder, analysis, &open).build());
''', 1), (
'''/// 🎯️ β of the FORM run versus the Table B2 target''', '''/// 0️⃣ The mean values of actions that are 0 while β meets its target: an action without a mean makes β too large.
fn forgotten_means(analysis: &ReliabilityAnalysis, met: bool) -> Vec<&'static str> {
    [("actionMean", analysis.action_mean, analysis.action_sd), ("secondActionMean", analysis.second_action_mean, analysis.second_action_sd)].iter().filter(|(_, mean, scatter)| met && *mean == 0.0 && *scatter > 0.0).map(|(field, _, _)| *field).collect()
}

/// 🕳️ The text of a check with its open entries, unchanged without any.
fn name_forgotten(open: &[&str], text: LocalizedCopy) -> LocalizedCopy {
    if open.is_empty() { text } else { name_open_entries(open, text) }
}

/// 🕳️ Leaves a met FORM check open while the mean value of an action is 0.
fn open_analysis(builder: CheckBuilder, analysis: &ReliabilityAnalysis, open: &[&str]) -> CheckBuilder {
    if open.is_empty() {
        return builder;
    }
    let label = copy(format!("Reliability analysis {}", analysis.id), format!("Zuverlässigkeitsanalyse {}", analysis.id));
    leave_open(builder, open.iter().map(|field| (SubjectRef::new(&analysis.id, format!("reliabilityAnalyses[id={}].{field}", analysis.id), label.clone()), copy("Enter the mean value of the action.", "Den Mittelwert der Einwirkung eintragen."))))
}

/// 🎯️ β of the FORM run versus the Table B2 target''', 1), (
'''            let mut builder = CheckResult::assess(id, "EN 1990 Annex D", clause, subject.clone(), title)
                .minimum(q_dim(design), q_dim(series.required))
                .annex(document.annex)
                .explanation(copy(
                    format!("X_d''', '''            let open: &[&str] = if series.std_dev == 0.0 && series.variation_known <= 0.0 && design >= series.required { &["stdDev"] } else { &[] };
            let mut builder = CheckResult::assess(id, "EN 1990 Annex D", clause, subject.clone(), title)
                .minimum(q_dim(design), q_dim(series.required))
                .annex(document.annex)
                .explanation(name_forgotten(open, copy(
                    format!("X_d''', 1), (
'''gegenüber gefordert {:.4}", series.sample_size, series.mean, series.std_dev, series.required),
                ));
''', '''gegenüber gefordert {:.4}", series.sample_size, series.mean, series.std_dev, series.required),
                )));
''', 1), (
'''            report.push(builder.build());
            push_test_details(''', '''            report.push(open_series(builder, series, open, copy("Enter the standard deviation of the results or a known coefficient of variation.", "Die Standardabweichung der Ergebnisse oder einen bekannten Variationskoeffizienten eintragen.")).build());
            push_test_details(''', 1), (
'''            let mut builder = CheckResult::assess(id, "EN 1990 Annex D", clause, subject.clone(), title)
                .minimum(q_dim(design), q_dim(series.required))
                .annex(document.annex)
                .explanation(copy(
                    format!("n = {n}''', '''            let open: &[&str] = if series.theory_variation == 0.0 && design >= series.required { &["theoryVariation"] } else { &[] };
            let mut builder = CheckResult::assess(id, "EN 1990 Annex D", clause, subject.clone(), title)
                .minimum(q_dim(design), q_dim(series.required))
                .annex(document.annex)
                .explanation(name_forgotten(open, copy(
                    format!("n = {n}''', 1), (
'''gegenüber gefordert {:.4}", fit.b, fit.v_delta, fit.v_r, fit.k_n, fit.r_k, series.required),
                ));
''', '''gegenüber gefordert {:.4}", fit.b, fit.v_delta, fit.v_r, fit.k_n, fit.r_k, series.required),
                )));
''', 1), (
'''            report.push(builder.build());
        }
    }
}
//#endregion 🔖️TestSeries''', '''            report.push(open_series(builder, series, open, copy("Enter the coefficient of variation of the resistance model.", "Den Variationskoeffizienten des Widerstandsmodells eintragen.")).build());
        }
    }
}
//#endregion 🔖️TestSeries''', 1), (
'''/// 🧪️ Annex D.7.2 design value from a test series versus''', '''/// 🕳️ Leaves a met evaluation of a series open while a scatter it needs is 0.
fn open_series(builder: CheckBuilder, series: &TestSeries, open: &[&str], action: LocalizedCopy) -> CheckBuilder {
    if open.is_empty() {
        return builder;
    }
    let label = copy(format!("Test series {}", series.id), format!("Versuchsreihe {}", series.id));
    leave_open(builder, open.iter().map(|field| (SubjectRef::new(&series.id, format!("testSeries[id={}].{field}", series.id), label.clone()), action.clone())))
}

/// 🧪️ Annex D.7.2 design value from a test series versus''', 1))

sub(I / "🎚️factor-overrides/🦀️.rs", (
'''const SAME: f64 = 1.0e-9;
''', '''/// 0️⃣ The applied row that sets a ψ of the action to 0 although the annex has another value: the 0 can be meant or forgotten.
pub(super) fn zero_psi_row<'a>(document: &'a En1990Snapshot, action_id: &str) -> Option<&'a FactorOverride> {
    if document.factor_overrides.iter().all(|row| row.value != 0.0) {
        return None;
    }
    rows_for(document, action_id)
        .into_iter()
        .filter(|(_, verdict)| *verdict == Verdict::Applied)
        .map(|(index, _)| &document.factor_overrides[index])
        .find(|row| row.value == 0.0 && !same_as_annex(0.0, annex_for_action(document, row.factor, action_id)))
}

const SAME: f64 = 1.0e-9;
''', 1), (
'''            builder = builder.informative(q(row.value)).status(CheckStatus::Warning).explanation(copy(
                format!("Deviates''', '''            let text = copy(
                format!("Deviates''', 1), (
'''row.value, row.justification.trim()),
            ));
            if let Some(annex)''', '''row.value, row.justification.trim()),
            );
            let forgotten = row.value == 0.0;
            builder = builder.informative(q(row.value)).status(if forgotten { CheckStatus::UnverifiedBasis } else { CheckStatus::Warning }).explanation(if forgotten { name_open_entries(&["value"], text) } else { text });
            if let Some(annex)''', 1))

sub(A / "🎬️scene/📊️ranking-and-reliability/🦀️.rs", (
"c.utilization.is_finite() && c.status != norm::CheckStatus::NotApplicable).map(|c| (i, *en, *de, c))", "c.utilization.is_finite() && !c.evidence_only && c.status != norm::CheckStatus::NotApplicable).map(|c| (i, *en, *de, c))", 1))
sub(A / "✏️editor/🏷️field-meta/🦀️.rs", (
'FieldSpec::new("Influence coefficient", "Einflussbeiwert")', 'FieldSpec::new("Influence coefficient (0 = action does not reach the member)", "Einflussbeiwert (0 = Einwirkung erreicht das Bauteil nicht)")', 1))

K = I / "⚖️checks/📇️catalogue/🦀️.rs"
sub(K, (
'''    pub steps_de: String,
}
''', '''    pub steps_de: String,
    pub open: Vec<&'static str>,
}
''', 1), (
"mode, steps_de: steps.clone(), steps }", "mode, steps_de: steps.clone(), steps, open: Vec::new() }", 1), (
'''    pub fn limit(key: &str''', '''    /// 🕳️ Names the inputs a comparison rests on: while one of them is absent or 0, a met comparison stays open.
    fn rests_on(mut self, case: &Case, keys: &[&'static str]) -> Self {
        self.open.extend(keys.iter().copied().filter(|key| case.o(key, 0.0) == 0.0));
        self
    }
    pub fn limit(key: &str''', 1), (
'''        Ok(actions)
    }
}
''', '''        Ok(actions)
    }
    /// 🕳️ The inputs that leave every combination of the case open: an action of 0, or snow without the altitude that decides its ψ factors.
    fn open_combination(&self, inputs: &[&str]) -> Vec<&'static str> {
        let actions = if inputs.contains(&"actions") { self.actions().unwrap_or_default() } else { Vec::new() };
        let snow = actions.iter().any(|action| action.class == ActionClass::Variable && matches!(action.category.as_str(), "snow" | "snow_high"));
        let mut open = Vec::new();
        if actions.iter().any(|action| action.value == 0.0) {
            open.push("actions");
        }
        if snow && self.o("altitude", 0.0) == 0.0 {
            open.push("altitude");
        }
        open
    }
}
''', 1), (
'''/// 🧮 Evaluate one case against its''', '''/// 🕳️ Leaves a met comparison open while an input it rests on is absent or 0.
fn leave_open(builder: semio_s_plugin_norm_compliance::CheckBuilder, case: &Case, outcome: &Outcome, shared: &[&'static str]) -> semio_s_plugin_norm_compliance::CheckBuilder {
    let keys: Vec<&str> = outcome.open.iter().chain(shared).copied().collect();
    if keys.is_empty() {
        return builder;
    }
    let listed = keys.join(", ");
    let open = builder.status(CheckStatus::UnverifiedBasis).explanation(loc(
        &format!("{} The check stays open: the input is missing or 0 for {listed}. A 0 can be meant or forgotten.", outcome.steps),
        &format!("{} Der Nachweis bleibt offen: Die Eingabe fehlt oder ist 0 für {listed}. Eine 0 kann gemeint oder vergessen sein.", outcome.steps_de),
    ));
    keys.iter().fold(open, |builder, key| {
        let path = semio_s_plugin_norm_compliance::design_case::input_path(&case.id, key, !case.text.contains_key(*key));
        builder.remedy(Remedy::advisory(SubjectRef::new(&case.id, path, loc(&format!("Input {key}"), &format!("Eingabe {key}"))), loc(&format!("Enter the input {key}."), &format!("Die Eingabe {key} eintragen."))))
    })
}

/// 🧮 Evaluate one case against its''', 1), (
"record_ndp_reads(|| (e.eval)(case));", "record_ndp_reads(|| (e.eval)(case).map(|outcomes| (outcomes, case.open_combination(e.inputs))));", 1), (
"        Ok(outcomes) => outcomes\n", "        Ok((outcomes, shared)) => outcomes\n", 1), (
'''({}).", o.key), &format!("Beanspruchung auf höchstens den Grenzwert begrenzen ({}).", o.key))) })
                        } else {
                            builder
                        };''', '''({}).", o.key), &format!("Beanspruchung auf höchstens den Grenzwert begrenzen ({}).", o.key))) })
                        } else {
                            leave_open(builder, case, &o, &shared)
                        };''', 1), (
'''                            builder.status(CheckStatus::Warning)
                        } else {
                            builder
                        };''', '''                            builder.status(CheckStatus::Warning)
                        } else {
                            leave_open(builder, case, &o, &[])
                        };''', 1), (
'''DIM, ed, xd, format!("{} ≤ {}", f(ed), f(xd))));''', '''DIM, ed, xd, format!("{} ≤ {}", f(ed), f(xd))).rests_on(c, &["e_d"]));''', 1), (
'''    positive(gamma_rd, "gamma_rd")?;
''', '''    positive(gamma_rd, "gamma_rd")?;
    positive(gamma_sd, "gamma_sd")?;
''', 1), (
'''DIM, e_d, r_d, format!("E_d = {}, R_d = {}", f(e_d), f(r_d))),''', '''DIM, e_d, r_d, format!("E_d = {}, R_d = {}", f(e_d), f(r_d))).rests_on(c, &["gamma_f", "f_rep"]),''', 1), (
'''    let delta_c = c.n("delta_sigma_c")? / c.o("gamma_mf", 1.0);
''', '''    for (key, value) in [("delta_sigma_c", c.n("delta_sigma_c")?), ("gamma_mf", c.o("gamma_mf", 1.0)), ("gamma_ff", c.o("gamma_ff", 1.0))] {
        positive(value, key)?;
    }
    let delta_c = c.n("delta_sigma_c")? / c.o("gamma_mf", 1.0);
''', 1), (
'''    Ok(vec![Outcome::limit("miner"''', '''    let mut sum = Outcome::limit("miner"''', 1), (
'''scaled.len(), f(delta_c), f(damage)))])
''', '''scaled.len(), f(delta_c), f(damage)));
    if spectrum.iter().any(|(range, cycles)| *range == 0.0 || *cycles == 0.0) {
        sum.open.push("spectrum");
    }
    Ok(vec![sum])
''', 1), (
'''f(w_net), f(span), f(ratio_net))),''', '''f(w_net), f(span), f(ratio_net))).rests_on(c, &["w1", "w3"]),''', 1), (
'''format!("w3 = {}; L/{}", f(w3), f(ratio_w3))),''', '''format!("w3 = {}; L/{}", f(w3), f(ratio_w3))).rests_on(c, &["w3"]),''', 1), (
'''f(u), f(ratio), f(height * 1000.0 / ratio))));''', '''f(u), f(ratio), f(height * 1000.0 / ratio))).rests_on(c, &["u"]));''', 1), (
'''f(drift), f(ratio), f(storey * 1000.0 / ratio))));''', '''f(drift), f(ratio), f(storey * 1000.0 / ratio))).rests_on(c, &["u_storey"]));''', 1), (
'''format!("a_v = {} vs {}", f(a), f(limit))));''', '''format!("a_v = {} vs {}", f(a), f(limit))).rests_on(c, &["acc_v"]));''', 1), (
'''format!("a_h = {} vs {}", f(a), f(limit))));''', '''format!("a_h = {} vs {}", f(a), f(limit))).rests_on(c, &["acc_h"]));''', 1), (
'''format!("a = {} vs {}", f(a), f(limit))));''', '''format!("a = {} vs {}", f(a), f(limit))).rests_on(c, &["deck_acc"]));''', 1), (
'''f(t), f(limit), f(v))));''', '''f(t), f(limit), f(v))).rests_on(c, &["twist"]));''', 1), (
'''f(delta), f(ratio), f(span * 1000.0 / ratio))));''', '''f(delta), f(ratio), f(span * 1000.0 / ratio))).rests_on(c, &["deflection"]));''', 1))
text = pending[K]
beta = '''format!("β = {} vs β_t = {}", f(form.beta), f(beta_t))),'''
assert text.count(beta) == 2
first, second, third = text.split(beta)
pending[K] = first + beta[:-1] + '.rests_on(c, &["e_mean", "e2_mean"]),' + second + beta[:-1] + '.rests_on(c, &["e_mean"]),' + third

exec((Path(__file__).parent / "en1990-zero-entries-oracle.py").read_text())
for path, text in pending.items():
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)
print(len(pending), "files written")

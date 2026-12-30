//! 🧰️ Report helpers of the EN 1990 compliance report: the copy, quantity and subject helpers, the resistance check builder and the action list per member. See [`super`].

use super::*;

//#region 🔖️ComplianceReport
pub(super) fn copy(en: impl Into<String>, de: impl Into<String>) -> LocalizedCopy {
    LocalizedCopy::new(en, de)
}

pub(super) fn q_force(n: f64) -> Quantity {
    Quantity::new(QuantityKind::Force, n)
}

pub(super) fn q_len(m: f64) -> Quantity {
    Quantity::new(QuantityKind::Length, m)
}

pub(super) fn q_dim(v: f64) -> Quantity {
    Quantity::new(QuantityKind::Dimensionless, v)
}

pub(super) fn member_label(member: &Member) -> LocalizedCopy {
    copy(member.label_en.clone(), member.label_de.clone())
}

pub(super) fn project_subject(document: &En1990Snapshot) -> SubjectRef {
    SubjectRef::new(
        document.project_id.clone(),
        "projectId",
        copy(format!("Project {}", document.project_id), format!("Projekt {}", document.project_id)),
    )
}

pub(super) fn member_path(member_id: &str, field: &str) -> String {
    format!("members[id={member_id}].{field}")
}

pub(super) fn member_subject(member: &Member, field: &str) -> SubjectRef {
    SubjectRef::new(&member.id, member_path(&member.id, field), member_label(member))
}

fn influence_for(effects: &[MemberEffect], member_id: &str, action_id: &str) -> f64 {
    effects.iter().find(|e| e.member_id == member_id && e.action_id == action_id).map_or(0.0, |e| e.influence)
}

/// 🚦️ The exclusive group id of a variable action: its typed `trafficGroups` row (lower-case group id such as `gr1a`) wins over the free `group` text.
pub fn effective_group(document: &En1990Snapshot, variable: &VariableAction) -> String {
    document.traffic_groups.iter().find(|row| row.variable_id == variable.id).map_or_else(|| group_name(&variable.group).to_owned(), |row| row.group.as_str().to_string())
}

/// 🆔️ The registry id of the coefficient of a component category in a traffic load group.
pub fn group_coefficient_id(group: LoadGroup, category: &str) -> String {
    format!("ndp.en1990.a2.group.{}.{category}", group.as_str())
}

/// 🚦️ Every traffic action whose load group does not act as one load: its components carry different group ids, or none, so the generator combines them as alternatives or with reduced accompanying values and can underestimate the load. A component that a `trafficGroups` row places in another group for which the registry has a cell (LM1 accompanying gr2 or gr5, EN 1991-2 Table 4.4a) is no component of its own group, as long as that group keeps one of the same category.
pub fn split_traffic(document: &En1990Snapshot) -> Vec<(&VariableAction, &'static str)> {
    let traffic: Vec<_> = document.variables.iter().filter_map(|variable| traffic_group(&variable.category).map(|group| (variable, group, effective_group(document, variable)))).collect();
    let accompanies = |(variable, group, id): &(&VariableAction, &'static str, String)| {
        id != group
            && document.traffic_groups.iter().find(|row| row.variable_id == variable.id).is_some_and(|row| semio_s_plugin_norm_compliance::ndp(&group_coefficient_id(row.group, &variable.category)).is_some())
            && traffic.iter().any(|(other, _, other_id)| other.category == variable.category && other_id == group)
    };
    let own: Vec<_> = traffic.iter().filter(|entry| !accompanies(entry)).collect();
    own.iter().filter(|(variable, group, id)| own.iter().any(|(other, other_group, other_id)| other.id != variable.id && other_group == group && (other_id != id || id.is_empty()))).map(|(variable, group, _)| (*variable, *group)).collect()
}

/// 🔢️ The coefficient applied to the declared characteristic value of a traffic component: 1.0 without a table row, the registry value of the (group, category) pair with one, `None` when the registry holds no value for the pair.
pub fn group_coefficient(document: &En1990Snapshot, variable: &VariableAction) -> Option<f64> {
    document.traffic_groups.iter().find(|row| row.variable_id == variable.id).map_or(Some(1.0), |row| ndp_lookup(document.annex, &group_coefficient_id(row.group, &variable.category)))
}

/// ⚡️ The document's actions as generator input with `influence(action_id)` as effect factor: the sign of the effect alone decides γG,sup or γG,inf for permanents and whether a variable action is counted.
pub fn actions_with(document: &En1990Snapshot, influence: impl Fn(&str) -> f64) -> Vec<Action> {
    let mut actions = Vec::new();
    for permanent in &document.permanents {
        let class = match permanent.kind {
            semio_s_artifact_norm_en1990_model::PermanentKind::GSup | semio_s_artifact_norm_en1990_model::PermanentKind::GInf => ActionClass::Permanent,
            semio_s_artifact_norm_en1990_model::PermanentKind::Prestress => ActionClass::Prestress,
            _ => continue,
        };
        actions.push(Action::new(&permanent.id, class, influence(&permanent.id) * permanent.gk).overrides(factor_overrides::action_override(document, &permanent.id)));
    }
    for variable in &document.variables {
        let value = influence(&variable.id) * variable.qk * group_coefficient(document, variable).unwrap_or(1.0);
        let category = resolve_psi_category(document.annex, &variable.category, document.altitude_m);
        actions.push(Action::new(&variable.id, ActionClass::Variable, value).category(category).group(effective_group(document, variable)).overrides(factor_overrides::action_override(document, &variable.id)));
    }
    actions.extend(document.accidentals.iter().map(|a| Action::new(&a.id, ActionClass::Accidental, influence(&a.id) * a.ad)));
    actions.extend(document.seismics.iter().map(|s| Action::new(&s.id, ActionClass::Seismic, influence(&s.id) * s.a_ed())));
    actions
}

/// ⚡️ The member's actions as generator input: effect = influence × magnitude.
pub fn member_actions(document: &En1990Snapshot, member_id: &str) -> Vec<Action> {
    let mut actions = actions_with(document, |action_id| influence_for(&document.effects, member_id, action_id));
    apply_wind_cap(document, member_id, &mut actions);
    actions
}

/// 🧢️ F*_W of Annex A2.2.2: while a traffic load acts, a persistent wind action of a bridge member with a declared basic wind speed v_b contributes at most F_Wk·(v*/v_b)² (registry `a2.fw.speed_cap`); without a declared speed the wind action stays uncapped.
fn apply_wind_cap(document: &En1990Snapshot, member_id: &str, actions: &mut [Action]) {
    let Some(speed) = document.bridge_sls.iter().find(|row| row.member_id == member_id).map(|row| row.basic_wind_speed).filter(|speed| *speed > 0.0) else { return };
    let ratio = (ndp(document.annex, "ndp.en1990.a2.fw.speed_cap") / speed).powi(2);
    if !(ratio < 1.0) {
        return;
    }
    for action in actions.iter_mut().filter(|action| action.class == ActionClass::Variable && non_simultaneous_family(&action.category) == Some("wind") && !is_execution_category(&action.category)) {
        action.cap = Some(action.value.abs() * ratio);
    }
}

/// 🧭️ The generator context of one limit-state family of the document, `None` when structure kind or reliability class are invalid.
pub fn context_for(document: &En1990Snapshot, set: FactorSet) -> Option<Context> {
    let k_fi = factor_overrides::global_override(document, FactorKind::KFi);
    let mut ctx = Context::new(document.annex, document.structure_kind.domain(), set, k_fi.or_else(|| k_fi_for_rc(document.annex, document.reliability_class.number()))?);
    if k_fi.is_some() {
        ctx = ctx.with_k_fi_override();
    }
    Some(match factor_overrides::global_override(document, FactorKind::Xi) {
        Some(xi) => ctx.with_xi(xi),
        None => ctx,
    })
}

pub(super) fn annex_tag(document: &En1990Snapshot, set: FactorSet) -> String {
    let domain = if document.structure_kind.is_bridge() { Domain::Bridge } else { Domain::Building };
    format!("EN 1990 {} {}", match set { FactorSet::EquA => "EQU", FactorSet::StrB => "STR", FactorSet::GeoC | FactorSet::Geo2 => "GEO" }, set.label(domain))
}

/// ↕️ Both senses of an effect: the largest and the smallest value are verified against a resistance or criterion that holds in both.
pub(super) const DIRECTIONS: [f64; 2] = [1.0, -1.0];

/// 🧮️ The governing combination in one direction; the minimum counts only when the effect reverses, because a smaller effect of the same sign never governs.
pub(super) fn extreme(ctx: &Context, actions: &[Action], equation: Equation, direction: f64) -> Option<Combination> {
    governing_dir(ctx, actions, equation, direction).ok()?.0.filter(|combination| direction > 0.0 || combination.total() < 0.0)
}

/// 🏷️ The check id of one direction: the reversed effect carries the suffix `.min`.
pub(super) fn directed_id(id: String, direction: f64) -> String {
    if direction < 0.0 { format!("{id}.min") } else { id }
}

/// 🏷️ The check title of one direction.
pub(super) fn directed_title(en: impl std::fmt::Display, de: impl std::fmt::Display, direction: f64) -> LocalizedCopy {
    if direction < 0.0 { copy(format!("{en} – effect reversal (minimum)"), format!("{de} – Vorzeichenwechsel (Minimum)")) } else { copy(en.to_string(), de.to_string()) }
}

/// 📏️ The remedy of a movement limited in magnitude: the bound with the sign of the current value.
pub(super) fn within_magnitude(subject: SubjectRef, kind: QuantityKind, value: f64, limit: f64, action: LocalizedCopy) -> Remedy {
    if value < 0.0 { Remedy::at_least(subject, Quantity::new(kind, value), Quantity::new(kind, -limit), action) } else { Remedy::at_most(subject, Quantity::new(kind, value), Quantity::new(kind, limit), action) }
}

/// 🕳️ An action whose part in the combinations of a member is not known, with the field to fill in.
pub(super) struct OpenAction {
    pub class: ActionClass,
    pub name: LocalizedCopy,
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
            open.push(OpenAction { class, name: copy(id, id), field: field("effects".into()), action: copy(format!("Enter the influence of {id} on '{}'; enter 0 if it does not reach the member.", member.id), format!("Die Wirkung von {id} auf '{}' eintragen; 0, wenn sie das Bauteil nicht erreicht.", member.id)) });
            continue;
        };
        if effect.influence == 0.0 {
            continue;
        }
        if magnitude == 0.0 {
            open.push(OpenAction { class, name: copy(id, id), field: field(format!("{table}[id={id}].{key}")), action: copy(format!("Enter the magnitude of {id}."), format!("Die Größe von {id} eintragen.")) });
        }
        if class != ActionClass::Variable {
            continue;
        }
        if document.altitude_m == 0.0 && document.variables.iter().any(|variable| variable.id == *id && matches!(variable.category.as_str(), "snow" | "snow_high")) {
            open.push(OpenAction { class, name: copy(format!("{id} ({})", field_name("altitudeM").en), format!("{id} ({})", field_name("altitudeM").de)), field: SubjectRef::new(document.project_id.clone(), "altitudeM", field_name("altitudeM")), action: copy("Enter the altitude of the site; it decides the ψ factors of snow.", "Die Höhe des Standorts eintragen; sie bestimmt die ψ-Beiwerte für Schnee.") });
        }
        if let Some(row) = factor_overrides::zero_psi_row(document, id) {
            open.push(OpenAction { class, name: copy(format!("{id} ({} = 0)", row.factor), format!("{id} ({} = 0)", row.factor)), field: field(format!("factorOverrides[id={}].value", row.id)), action: copy(format!("Enter the project value of {} in the override {}.", row.factor, row.id), format!("Den Projektwert von {} in der Überschreibung {} eintragen.", row.factor, row.id)) });
        }
    }
    open
}

/// 🧮️ The open actions that take part in a combination: permanent and variable ones always, the design action of an accidental or seismic situation only there.
pub(super) fn open_in(open: &[OpenAction], design: Option<ActionClass>) -> Vec<&OpenAction> {
    open.iter().filter(|action| matches!(action.class, ActionClass::Permanent | ActionClass::Prestress | ActionClass::Variable) || Some(action.class) == design).collect()
}

/// 🕳️ Adds to the text of a met check which entries leave it open, as listed.
fn with_open_entries(listed: &LocalizedCopy, text: LocalizedCopy) -> LocalizedCopy {
    copy(format!("{} The check stays open: the entry is missing or 0 for {}. A 0 can be meant or forgotten.", text.en, listed.en), format!("{} Der Nachweis bleibt offen: Der Eintrag fehlt oder ist 0 für {}. Eine 0 kann gemeint oder vergessen sein.", text.de, listed.de))
}

/// 🕳️ Adds to the text of a met check which fields leave it open.
pub(super) fn name_open_entries(names: &[&str], text: LocalizedCopy) -> LocalizedCopy {
    with_open_entries(&quoted(names), text)
}

/// 🕳️ Adds to the text of a met check which actions leave it open.
pub(super) fn name_open_actions<'a>(open: impl IntoIterator<Item = &'a OpenAction>, text: LocalizedCopy) -> LocalizedCopy {
    let (en, de): (Vec<&str>, Vec<&str>) = open.into_iter().map(|action| (action.name.en.as_str(), action.name.de.as_str())).unzip();
    with_open_entries(&copy(en.join(", "), de.join(", ")), text)
}

/// 🕳️ Leaves a met check open: its verdict is `unverifiedBasis`, and every field to fill in gets a remedy.
pub(super) fn leave_open(builder: CheckBuilder, fields: impl IntoIterator<Item = (SubjectRef, LocalizedCopy)>) -> CheckBuilder {
    fields.into_iter().fold(builder.status(CheckStatus::UnverifiedBasis), |builder, (subject, action)| builder.remedy(Remedy::advisory(subject, action)))
}

/// 📕️ Leaves a met check open because of the basis it rests on, and says why.
pub(super) fn open_basis(builder: CheckBuilder, text: LocalizedCopy, note: LocalizedCopy) -> CheckBuilder {
    builder.status(CheckStatus::UnverifiedBasis).explanation(with_note(text, note))
}

/// 🗒️ A text followed by a note.
pub(super) fn with_note(text: LocalizedCopy, note: LocalizedCopy) -> LocalizedCopy {
    let joined = |text: String, note: String| format!("{}. {note}", text.trim_end_matches('.'));
    copy(joined(text.en, note.en), joined(text.de, note.de))
}

/// 📏️ The text of a recommendation that is not met: the declared and the recommended value and the action, so that a row that is open because of its unverified basis still shows the deviation.
pub(super) fn unmet_recommendation(text: LocalizedCopy, declared: &str, recommended: &str, action: &LocalizedCopy) -> LocalizedCopy {
    copy(
        format!("{} The recommended value is not met: declared {declared}, recommended {recommended}. {}", text.en, action.en),
        format!("{} Der empfohlene Wert ist nicht eingehalten: angegeben {declared}, empfohlen {recommended}. {}", text.de, action.de),
    )
}

/// ⚖️ Explains a combination check and leaves it open while it is met only without the open actions; a failed check stays failed.
pub(super) fn settle_combination(builder: CheckBuilder, effect: f64, resistance: f64, open: &[&OpenAction], text: LocalizedCopy) -> CheckBuilder {
    let met = effect <= resistance || resistance > 0.0 && within_limit(effect / resistance);
    if !met || open.is_empty() {
        return builder.explanation(text);
    }
    leave_open(builder.explanation(name_open_actions(open.iter().copied(), text)), open.iter().map(|action| (action.field.clone(), action.action.clone())))
}

/// ✅️ One effect-versus-resistance check; an effect against the verified direction uses nothing of the resistance (its own direction is a check of its own), so it counts as 0; a failing check carries the `at_least` remedy on the resistance field.
pub(super) struct ResistanceCheck<'a> {
    pub id: String,
    pub part: String,
    pub clause: ClauseId,
    pub subject: SubjectRef,
    pub title: LocalizedCopy,
    pub annex: AnnexChoice,
    pub effect: f64,
    pub resistance: f64,
    pub explanation: LocalizedCopy,
    pub remedy_en: &'a str,
    pub remedy_de: &'a str,
    pub open: Vec<&'a OpenAction>,
}

impl ResistanceCheck<'_> {
    pub(super) fn build(self) -> CheckResult {
        self.build_citing(&[])
    }

    pub(super) fn build_citing(self, ndps: &[&str]) -> CheckResult {
        self.builder(ndps).build()
    }

    /// 🧱️ The check before it is built, for a verdict that depends on more than effect and resistance.
    pub(super) fn builder(mut self, ndps: &[&str]) -> CheckBuilder {
        self.effect = self.effect.max(0.0);
        let mut builder = CheckResult::assess(self.id, self.part, self.clause, self.subject.clone(), self.title).utilization(q_force(self.effect), q_force(self.resistance)).annex(self.annex);
        builder = settle_combination(builder, self.effect, self.resistance, &self.open, self.explanation);
        for id in ndps {
            builder = builder.ndp(id);
        }
        builder = builder.ndp_reads();
        if self.effect > self.resistance {
            builder = builder.remedy(Remedy::at_least(
                self.subject,
                q_force(self.resistance),
                q_force(self.effect),
                copy(format!("{} to at least {:.1} kN.", self.remedy_en, self.effect / 1000.0), format!("{} auf mindestens {} kN.", self.remedy_de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", self.effect / 1000.0)))),
            ));
        }
        builder
    }
}

/// 🕳️ A check that cannot be carried out because an input is missing: reported under its own id with the verdict `status` and one remedy per missing field, so that it never disappears without a notice.
pub(super) fn missing_input(id: String, part: &str, clause: ClauseId, title: LocalizedCopy, annex: AnnexChoice, status: CheckStatus, fields: Vec<(SubjectRef, LocalizedCopy)>, explanation: LocalizedCopy) -> CheckResult {
    let builder = CheckResult::assess(id, part, clause, fields[0].0.clone(), title).evidence_only(status).annex(annex).explanation(explanation);
    fields.into_iter().fold(builder, |builder, (subject, action)| builder.remedy(Remedy::advisory(subject, action))).build()
}

pub(super) fn not_applicable(id: String, part: &str, clause: ClauseId, subject: SubjectRef, title: LocalizedCopy, annex: AnnexChoice, reason: LocalizedCopy) -> CheckResult {
    CheckResult::assess(id, part, clause, subject, title).annex(annex).not_applicable(reason).build()
}
//#endregion 🔖️ComplianceReport

/// 📜️ Registry ids (`ndp.en1990.*`) of the unverified values a variable action category relies on.
pub(super) fn psi_ndps(document: &En1990Snapshot) -> Vec<&'static str> {
    let mut ids = Vec::new();
    for variable in &document.variables {
        match variable.category.as_str() {
            "temperature_bridge" if document.annex == AnnexChoice::De => ids.push("ndp.en1990.e90-25.1"),
            "footbridge_crowd" | "footbridge_service" => ids.push("ndp.en1990.e90-25.2"),
            _ => {}
        }
    }
    ids
}

/// 📜️ Registry ids cited by the ULS combination checks of the document.
pub(super) fn uls_ndps(document: &En1990Snapshot, equ: bool) -> Vec<&'static str> {
    let mut ids = psi_ndps(document);
    if document.annex == AnnexChoice::De && !equ {
        ids.push("ndp.en1990.e90-16.1");
    }
    if equ && document.structure_kind.is_bridge() {
        ids.push("ndp.en1990.e90-26.1");
    }
    ids
}

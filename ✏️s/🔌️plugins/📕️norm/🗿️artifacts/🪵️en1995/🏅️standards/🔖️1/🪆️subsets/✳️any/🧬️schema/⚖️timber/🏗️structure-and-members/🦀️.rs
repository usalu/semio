//! 🏗️ Structure and member assessments of the EN 1995 timber checks: the integrity checks, the structure entry point and the member, floor and fire assessments. See [`super`].

use super::*;

/// 🏷️ The name of a list as the editor shows it.
pub fn list_label(table: &str) -> (&'static str, &'static str) {
    match table {
        "members" => ("Members", "Bauteile"),
        "memberActions" => ("Characteristic actions", "Charakteristische Einwirkungen"),
        "connections" => ("Connections", "Verbindungen"),
        "connectionActions" => ("Characteristic fastener actions", "Charakteristische Verbindungsmitteleinwirkungen"),
        "cases" => ("Catalogue cases", "Katalogfälle"),
        "caseNumbers" => ("Case numbers", "Fallzahlen"),
        "caseTexts" => ("Case texts", "Falltexte"),
        "placements" => ("Placements", "Platzierungen"),
        "tapers" => ("Tapered and curved members", "Verjüngte und gekrümmte Bauteile"),
        "cutouts" => ("Notches and holes", "Ausklinkungen und Löcher"),
        "fasteners" => ("Fastener patterns", "Verbindungsmittelbilder"),
        "panels" => ("CLT panels", "BSP-Platten"),
        "floors" => ("Timber floors", "Holzdecken"),
        "diaphragms" => ("Diaphragms", "Scheiben"),
        "trusses" => ("Trusses", "Fachwerkträger"),
        "bracings" => ("Bracings", "Aussteifungen"),
        "decks" => ("Stress-laminated decks", "Vorgespannte Brettstapeldecks"),
        other => unreachable!("{other} is no list of the document"),
    }
}

/// 🏗 Evaluate all members and connections for the chosen annex.
fn push_duplicate_ids(report: &mut CheckReport, annex: AnnexChoice, table: &str, ids: &[String], path_for: &dyn Fn(&str) -> String) {
    push_duplicate_ids_in(report, annex, table, ids, None, path_for);
}

/// 🆔️ Duplicate ids of the rows nested in the design case `owner` (its numbers or texts): the verdict is filed under the case and its id carries the case, so two cases may repeat the same key; there the text calls the row by the label of its input.
fn push_duplicate_ids_in(report: &mut CheckReport, annex: AnnexChoice, table: &str, ids: &[String], owner: Option<&CaseRow>, path_for: &dyn Fn(&str) -> String) {
    let (entity, scope) = (|id: &str| owner.map_or(id, |case| case.id.as_str()).to_string(), owner.map_or(String::new(), |case| format!("{}.", case.id)));
    let (list_en, list_de) = list_label(table);
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for id in ids {
        *counts.entry(id.clone()).or_insert(0) += 1;
    }
    for (id, count) in counts {
        if count < 2 {
            continue;
        }
        let path = path_for(&id);
        let subject = SubjectRef::new(entity(&id), &path, loc(list_en, list_de));
        let (repeated, rename) = match owner {
            None => (
                loc(&format!("Id '{id}' appears {count} times in “{list_en}”; each id must be unique."), &format!("Id '{id}' kommt in „{list_de}“ {count}-mal vor; jede Id muss eindeutig sein.")),
                loc(&format!("Rename one entry '{id}' to a free id."), &format!("Einen Eintrag '{id}' auf eine freie Id umbenennen.")),
            ),
            Some(case) => {
                let (en, de) = input_row(&case.entry_id, &id).map_or((id.as_str(), id.as_str()), |row| (row.en, row.de));
                (
                    loc(&format!("“{en}” is entered {count} times in case '{}'; each input may be entered once.", case.id), &format!("„{de}“ ist im Fall '{}' {count}-mal eingegeben; jede Eingabe darf nur einmal vorkommen.", case.id)),
                    loc(&format!("Keep “{en}” once."), &format!("„{de}“ nur einmal stehen lassen.")),
                )
            }
        };
        let options: Vec<String> = ids.iter().filter(|x| x.as_str() != id).cloned().collect();
        let free = if options.is_empty() { vec![format!("{id}-unique")] } else { options };
        report.push(
            CheckResult::assess(
                format!("en1995.integrity.duplicate.{table}.{scope}{id}"),
                "EN 1995 integrity",
                ClauseId::new("EN 1995-1-1", "§1", "id"),
                subject.clone(),
                loc(&format!("Unique ids in “{list_en}”"), &format!("Eindeutige Ids in „{list_de}“")),
            )
            .annex(annex)
            .explanation(repeated)
            .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
            .remedy(Remedy::one_of(
                subject,
                free,
                rename,
            ))
            .build(),
        );
    }
}

fn push_referential_integrity(report: &mut CheckReport, annex: AnnexChoice, members: &[TimberMember], connections: &[TimberConnection], placements: &[Placement], tapers: &[Taper], cutouts: &[Cutout], fasteners: &[Fastener], panels: &[Panel], floors: &[Floor], diaphragms: &[Diaphragm], trusses: &[Truss], bracings: &[Bracing], decks: &[Deck]) {
    push_duplicate_ids(
        report,
        annex,
        "members",
        &members.iter().map(|m| m.id.clone()).collect::<Vec<_>>(),
        &|id| format!("members[id={id}].id"),
    );
    push_duplicate_ids(
        report,
        annex,
        "connections",
        &connections.iter().map(|c| c.id.clone()).collect::<Vec<_>>(),
        &|id| format!("connections[id={id}].id"),
    );
    push_duplicate_ids(report, annex, "placements", &placements.iter().map(|p| p.id.clone()).collect::<Vec<_>>(), &|id| format!("placements[id={id}].id"));
    push_duplicate_ids(report, annex, "tapers", &tapers.iter().map(|p| p.id.clone()).collect::<Vec<_>>(), &|id| format!("tapers[id={id}].id"));
    push_duplicate_ids(report, annex, "cutouts", &cutouts.iter().map(|p| p.id.clone()).collect::<Vec<_>>(), &|id| format!("cutouts[id={id}].id"));
    push_duplicate_ids(report, annex, "fasteners", &fasteners.iter().map(|p| p.id.clone()).collect::<Vec<_>>(), &|id| format!("fasteners[id={id}].id"));
    push_duplicate_ids(report, annex, "panels", &panels.iter().map(|p| p.id.clone()).collect::<Vec<_>>(), &|id| format!("panels[id={id}].id"));
    push_duplicate_ids(report, annex, "floors", &floors.iter().map(|p| p.id.clone()).collect::<Vec<_>>(), &|id| format!("floors[id={id}].id"));
    push_duplicate_ids(report, annex, "diaphragms", &diaphragms.iter().map(|p| p.id.clone()).collect::<Vec<_>>(), &|id| format!("diaphragms[id={id}].id"));
    push_duplicate_ids(report, annex, "trusses", &trusses.iter().map(|p| p.id.clone()).collect::<Vec<_>>(), &|id| format!("trusses[id={id}].id"));
    push_duplicate_ids(report, annex, "bracings", &bracings.iter().map(|p| p.id.clone()).collect::<Vec<_>>(), &|id| format!("bracings[id={id}].id"));
    push_duplicate_ids(report, annex, "decks", &decks.iter().map(|p| p.id.clone()).collect::<Vec<_>>(), &|id| format!("decks[id={id}].id"));
    for m in members {
        let mid = &m.id;
        push_duplicate_ids(
            report,
            annex,
            "memberActions",
            &m.actions.iter().map(|a| a.id.clone()).collect::<Vec<_>>(),
            &|id| format!("members[id={mid}].actions[id={id}].id"),
        );
    }
    for c in connections {
        let cid = &c.id;
        push_duplicate_ids(
            report,
            annex,
            "connectionActions",
            &c.actions.iter().map(|a| a.id.clone()).collect::<Vec<_>>(),
            &|id| format!("connections[id={cid}].actions[id={id}].id"),
        );
    }
}

pub fn evaluate_structure(document: &En1995Snapshot) -> CheckReport {
    evaluate_scoped(document, Scope::All)
}

/// 🧹️ Drops the registry reads no check cites, so a read made outside a check never reaches the next check: a unit cites the same parameters whether it runs alone or after its predecessors.
pub(super) fn discard_ndp_reads() {
    let _ = semio_s_plugin_norm_compliance::drain_ndp_reads();
}

/// 🎯️ The evaluation restricted to `scope` (global integrity and verdicts, or one member, connection or catalogue-case row); the ordered concatenation of all scopes is [`evaluate_structure`].
pub fn evaluate_scoped(document: &En1995Snapshot, scope: Scope<'_>) -> CheckReport {
    let annex = document.annex;
    let (members, connections) = (&document.members, &document.connections);
    let mut report = CheckReport::default();
    let params = AnnexParams::new(annex, document.reliability_class).with_uls_equation(document.uls_equation);
    discard_ndp_reads();
    if scope.globals() {
        push_referential_integrity(&mut report, annex, members, connections, &document.placements, &document.tapers, &document.cutouts, &document.fasteners, &document.panels, &document.floors, &document.diaphragms, &document.trusses, &document.bracings, &document.decks);
        push_duplicate_ids(&mut report, annex, "cases", &document.cases.iter().map(|c| c.id.clone()).collect::<Vec<_>>(), &|id| format!("cases[id={id}].id"));
        for c in &document.cases {
            let cid = &c.id;
            push_duplicate_ids_in(&mut report, annex, "caseNumbers", &c.numbers.iter().map(|n| n.id.clone()).collect::<Vec<_>>(), Some(c), &|id| format!("cases[id={cid}].numbers[id={id}].id"));
            push_duplicate_ids_in(&mut report, annex, "caseTexts", &c.texts.iter().map(|t| t.id.clone()).collect::<Vec<_>>(), Some(c), &|id| format!("cases[id={cid}].texts[id={id}].id"));
        }
        if members.is_empty() && document.cases.is_empty() {
            report.push(
                CheckResult::assess(
                    "en1995.subject.empty",
                    "EN 1995-1-1",
                    ClauseId::new("EN 1995-1-1", "§1", "1"),
                    SubjectRef::whole(loc("Timber structure", "Holztragwerk")),
                    loc("Subject completeness", "Vollständigkeit des Gegenstands"),
                )
                .not_applicable(loc("No timber members or catalogue cases defined.", "Keine Holzbauteile oder Katalogfälle definiert."))
                .build(),
            );
        }
    }
    for (index, m) in members.iter().enumerate().filter(|(index, _)| scope.admits("members", *index)) {
        discard_ndp_reads();
        report.extend(with_violations(evaluate_member(annex, &params, m), member_violations(annex, m)));
    }
    for (index, c) in connections.iter().enumerate().filter(|(index, _)| scope.admits("connections", *index)) {
        discard_ndp_reads();
        report.extend(with_violations(evaluate_connection(annex, &params, c), connection_violations(annex, c)));
    }
    for (index, c) in document.cases.iter().enumerate().filter(|(index, _)| scope.admits("cases", *index)) {
        discard_ndp_reads();
        report.extend(evaluate_document_case(annex, c));
    }
    for table in ENTITY_TABLES {
        for index in (0..entity_ids(document, table).len()).filter(|index| scope.admits(table, *index)) {
            discard_ndp_reads();
            report.extend(with_violations(evaluate_entity(document, table, index), entity_violations(document, table, index)));
        }
    }
    discard_ndp_reads();
    report
}

/// 📇️ The checks of a case the document holds: its negative numbers as failed checks, otherwise [`evaluate_case_row`]. The rows of typed entities carry computed numbers and skip this step.
pub fn evaluate_document_case(annex: AnnexChoice, c: &CaseRow) -> Vec<CheckResult> {
    let below = numbers_below_zero(&semio_s_plugin_norm_compliance::design_case::DesignCase::from(c), annex);
    if below.is_empty() { evaluate_case_row(annex, c) } else { below }
}

/// 📇️ The catalogue verification of one document case through the shared design-case bridge: input issues with remedies, then the `T-nn` checks on the numeric and text rows (N, mm, N/mm², degrees) with a sizing remedy on failure.
pub fn evaluate_case_row(annex: AnnexChoice, c: &CaseRow) -> Vec<CheckResult> {
    evaluate_design_case(&semio_s_plugin_norm_compliance::design_case::DesignCase::from(c), annex)
}

/// 📐️ [`evaluate_case_row`] without a proven size: the checks of one of several load combinations, of which only the worst is sized.
pub(super) fn measure_case_row(annex: AnnexChoice, c: &CaseRow) -> Vec<CheckResult> {
    measure_design_case(&semio_s_plugin_norm_compliance::design_case::DesignCase::from(c), annex)
}

/// 🗂️ One warning per imposed action without a load category A to H: its combination factors are not entered, so ψ₀ = ψ₁ = ψ₂ = 1 is applied and said.
pub(super) fn uncategorised_actions<'a>(annex: AnnexChoice, owner: &SubjectRef, actions: impl Iterator<Item = (&'a str, semio_s_artifact_norm_en1995_model::ActionKind, semio_s_artifact_norm_en1995_model::ImposedCategory)>) -> Vec<CheckResult> {
    use semio_s_artifact_norm_en1995_model::{ActionKind, ImposedCategory};
    actions
        .filter(|(_, kind, category)| match kind {
            ActionKind::Imposed => matches!(category, ImposedCategory::NotImposed | ImposedCategory::SnowLow | ImposedCategory::SnowHigh),
            ActionKind::Snow => !matches!(category, ImposedCategory::SnowLow | ImposedCategory::SnowHigh),
            _ => false,
        })
        .map(|(id, kind, _)| {
            let subject = SubjectRef::new(&owner.entity_id, format!("{}[id={id}].category", owner.path), owner.label.clone());
            if kind == ActionKind::Snow {
                return CheckResult::assess(format!("en1995.scope.altitude.{}.{id}", owner.entity_id), "EN 1990", ClauseId::new("EN 1990", "§A1.2.2", "A1.2.2"), subject.clone(), loc("Altitude of the site for a snow load", "Höhenlage des Standorts bei einer Schneelast"))
                    .annex(annex)
                    .explanation(loc(
                        &format!("The snow action '{id}' does not say the altitude of the site; ψ₀, ψ₁ and ψ₂ are taken for a site up to 1000 m. Above it they are larger."),
                        &format!("Die Schneelast '{id}' nennt die Höhenlage des Standorts nicht; ψ₀, ψ₁ und ψ₂ gelten für Orte bis 1000 m. Darüber sind sie größer."),
                    ))
                    .status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
                    .remedy(Remedy::one_of(subject, ["snowLow", "snowHigh"].map(String::from).to_vec(), loc("Select the snow category up to or above 1000 m.", "Schneekategorie bis oder über 1000 m wählen.")))
                    .build();
            }
            CheckResult::assess(format!("en1995.input.category.{}.{id}", owner.entity_id), "EN 1990", ClauseId::new("EN 1990", "§A1.2.2", "A1.2.2"), subject.clone(), loc("Load category of an imposed action", "Nutzungskategorie einer Nutzlast"))
                .annex(annex)
                .explanation(loc(&format!("The imposed action '{id}' has no load category A to H, so ψ₀ = ψ₁ = ψ₂ = 1 is applied."), &format!("Die Nutzlast '{id}' hat keine Kategorie A bis H; daher gilt ψ₀ = ψ₁ = ψ₂ = 1.")))
                .status(semio_s_plugin_norm_compliance::CheckStatus::Warning)
                .remedy(Remedy::one_of(subject, ["a", "b", "c", "d", "e", "f", "g", "h"].map(String::from).to_vec(), loc("Select the load category of the action.", "Nutzungskategorie der Einwirkung wählen.")))
                .build()
        })
        .collect()
}

/// 🪂️ A warning when a support of the member lifts: the document has no anchorage, so the lifting reaction is reported and not verified.
fn lifting_support(annex: AnnexChoice, params: &AnnexParams, m: &TimberMember) -> Option<CheckResult> {
    let reaction = least_reaction_n(m, params);
    let subject = member_subject(m, "actions");
    let lift = -reaction / 1000.0;
    (reaction < -1e-6).then(|| {
        CheckResult::assess(format!("en1995.input.anchorage.{}", m.id), "EN 1990", ClauseId::new("EN 1990", "§6.4.3.1", "6.4.3.1(4)"), subject.clone(), loc("Lifting support reaction", "Abhebende Auflagerkraft"))
            .annex(annex)
            .explanation(loc(
                &format!("A support lifts with R_d = {lift:.2} kN (relieving permanent actions with γ_G,inf). The document has no anchorage, so the anchorage is not verified."),
                &format!("Ein Auflager hebt mit R_d = {} kN ab (günstige ständige Einwirkungen mit γ_G,inf). Das Dokument enthält keine Verankerung; sie ist daher nicht nachgewiesen.", semio_s_plugin_norm_compliance::german_number(format_args!("{lift:.2}"))),
            ))
            .status(semio_s_plugin_norm_compliance::CheckStatus::Warning)
            .remedy(Remedy::advisory(subject, loc(&format!("Anchor the support for at least {lift:.2} kN."), &format!("Auflager für mindestens {} kN verankern.", semio_s_plugin_norm_compliance::german_number(format_args!("{lift:.2}"))))))
            .build()
    })
}

/// ⚖️ The note that names the part of the member weight the permanent actions lack and the combinations add.
fn added_self_weight(annex: AnnexChoice, m: &TimberMember) -> Option<CheckResult> {
    let missing = missing_self_weight(m)?;
    let unit = if m.role == MemberRole::Column { "N" } else { "N/m" };
    Some(
        CheckResult::assess(format!("en1995.input.self-weight.{}", m.id), "EN 1990", ClauseId::new("EN 1990", "§4.1.2", "4.1.2(5)"), member_subject(m, "massKgPerM"), loc("Own weight of the member", "Eigengewicht des Bauteils"))
            .annex(annex)
            .explanation(loc(
                &format!("The permanent actions carry less than the weight of the member; the missing {missing:.1} {unit} are added as a permanent action."),
                &format!("Die ständigen Einwirkungen enthalten weniger als das Bauteilgewicht; die fehlenden {} {unit} werden als ständige Einwirkung ergänzt.", semio_s_plugin_norm_compliance::german_number(format_args!("{missing:.1}"))),
            ))
            .status(semio_s_plugin_norm_compliance::CheckStatus::Info)
            .build(),
    )
}

/// 🪶️ The checks of a member that compare no load effect: the notch rule of the National Annex, the vibration of a floor and the stated frequent deflection.
const WITHOUT_LOAD: [&str; 3] = ["en1995.6.5.2.notch-na.", "en1995.7.3.", "en1995.7.2.wfreq."];

/// ✋️ The checks of a member without a pass from its own weight alone where it has no action; a failure stays.
fn rest_on_actions(m: &TimberMember, checks: Vec<Assessed<TimberMember>>) -> Vec<Assessed<TimberMember>> {
    let bare = unloaded(m);
    checks
        .into_iter()
        .map(|check| {
            let effect = !WITHOUT_LOAD.iter().any(|prefix| check.id.starts_with(prefix));
            check.withheld(bare && effect, NO_ACTION.0, NO_ACTION.1)
        })
        .collect()
}

fn evaluate_member(annex: AnnexChoice, params: &AnnexParams, m: &TimberMember) -> Vec<CheckResult> {
    let (props, material) = semio_s_plugin_norm_compliance::record_ndp_reads(|| properties_for_class(m.strength_class.id()));
    let Some(props) = props else {
        return vec![CheckResult::assess(
            format!("en1995.material.unknown.{}", m.id),
            "EN 1995-1-1",
            ClauseId::new("EN 1995-1-1", "§3", "3.2"),
            member_subject(m, "strengthClass"),
            loc("Strength class", "Festigkeitsklasse"),
        )
        .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
        .explanation(loc(&format!("Unknown strength class '{}'.", m.strength_class.id()), &format!("Unbekannte Festigkeitsklasse '{}'.", m.strength_class.id())))
        .remedy(Remedy::one_of(
            member_subject(m, "strengthClass"),
            strength_class_options().iter().map(|s| s.to_ascii_lowercase()).collect(),
            loc("Select a tabulated strength class (EN 338 / EN 14080).", "Tabellierte Festigkeitsklasse wählen (EN 338 / EN 14080)."),
        ))
        .annex(annex)
        .build()];
    };
    let probe = |candidate: &TimberMember| assess_member(annex, params, candidate, &props, &material).into_iter().map(|a| (a.id, a.utilization)).collect();
    let mut out = finish(m, rest_on_actions(m, assess_member(annex, params, m, &props, &material)), member_subject, &probe);
    out.extend(uncategorised_actions(annex, &member_subject(m, "actions"), m.actions.iter().map(|a| (a.id.as_str(), a.kind, a.category))));
    out.extend(lifting_support(annex, params, m));
    out.extend(added_self_weight(annex, m));
    let service_class_valid = parse_service_class(m.service_class).is_some();
    let can_measure = measurable(m, service_class_valid);
    let combos = if can_measure { enumerate_combos(m, params) } else { Vec::new() };
    discard_ndp_reads();
    let facts = MemberGapFacts {
        service_class_valid,
        ultimate_compression: combos.iter().any(|c| c.kind.ultimate() && c.compression() > 0.0),
        ultimate_bearing: combos.iter().any(|c| c.kind.ultimate() && c.f_c90_ed_n > 0.0),
        self_weight_covered: can_measure && !positive(m.mass_kg_per_m) && !matches!(m.role, MemberRole::Floor | MemberRole::Bridge) && missing_self_weight(m).is_none(),
        superseded_forces: can_measure && m.actions.iter().any(|a| super::load_combinations::superseded_forces(m, a)),
    };
    out.extend(member_gaps(annex, m, facts));
    discard_ndp_reads();
    out
}

/// 🧮️ A formula of a member check in both languages: `text` gets the writer of the numbers and the word between demand and capacity.
fn formula(text: impl Fn(fn(f64) -> String, &str) -> String) -> LocalizedCopy {
    loc(&text(|x| format!("{x:.3}"), "vs"), &text(|x| format!("{x:.3}").replace('.', ","), "gegen"))
}

/// 🏁️ The governing combination of one check with the registry rows its factors and its resistance read.
pub(super) struct Worst {
    pub(super) demand: f64,
    pub(super) capacity: f64,
    pub(super) text: LocalizedCopy,
    pub(super) combo: LoadCombo,
    pub(super) ndps: Vec<&'static str>,
}

/// 🔢️ A number with a fixed count of decimals and a decimal point.
fn fixed(value: f64, decimals: usize) -> String {
    format!("{value:.decimals$}")
}

/// 🔢️ [`fixed`] with a decimal comma.
fn fixed_de(value: f64, decimals: usize) -> String {
    fixed(value, decimals).replace('.', ",")
}

fn scaled(c: &LoadCombo, profile: &Profile, s: f64) -> LoadCombo {
    LoadCombo { m_ed_nm: c.m_ed_nm * profile.moment(s), v_ed_n: c.v_ed_n * profile.shear(s), ..c.clone() }
}

fn along_member(m: &TimberMember, check: Assessed<TimberMember>, w: &Worst, kind: QuantityKind, f: &dyn Fn(&LoadCombo) -> (f64, f64, LocalizedCopy)) -> Assessed<TimberMember> {
    match Profile::of_combo(m, &w.combo) {
        Some(profile) => check.along(profile.peaks(), kind, |s| {
            let (demand, capacity, _) = f(&scaled(&w.combo, &profile, s));
            (demand, capacity)
        }),
        None => check,
    }
}

fn along_deflection(m: &TimberMember, check: Assessed<TimberMember>, limit: f64, f: impl Fn(f64) -> f64) -> Assessed<TimberMember> {
    match Profile::of(m, 1.0, 0.0) {
        Some(profile) => check.along(profile.peaks(), QuantityKind::Length, |s| (f(s), limit)),
        None => check,
    }
}

/// 🏁️ The combination with the largest ratio of demand to capacity, each combination with the k_mod and γ_M of its own duration and situation.
pub(super) fn worst(combos: &[&LoadCombo], f: &dyn Fn(&LoadCombo) -> (f64, f64, LocalizedCopy)) -> Option<Worst> {
    combos
        .iter()
        .map(|c| {
            let ((demand, capacity, text), read) = semio_s_plugin_norm_compliance::record_ndp_reads(|| f(*c));
            Worst { demand, capacity: capacity.max(1e-9), text: loc(&format!("{} [{}]", text.en, c.name.en), &format!("{} [{}]", text.de, c.name.de)), combo: (*c).clone(), ndps: [c.ndps.clone(), read].concat() }
        })
        .max_by(|a, b| (a.demand / a.capacity).total_cmp(&(b.demand / b.capacity)))
}

pub(super) const NOTCH_DISTANCE: (&str, &str) = (
    "the distance x of the notch from the support is zero, which gives the largest k_v; the zero may be forgotten",
    "der Abstand x der Ausklinkung vom Auflager ist null, was den größten Beiwert k_v ergibt; die Null kann vergessen sein",
);

/// 💧️ The damping ratio that stands in for a missing one.
pub(super) fn assumed_damping(zeta: f64) -> (String, String) {
    (format!("ζ = {zeta} (unverified)"), format!("ζ = {} (ungeprüft)", decimal_comma(zeta)))
}

fn assess_member(annex: AnnexChoice, params: &AnnexParams, m: &TimberMember, props: &TimberProperties, material: &[&'static str]) -> Vec<Assessed<TimberMember>> {
    let Some(sc) = parse_service_class(m.service_class).filter(|_| measurable(m, true)) else {
        return Vec::new();
    };
    let combos = enumerate_combos(m, params);
    let bridge = m.role == MemberRole::Bridge;
    let mut out = if bridge { assess_bridge_member(annex, params, m, sc, props, material, &combos) } else { Vec::new() };
    let uls: Vec<&LoadCombo> = combos.iter().filter(|c| c.kind.ultimate()).collect();
    if uls.is_empty() {
        return out;
    }
    let head = |kind: &str, clause: &str, leaf: &str, en: &str, de: &str| Head {
        id: format!("en1995.{clause}.{kind}.{}", m.id),
        part: "EN 1995-1-1",
        clause: ClauseId::new("EN 1995-1-1", &format!("§{clause}"), clause),
        subject: member_subject(m, leaf),
        title: loc(en, de),
        annex,
    };
    let row = strength_row(m.strength_class.id());
    let hardwood = row.map(|r| r.hardwood).unwrap_or(false);
    let gamma = |c: &LoadCombo| params.gamma_m_in(props.product, c.kind);
    let a = area_m2(m);
    let wsec = w_m3(m);
    let (h_mm, b_mm) = (m.h_m * 1000.0, m.b_m * 1000.0);
    let ((kh_b, kh_t), size_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (size_factor_kh(props.product, props.rho_k, h_mm, default_size_exponent(props.product)), if props.product == TimberProduct::Lvl { lvl_length_factor(member_length_m(m) * 1000.0, default_size_exponent(props.product)) } else { size_factor_kh(props.product, props.rho_k, h_mm.max(b_mm), 0.0) }));
    let m_crit = effective_m_crit_nm(m, props);
    let kcrit = kcrit_factor(lambda_rel_m(wsec, props.f_m_k, m_crit));
    let position_open = load_position_matters(m, props);
    let unrestrained = m.lateral_restraint_spacing_m <= 0.0;
    let (free_en, free_de) = (format!("no lateral restraint, l_ef = span = {:.2} m", m.span_m), format!("keine seitliche Halterung, l_ef = Stützweite = {} m", decimal_comma(m.span_m)));
    let km = 0.7;
    let (iy, iz) = ((i_m4(m) / a.max(1e-12)).sqrt(), (m.h_m * m.b_m.powi(3) / 12.0 / a.max(1e-12)).sqrt());
    let beta_c = if props.product == TimberProduct::Solid { 0.2 } else { 0.1 };
    let rel_y = lambda_rel_compression(m.buckling_length_y_m / iy.max(1e-12), props.f_c_0_k, props.e_0_05);
    let rel_z = lambda_rel_compression(m.buckling_length_z_m / iz.max(1e-12), props.f_c_0_k, props.e_0_05);
    let (kc_y, kc_z) = (kc_factor(rel_y, beta_c), kc_factor(rel_z, beta_c));
    let mpa = |x: f64| x / 1e6;

    let bending = |c: &LoadCombo| {
        let fm = k_mod(sc, c.duration) * kh_b * kcrit * props.f_m_k / gamma(c);
        let s = c.m_ed_nm.abs() / wsec;
        (s, fm, formula(|n, vs| format!("σ_m,d={} MPa {vs} k_crit·f_m,d={} MPa (k_h={}; k_crit={})", n(mpa(s)), n(mpa(fm)), n(kh_b), n(kcrit))))
    };
    if let Some(w) = worst(&uls, &bending).filter(|_| !bridge) {
        let check = assessed(head("bending", "6.1.6", "actions", "Bending stress", "Biegespannung"), Quantity::new(QuantityKind::Stress, w.demand), Quantity::new(QuantityKind::Stress, w.capacity), w.text.clone(), BENDING_LEVERS).assuming(unrestrained, &free_en, &free_de).withheld(position_open, LOAD_POSITION.0, LOAD_POSITION.1);
        out.push(along_member(m, check.citing(material).citing(&size_reads).citing(&w.ndps), &w, QuantityKind::Stress, &bending));
    }

    let (kcr, crack_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| params.k_cr(props.product, props.f_v_k));
    let h_ef = (m.h_m - m.notch_depth_m).max(1e-6);
    let alpha_n = h_ef / m.h_m;
    let kv = notch_kv(h_mm, alpha_n, m.notch_distance_m * 1000.0, 0.0, if props.product == TimberProduct::Glulam { 6.5 } else if props.product == TimberProduct::Lvl { 4.5 } else { 5.0 }, m.notch_depth_m > 0.0);
    let shear = |c: &LoadCombo| {
        let tau = 1.5 * c.v_ed_n.abs() / (kcr * m.b_m * h_ef);
        let fv = kv * k_mod(sc, c.duration) * props.f_v_k / gamma(c);
        (tau, fv, formula(|n, vs| format!("τ_d={} MPa {vs} k_v·f_v,d={} MPa (k_cr={}; k_v={}; h_ef={:.0} mm)", n(mpa(tau)), n(mpa(fv)), n(kcr), n(kv), h_ef * 1000.0)))
    };
    if let Some(w) = worst(&uls, &shear) {
        let check = assessed(head("shear", "6.1.7", "actions", "Shear stress", "Schubspannung"), Quantity::new(QuantityKind::Stress, w.demand), Quantity::new(QuantityKind::Stress, w.capacity), w.text.clone(), SECTION_LEVERS).withheld(m.notch_depth_m > 0.0 && !positive(m.notch_distance_m), NOTCH_DISTANCE.0, NOTCH_DISTANCE.1);
        out.push(along_member(m, check.citing(material).citing(&crack_reads).citing(&w.ndps), &w, QuantityKind::Stress, &shear));
    }

    if uls.iter().any(|c| c.tension() > 0.0) {
        let tension = |c: &LoadCombo| {
            let ft = k_mod(sc, c.duration) * kh_t * props.f_t_0_k / gamma(c);
            let fm = k_mod(sc, c.duration) * kh_b * props.f_m_k / gamma(c);
            let (st, sm) = (c.tension() / a, c.m_ed_nm.abs() / wsec);
            (st / ft + sm / fm, 1.0, formula(|n, _| format!("σ_t/f_t,0,d + σ_m/f_m,d = {}/{} + {}/{} (6.17)", n(mpa(st)), n(mpa(ft)), n(mpa(sm)), n(mpa(fm)))))
        };
        if let Some(w) = worst(&uls, &tension) {
            let check = assessed(head("tension", "6.2.3", "actions", "Tension and bending", "Zug und Biegung"), Quantity::new(QuantityKind::Dimensionless, w.demand), Quantity::new(QuantityKind::Dimensionless, 1.0), w.text.clone(), WIDTH_LEVERS);
            out.push(along_member(m, check.citing(material).citing(&size_reads).citing(&w.ndps), &w, QuantityKind::Dimensionless, &tension));
        }
    }

    if braced(m) && uls.iter().any(|c| c.compression() > 0.0) {
        if let Some(w) = worst(&uls, &|c| {
            let fc = k_mod(sc, c.duration) * props.f_c_0_k / gamma(c);
            let sc_d = c.compression() / a;
            let kc = kc_y.min(kc_z);
            (sc_d, kc * fc, formula(|n, vs| format!("σ_c,0,d={} MPa {vs} k_c·f_c,0,d={} MPa (k_c,y={}; k_c,z={})", n(mpa(sc_d)), n(mpa(kc * fc)), n(kc_y), n(kc_z))))
        }) {
            out.push(assessed(head("compression", "6.3.2", "actions", "Compression with buckling", "Druck mit Knicken"), Quantity::new(QuantityKind::Stress, w.demand), Quantity::new(QuantityKind::Stress, w.capacity), w.text.clone(), SECTION_LEVERS).citing(material).citing(&w.ndps));
        }
        let combined = |c: &LoadCombo| {
            let km_d = k_mod(sc, c.duration) / gamma(c);
            let (fc, fm) = (km_d * props.f_c_0_k, km_d * kh_b * props.f_m_k);
            let (s_c, s_m) = (c.compression() / a, c.m_ed_nm.abs() / wsec);
            let u = if rel_y <= 0.3 && rel_z <= 0.3 { (s_c / fc).powi(2) + s_m / fm } else { (s_c / (kc_y * fc) + s_m / fm).max(s_c / (kc_z * fc) + km * s_m / fm) };
            let u_ltb = (s_m / (kcrit * fm)).powi(2) + s_c / (kc_z * fc);
            let u = u.max(u_ltb);
            (u, 1.0, formula(|n, _| format!("max(6.23; 6.24; 6.35) = {} (k_c,y={}; k_c,z={}; k_crit={})", n(u), n(kc_y), n(kc_z), n(kcrit))))
        };
        if let Some(w) = worst(&uls, &combined) {
            let check = assessed(head("combined", "6.3.2.c", "actions", "Combined compression and bending", "Kombinierter Druck und Biegung"), Quantity::new(QuantityKind::Dimensionless, w.demand), Quantity::new(QuantityKind::Dimensionless, 1.0), w.text.clone(), SECTION_LEVERS).assuming(unrestrained, &free_en, &free_de).withheld(position_open, LOAD_POSITION.0, LOAD_POSITION.1);
            out.push(along_member(m, check.citing(material).citing(&size_reads).citing(&w.ndps), &w, QuantityKind::Dimensionless, &combined));
        }
    }

    if uls.iter().any(|c| c.f_c90_ed_n > 0.0) && positive(m.bearing_length_m) {
        let l = m.bearing_length_m * 1000.0;
        let overhang = ((m.support_length_m - m.bearing_length_m).max(0.0)) * 1000.0;
        let clear = (m.span_m * 1000.0 - l).max(0.0);
        let lef = bearing_length_ef(l, overhang, clear, clear);
        let kc90 = k_c90_factor(props.product, hardwood, false, l, clear, h_mm);
        if let Some(w) = worst(&uls, &|c| {
            let f90 = kc90 * k_mod(sc, c.duration) * props.f_c_90_k / gamma(c);
            let s90 = c.f_c90_ed_n / (m.b_m * lef / 1000.0);
            (s90, f90, formula(|n, vs| format!("σ_c,90,d={} MPa {vs} k_c,90·f_c,90,d={} MPa (l_ef={lef:.0} mm; k_c,90={})", n(mpa(s90)), n(mpa(f90)), n(kc90))))
        }) {
            out.push(assessed(head("c90", "6.1.5", "bearingLengthM", "Compression perpendicular", "Druck quer zur Faser"), Quantity::new(QuantityKind::Stress, w.demand), Quantity::new(QuantityKind::Stress, w.capacity), w.text.clone(), BEARING_LEVERS).assuming(!positive(m.support_length_m), "no part of the member beyond the support", "kein Überstand des Bauteils über das Auflager").citing(material).citing(&w.ndps));
        }
    }

    if annex == AnnexChoice::De && m.notch_depth_m > 0.0 {
        let ((depth, distance), notch_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (notch_na_min_ratio(), notch_na_max_distance_ratio()));
        out.push(assessed(
            head("notch-na", "6.5.2", "notchDepthM", "Notch depth (NA-DE)", "Ausklinkungstiefe (NA-DE)"),
            Quantity::new(QuantityKind::Dimensionless, depth),
            Quantity::new(QuantityKind::Dimensionless, alpha_n),
            loc(&format!("h_ef/h={alpha_n:.2} ≥ {depth} required; x/h={:.2} ≤ {distance} recommended.", m.notch_distance_m / m.h_m), &format!("h_ef/h={} ≥ {} erforderlich; x/h={} ≤ {} empfohlen.", semio_s_plugin_norm_compliance::german_number(format_args!("{alpha_n:.2}")), decimal_comma(depth), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", m.notch_distance_m / m.h_m)), decimal_comma(distance))),
            DEPTH_LEVERS,
        )
        .citing(&notch_reads));
    }

    if m.fire_duration_s > 0.0 {
        out.push(assess_fire(annex, params, m, props, material, governing_uls(&combos)));
        out.extend(assess_fire_axial(annex, params, m, props, material, &combos));
    }
    if bridge {
        return out;
    }

    let leff = if m.support == SupportType::Cantilever { 2.0 * m.span_m } else { m.span_m };
    let (inst_divisor, inst_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| params.w_inst_limit_divisor());
    let (fin_divisor, fin_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| params.w_fin_limit_divisor());
    let (kdef, creep_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| k_def(sc, props.product));
    let (lim_inst, lim_fin) = (leff / inst_divisor, leff / fin_divisor);
    let characteristic = characteristic_deflections(m, props, &combos, kdef);
    let (qg, fg) = permanent_loads(m);
    if let Some(w) = characteristic.iter().max_by(|a, b| a.w_q.abs().total_cmp(&b.w_q.abs())) {
        let (w_q, sls) = (w.w_q.abs(), &w.combo);
        let (q, f) = sls.deflecting(m.support);
        let text = |vs: &str, name: &str, n: fn(f64, usize) -> String| format!("w_inst,Q={} mm {vs} L/{inst_divisor:.0}={} mm [{name}].", n(w_q * 1000.0, 1), n(lim_inst * 1000.0, 1));
        let check = assessed(head("winst", "7.2", "actions", "Instantaneous deflection (variable part)", "Sofortverformung (veränderlicher Anteil)"), Quantity::length_m(w_q), Quantity::length_m(lim_inst), loc(&text("vs", &sls.name.en, fixed), &text("gegen", &sls.name.de, fixed_de)), DEPTH_LEVERS);
        out.push(along_deflection(m, check.citing(material).citing(&inst_reads).citing(&sls.ndps), lim_inst, |s| (deflection_at(m, props, q, f, s) - deflection_at(m, props, qg, fg, s)).abs()));
    }
    if let Some(w) = characteristic.iter().max_by(|a, b| a.w_fin.abs().total_cmp(&b.w_fin.abs())) {
        let (w_fin, sls) = (w.w_fin.abs(), &w.combo);
        let ((q, f), (q_slow, f_slow)) = (sls.deflecting(m.support), sls.creep.deflecting(m.support));
        let text = |vs: &str, name: &str, n: fn(f64, usize) -> String| format!("w_fin=w_inst+k_def·w(G+Σψ₂Q)={} mm (k_def={}) {vs} L/{fin_divisor:.0}={} mm [{name}].", n(w_fin * 1000.0, 1), n(kdef, 2), n(lim_fin * 1000.0, 1));
        let check = assessed(head("wfin", "7.2", "actions", "Final deflection", "Endverformung"), Quantity::length_m(w_fin), Quantity::length_m(lim_fin), loc(&text("vs", &sls.name.en, fixed), &text("gegen", &sls.name.de, fixed_de)), DEPTH_LEVERS);
        out.push(along_deflection(m, check.citing(material).citing(&fin_reads).citing(&creep_reads).citing(&sls.ndps).citing(&sls.creep.ndps), lim_fin, |s| (deflection_at(m, props, q, f, s) + kdef * deflection_at(m, props, q_slow, f_slow, s)).abs()));
    }

    let frequent = combos.iter().filter(|c| c.kind == ComboKind::SlsFrequent && m.span_m > 0.0 && (c.q_ed_line != 0.0 || c.f_ed_point != 0.0)).map(|c| (c.deflecting(m.support), c)).map(|((q, f), c)| (deflection_m(m, props, q, f).abs(), c)).max_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((w_freq, freq)) = frequent {
        let text = |name: &str, n: fn(f64, usize) -> String, reason: &str| format!("w_freq (ψ₁)={} mm [{name}]; {reason}.", n(w_freq * 1000.0, 1));
        out.push(stated(head("wfreq", "7.2", "actions", "Frequent deflection", "Häufige Durchbiegung"), Quantity::length_m(w_freq), loc(&text(&freq.name.en, fixed, "7.2 gives no limit for this combination"), &text(&freq.name.de, fixed_de, "7.2 nennt für diese Kombination keine Grenze"))).citing(material).citing(&freq.ndps));
    }

    if m.role == MemberRole::Floor {
        out.extend(assess_floor(annex, m, props, material));
    }
    out
}

fn assess_floor(annex: AnnexChoice, m: &TimberMember, props: &TimberProperties, material: &[&'static str]) -> Vec<Assessed<TimberMember>> {
    let l = m.span_m.max(1e-6);
    let strip = if m.mass_kg_per_m > 0.0 && m.mass_kg_per_m2 > 0.0 { m.mass_kg_per_m / m.mass_kg_per_m2 } else { m.b_m.max(0.05) };
    let ei_l = props.e_0_mean * i_m4(m) / strip;
    let ei_b = props.e_0_mean * 0.022_f64.powi(3) / 12.0;
    let mass = if m.mass_kg_per_m2 > 0.0 { m.mass_kg_per_m2 } else { (if m.mass_kg_per_m > 0.0 { m.mass_kg_per_m } else { props.rho_k * area_m2(m) }) / strip };
    let f1 = floor_f1(l, ei_l, mass);
    let w_unit = unit_point_deflection(1000.0, l, l, ei_l, ei_b);
    let (f1_lim, f1_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| semio_s_plugin_norm_compliance::ndp_number("ndp.en1995.floor.f1-limit", annex));
    let (a_lim, a_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| semio_s_plugin_norm_compliance::ndp_number("ndp.en1995.floor.a-limit", annex));
    let ((base, damping), velocity_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (velocity_base(annex), floor_damping()));
    let zeta = if m.damping_xi > 0.0 { m.damping_xi } else { damping };
    let head = |kind: &str, leaf: &str, en: &str, de_t: &str| Head {
        id: format!("en1995.7.3.{kind}.{}", m.id),
        part: "EN 1995-1-1",
        clause: ClauseId::new("EN 1995-1-1", "§7.3", "7.3"),
        subject: member_subject(m, leaf),
        title: loc(en, de_t),
        annex,
    };
    let note = format!("(EI)_ℓ={ei_l:.0} N·m²/m from strip {strip:.2} m, (EI)_b={ei_b:.0} N·m²/m for an assumed 22 mm deck, m={mass:.0} kg/m², square panel.");
    let note_de = format!("(EI)_ℓ={ei_l:.0} N·m²/m aus Streifen {} m, (EI)_b={ei_b:.0} N·m²/m für eine angenommene Beplankung von 22 mm, m={mass:.0} kg/m², quadratisches Feld.", semio_s_plugin_norm_compliance::german_number(format_args!("{strip:.2}")));
    let (deck_en, deck_de) = ("the deck of 22 mm and the floor width equal to the span are own assumptions without a source; a member has no field for them", "die Beplankung von 22 mm und die Deckenbreite gleich der Stützweite sind eigene Annahmen ohne Quelle; ein Bauteil hat dafür kein Feld");
    let enter_floor = || loc("Enter the floor under “Timber floors” with its width and its stiffness across the span.", "Die Decke unter „Holzdecken“ mit Breite und Biegesteifigkeit quer zur Spannrichtung eingeben.");
    let (zeta_en, zeta_de) = assumed_damping(zeta);
    let (from, from_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| semio_s_plugin_norm_compliance::ndp_number("ndp.en1995.floor.f1-limit", AnnexChoice::En));
    let slow = if f1 < from { loc(&format!(" Below {from:.0} Hz the velocity response is not checked here; the floor needs a special investigation (7.3.3)."), &format!(" Unter {from:.0} Hz wird die Geschwindigkeitsantwort hier nicht nachgewiesen; die Decke braucht eine besondere Untersuchung (7.3.3).")) } else { loc("", "") };
    let mut out = vec![
        assessed(
            head("f1", "spanM", "Floor fundamental frequency", "Eigenfrequenz Decke"),
            Quantity::new(QuantityKind::Dimensionless, f1_lim),
            Quantity::new(QuantityKind::Dimensionless, f1.max(1e-9)),
            loc(&format!("f₁={f1:.2} Hz vs {f1_lim:.0} Hz; {note}{}", slow.en), &format!("f₁={} Hz gegen {f1_lim:.0} Hz; {note_de}{}", semio_s_plugin_norm_compliance::german_number(format_args!("{f1:.2}")), slow.de)),
            DEPTH_LEVERS,
        )
        .citing(material)
        .citing(&f1_reads),
        assessed(
            head("stiffness", "spanM", "Floor unit-load stiffness", "Deckensteifigkeit unter 1 kN"),
            Quantity::length_m(w_unit / 1000.0),
            Quantity::length_m(a_lim / 1000.0),
            loc(&format!("w(1 kN)={w_unit:.2} mm vs a={a_lim:.1} mm/kN (7.3.3); {note}"), &format!("w(1 kN)={} mm gegen a={} mm/kN (7.3.3); {note_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{w_unit:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{a_lim:.1}")))),
            DEPTH_LEVERS,
        )
        .open(deck_en, deck_de, "role", enter_floor())
        .citing(material)
        .citing(&a_reads),
    ];
    if f1 >= from {
        let (v, n40) = velocity_response(f1, l, l, mass, ei_l, ei_b);
        let lim = base.powf(f1 * zeta - 1.0);
        out.push(assessed(
            head("velocity", "massKgPerM2", "Floor unit-impulse velocity", "Einheitsimpuls-Geschwindigkeit Decke"),
            Quantity::new(QuantityKind::Dimensionless, v * 1e3),
            Quantity::new(QuantityKind::Dimensionless, lim * 1e3),
            loc(&format!("v={v:.5} m/(N·s²) (n₄₀={n40:.2}) vs b^(f₁ζ−1)={lim:.5} (b={base}, ζ={zeta:.3}); {note}"), &format!("v={} m/(N·s²) (n₄₀={}) gegen b^(f₁ζ−1)={} (b={}, ζ={}); {note_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{v:.5}")), semio_s_plugin_norm_compliance::german_number(format_args!("{n40:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{lim:.5}")), decimal_comma(base), semio_s_plugin_norm_compliance::german_number(format_args!("{zeta:.3}")))),
            MASS_LEVERS,
        )
        .assuming(m.damping_xi <= 0.0, &zeta_en, &zeta_de)
        .open(deck_en, deck_de, "role", enter_floor())
        .citing(&velocity_reads)
        .citing(material)
        .citing(&from_reads));
    }
    out
}

fn assess_fire(annex: AnnexChoice, params: &AnnexParams, m: &TimberMember, props: &TimberProperties, material: &[&'static str], uls: Option<&LoadCombo>) -> Assessed<TimberMember> {
    let m_ed = uls.map_or(0.0, |u| u.m_ed_nm.abs());
    let t_min = m.fire_duration_s / 60.0;
    let ((beta_n, k_fi), fire_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (params.beta_n(props.product), params.k_fi(props.product)));
    let deff = d_ef_mm(beta_n * 1e3 * 60.0 * t_min, t_min) / 1000.0;
    let (b_fi, h_fi) = residual_bh(m.b_m, m.h_m, deff);
    let w_fi = b_fi * h_fi.powi(2) / 6.0;
    let k_mod_fi = params.k_mod_fi();
    let gamma_m_fi = params.gamma_m_fi();
    let m_rd_fi = k_mod_fi * k_fi * props.f_m_k / gamma_m_fi * w_fi;
    let kcrit_fi = if w_fi > 0.0 { k_crit(lambda_rel_m(w_fi, props.f_m_k, m_crit_nm(b_fi, h_fi, possible_length_m(m), props))) } else { 1.0 };
    assessed(
        Head {
            id: format!("en1995.1-2.4.fire.{}", m.id),
            part: "EN 1995-1-2",
            clause: ClauseId::new("EN 1995-1-2", "§4.2", "4.2"),
            subject: member_subject(m, "hM"),
            title: loc("Fire residual bending", "Brand Restbiegetragfähigkeit"),
            annex,
        },
        Quantity::new(QuantityKind::Moment, m_ed),
        Quantity::new(QuantityKind::Moment, m_rd_fi.max(1e-9)),
        loc(
            &format!("d_ef={:.1} mm (β_n, k₀), k_fi={:.2}, k_mod,fi={:.2}, γ_M,fi={:.2}; M_Ed={:.1} kNm vs M_Rd,fi={:.1} kNm.", deff * 1000.0, k_fi, k_mod_fi, gamma_m_fi, m_ed / 1000.0, m_rd_fi / 1000.0),
            &format!("d_ef={} mm (β_n, k₀), k_fi={}, k_mod,fi={}, γ_M,fi={}; M_Ed={} kNm gegen M_Rd,fi={} kNm.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", deff * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", k_fi)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", k_mod_fi)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", gamma_m_fi)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_ed / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_rd_fi / 1000.0))),
        ),
        SECTION_LEVERS,
    )
    .assuming(true, "charring on all four sides and the full moment of the ultimate limit state", "Abbrand auf allen vier Seiten und das volle Moment des Grenzzustands der Tragfähigkeit")
    .withheld(
        kcrit_fi < 1.0,
        &format!("lateral buckling of the residual section is not verified, k_crit = {kcrit_fi:.2} would apply"),
        &format!("das Kippen des Restquerschnitts ist nicht nachgewiesen, es gälte k_crit = {}", decimal_comma((kcrit_fi * 100.0).round() / 100.0)),
    )
    .citing(material)
    .citing(&fire_reads)
    .citing(&uls.map(|u| u.ndps.clone()).unwrap_or_default())
    .timed(|s| {
        let t = s * t_min;
        let d = d_ef_mm(beta_n * 1e3 * 60.0 * t, t) / 1000.0;
        let (b, h) = residual_bh(m.b_m, m.h_m, d);
        (m_ed, k_mod_fi * k_fi * props.f_m_k / gamma_m_fi * b * h * h / 6.0, d)
    })
}

/// 🔥️ The normal force with bending on the residual cross-section (EN 1995-1-2 4.2.2, 4.3.2 with 6.2.3 and 6.3.2 of EN 1995-1-1), every ultimate combination on its own; `None` without a normal force. The slenderness is that of the residual section, `k_mod,fi = γ_M,fi = 1`.
fn assess_fire_axial(annex: AnnexChoice, params: &AnnexParams, m: &TimberMember, props: &TimberProperties, material: &[&'static str], combos: &[LoadCombo]) -> Option<Assessed<TimberMember>> {
    let uls: Vec<&LoadCombo> = combos.iter().filter(|c| c.kind == ComboKind::Uls && c.compression() + c.tension() > 0.0).collect();
    if !braced(m) && uls.iter().any(|c| c.compression() > 0.0) {
        return None;
    }
    let t_min = m.fire_duration_s / 60.0;
    let ((beta_n, k_fi), fire_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (params.beta_n(props.product), params.k_fi(props.product)));
    let deff = d_ef_mm(beta_n * 1e3 * 60.0 * t_min, t_min) / 1000.0;
    let (b, h) = residual_bh(m.b_m, m.h_m, deff);
    let (area, modulus) = ((b * h).max(1e-9), (b * h * h / 6.0).max(1e-9));
    let beta_c = if props.product == TimberProduct::Solid { 0.2 } else { 0.1 };
    let k_c = |length: f64, depth: f64| kc_factor(lambda_rel_compression(length * 12.0_f64.sqrt() / depth.max(1e-6), props.f_c_0_k, props.e_0_05), beta_c);
    let (kc_y, kc_z) = (k_c(m.buckling_length_y_m, h), k_c(m.buckling_length_z_m, b));
    let (fc, ft, fm) = (k_fi * props.f_c_0_k, k_fi * props.f_t_0_k, k_fi * props.f_m_k);
    let w = worst(&uls, &|c| {
        let (s_c, s_t, s_m) = (c.compression() / area, c.tension() / area, c.m_ed_nm.abs() / modulus);
        let pressed = (s_c / (kc_y * fc) + s_m / fm).max(s_c / (kc_z * fc) + 0.7 * s_m / fm);
        let u = pressed.max(s_t / ft + s_m / fm);
        (u, 1.0, formula(|n, _| format!("b_fi×h_fi={:.0}×{:.0} mm; k_c,y={}; k_c,z={}: {}", b * 1000.0, h * 1000.0, n(kc_y), n(kc_z), n(u))))
    })?;
    let head = Head {
        id: format!("en1995.1-2.4.fire-axial.{}", m.id),
        part: "EN 1995-1-2",
        clause: ClauseId::new("EN 1995-1-2", "§4.3.2", "4.3.2"),
        subject: member_subject(m, "hM"),
        title: loc("Fire residual normal force with bending", "Brand Restquerschnitt Normalkraft mit Biegung"),
        annex,
    };
    Some(assessed(head, Quantity::new(QuantityKind::Dimensionless, w.demand), Quantity::new(QuantityKind::Dimensionless, 1.0), w.text.clone(), SECTION_LEVERS).citing(material).citing(&fire_reads).citing(&w.ndps))
}

/// 📚️ The demo document with a design case for every catalogue entry: the compliant beam plus [`catalogue_demo_cases`].
pub fn catalogue_demo_document() -> En1995Snapshot {
    En1995Snapshot { cases: catalogue_demo_cases(), ..En1995Snapshot::compliant_building_beam() }
}

/// 🔩️ The compliant beam with a second connection, a double-shear steel-to-timber dowel connection with a centre steel plate (EN 1995-1-1 8.2.3, catalogue entry T-73), next to the single-shear timber-to-timber bolt group of EN 1995-1-1 8.2.2 (T-71, T-72), so that both Johansen clauses run in one document.
pub fn steel_connection_demo_document() -> En1995Snapshot {
    let mut d = En1995Snapshot::compliant_building_beam();
    let mut steel = d.connections[0].clone();
    steel.id = "conn-C3".into();
    steel.label_en = "Dowel group with centre steel plate".into();
    steel.label_de = "Stabdübelgruppe mit mittlerem Stahlblech".into();
    steel.fastener_type = semio_s_artifact_norm_en1995_model::FastenerType::Dowel;
    steel.steel_plate = true;
    steel.steel_plate_thickness_m = 0.008;
    steel.shear_planes = 2;
    steel.t1_m = 0.08;
    d.connections.push(steel);
    d
}

/// 🧱️ The compliant beam with one row of every typed entity collection (two tapers, a notch and a hole, a fastener pattern, a CLT panel, a floor, a wall diaphragm, a truss, a bracing and a stress-laminated deck), all standing on the beam `beam-B1` and the connection `conn-C1`; the fixture of the entity checks, the live-unit laws and the scene.
pub fn entity_demo_document() -> En1995Snapshot {
    let mut d = En1995Snapshot::compliant_building_beam();
    let (member, connection) = ("beam-B1".to_string(), "conn-C1".to_string());
    d.tapers.push(Taper { id: "taper-1".into(), member_id: member.clone(), kind: TaperKind::DoubleTapered, taper_angle_rad: 0.1, apex_depth_m: 0.8, inner_radius_m: 15.0, lamella_thickness_m: 0.033, apex_angle_rad: 0.1, tension_side: TensionSide::Tension, rods: 0, rod_resistance_n: 0.0 });
    d.tapers.push(Taper { id: "taper-2".into(), member_id: member.clone(), kind: TaperKind::SingleTapered, taper_angle_rad: 0.08, apex_depth_m: 0.0, inner_radius_m: 0.0, lamella_thickness_m: 0.0, apex_angle_rad: 0.0, tension_side: TensionSide::Compression, rods: 0, rod_resistance_n: 0.0 });
    d.cutouts.push(Cutout { id: "cutout-1".into(), member_id: member.clone(), kind: CutoutKind::Notch, face: CutoutFace::Bottom, distance_m: 0.0, length_m: 0.15, depth_m: 0.06, centre_height_m: 0.0, slope: 0.0, rods: 0, rod_resistance_n: 0.0 });
    d.cutouts.push(Cutout { id: "cutout-2".into(), member_id: member.clone(), kind: CutoutKind::Hole, face: CutoutFace::Bottom, distance_m: 1.0, length_m: 0.05, depth_m: 0.0, centre_height_m: 0.2, slope: 0.0, rods: 0, rod_resistance_n: 0.0 });
    d.fasteners.push(Fastener { id: "fastener-1".into(), connection_id: connection, member_id: member.clone(), columns: 4, lines: 2, spacing_parallel_m: 0.08, spacing_perpendicular_m: 0.04, end_distance_m: 0.1, edge_distance_m: 0.04, offset_x_m: 0.1, offset_y_m: 0.05, load_angle_rad: 0.0, positions: Vec::new() });
    d.panels.push(Panel { id: "panel-1".into(), strength_class: semio_s_artifact_norm_en1995_model::StrengthClass::C24, service_class: 1, load_duration: semio_s_artifact_norm_en1995_model::LoadDurationClass::Medium, layers: (1..=5).map(|k| PanelLayer { id: format!("layer-{k}"), thickness_m: 0.04, orientation: if k % 2 == 1 { LayerOrientation::Longitudinal } else { LayerOrientation::Transverse }, grade: "C24".into() }).collect(), span_m: 4.0, width_m: 1.0, load_pa: 5000.0, fire_duration_s: 3600.0 });
    d.diaphragms.push(Diaphragm { id: "diaphragm-1".into(), kind: DiaphragmKind::Wall, method: DiaphragmMethod::MethodA, panel_width_m: 1.2, wall_height_m: 2.4, fastener_spacing_m: 0.075, panels: 2, fastener_capacity_n: 3000.0, shear_ed_n: 3000.0, hold_down_n: 20000.0, diaphragm_force_n: 15000.0, diaphragm_length_m: 12.0, shear_resistance_n_per_m: 3000.0 });
    d.trusses.push(Truss { id: "truss-1".into(), kind: TrussKind::Warren, product: BracingProduct::Solid, span_m: 12.0, height_m: 1.5, bays: 6, chord_width_m: 0.1, chord_depth_m: 0.2, web_width_m: 0.08, web_depth_m: 0.12, chord_force_n: 20000.0, restraint_length_m: 6.0, bracing_capacity_n_per_m: 1500.0 });
    d.bracings.push(Bracing { id: "bracing-1".into(), kind: BracingKind::PlanBracing, member_id: member.clone(), stabilised_count: 4, spacing_m: 0.8, length_m: 6.0, brace_width_m: 0.06, brace_depth_m: 0.12, compression_force_n: 20000.0, resistance_n: 2000.0, stiffness_n_per_m: 500000.0 });
    d.decks.push(Deck { id: "deck-1".into(), lamination_product: LaminationProduct::Solid, bar_product: PrestressBarProduct::ThreadedBar, span_m: 8.0, deck_width_m: 4.0, deck_depth_m: 0.25, lamination_width_m: 0.05, bar_spacing_m: 0.8, bar_diameter_m: 0.032, plate_side_m: 0.3, initial_prestress_pa: 1.0e6, loss_relaxation: 0.15, loss_creep: 0.25, loss_moisture: 0.1, bar_resistance_pa: 700.0e6, shear_stress_pa: 0.1e6, compression_perpendicular_pa: 1.54e6, wheel_load_n: 100_000.0, wheel_contact_m: 0.4 });
    d.floors.push(Floor { id: "floor-1".into(), member_id: member, span_m: 4.0, width_m: 5.0, joist_spacing_m: 0.625, ei_l_n_m2_per_m: 1.0e6, ei_b_n_m2_per_m: 2.0e5, mass_kg_per_m2: 150.0, damping_ratio: 0.02, permanent_load_pa: 1000.0, imposed_load_pa: 2000.0, psi_2: 0.3 });
    d
}

//! 🪨️ EN 1997 layer lookup, required-width search, design-situation labels and the duplicate-id and governing-situation checks.

use super::*;
use semio_s_artifact_norm_en1997_model::{ApproachChoice, SituationChoice};

pub fn layer_at(layers: &[SoilLayer], depth: f64) -> Option<&SoilLayer> {
    layers.iter().find(|l| depth >= l.depth_top && depth <= l.depth_bottom).or_else(|| layers.first())
}

/// 🧱️ The layer a base at `depth` rests on: at a boundary the lower one, below the entered layers the last one.
pub fn layer_below(layers: &[SoilLayer], depth: f64) -> Option<&SoilLayer> {
    layers.iter().find(|l| depth >= l.depth_top && depth < l.depth_bottom).or_else(|| layer_at(layers, depth))
}

/// 🪶️ The layer with the smallest buoyant unit weight γ′ between two depths, the least ground against an upward flow through them; at a boundary the layer that only touches the range is left out.
pub fn lightest_layer(layers: &[SoilLayer], top: f64, bottom: f64) -> Option<&SoilLayer> {
    layers.iter().filter(|l| l.depth_top < bottom - 1e-9 && l.depth_bottom > top + 1e-9).min_by(|a, b| a.gamma_prime.total_cmp(&b.gamma_prime)).or_else(|| layer_at(layers, 0.5 * (top + bottom)))
}

pub fn design_actions(p: &AnnexParams, g: f64, q: f64) -> f64 { p.gamma_g * g + p.gamma_q * q }

/// 🗓️ The design situations of the document and of every footing load case, the envelope of the piles, walls and uplift cases.
pub fn project_design_situations(doc: &En1997Snapshot) -> Vec<String> {
    let mut design_situations: Vec<String> = vec![doc.design_situation.as_str().to_string()];
    for footing in doc.footings.iter() {
        for lc in footing.load_cases.iter() {
            let sit = situation_for_load_case(doc, lc);
            if !design_situations.iter().any(|s| s == &sit) {
                design_situations.push(sit);
            }
        }
    }
    design_situations
}

/// 🎚️ γ_G,inf of a relieving permanent action (EN 1997-1 Table A.3, 1.0 in both action sets).
const PERMANENT_RELIEVING: f64 = 1.0;

/// 🎚️ The four combinations of one permanent and one variable action: the permanent part with `γ_G` or relieving with 1.0, the variable part with `γ_Q` or left out (EN 1990 6.4.3.1).
pub fn action_combinations(p: &AnnexParams) -> [(f64, f64); 4] {
    [(p.gamma_g, p.gamma_q), (p.gamma_g, 0.0), (PERMANENT_RELIEVING, p.gamma_q), (PERMANENT_RELIEVING, 0.0)]
}

/// 📈️ The largest design value of `g` and `q` in the positive direction over [`action_combinations`].
pub fn design_maximum(p: &AnnexParams, g: f64, q: f64) -> f64 {
    action_combinations(p).iter().map(|(on_g, on_q)| on_g * g + on_q * q).fold(f64::NEG_INFINITY, f64::max)
}

/// ⚖️ `(destabilising, stabilising)` design effect of an equilibrium check (EN 1990 Table A1.2(A)), destabilising values positive: every permanent part is judged by its own sign, a stabilising variable part is left out.
pub fn equilibrium_effects(p: &UplParams, permanent: &[f64], variable: &[f64]) -> (f64, f64) {
    let adverse = |parts: &[f64]| parts.iter().map(|part| part.max(0.0)).sum::<f64>();
    let relieving = permanent.iter().map(|part| (-part).max(0.0)).sum::<f64>();
    (p.gamma_equ_dst * adverse(permanent) + p.gamma_equ_q * adverse(variable), p.gamma_equ_stb * relieving)
}

/// 🦶️ Design actions on a footing base from one combination: vertical force, magnitude of the horizontal force and of the moment across the width (`h`, `m`) and along the length (`hl`, `ml`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FootingActions {
    pub v: f64,
    pub h: f64,
    pub m: f64,
    pub hl: f64,
    pub ml: f64,
}

impl FootingActions {
    pub const NONE: Self = Self { v: 0.0, h: 0.0, m: 0.0, hl: 0.0, ml: 0.0 };

    pub fn eccentricity_l(&self) -> f64 {
        self.ml / self.v.max(1.0)
    }
    pub fn eccentricity(&self) -> f64 {
        self.m / self.v.max(1.0)
    }
}

/// 🦶️ Every combination of a load case for the interaction of V, H and M, with the ψ0 of the annex; see [`combine_footing`].
pub fn footing_combinations(p: &AnnexParams, lc: &FoundationLoadCase, annex: AnnexChoice) -> Vec<FootingActions> {
    combine_footing(p, &FootingActions { v: lc.vertical_permanent, h: lc.horizontal_permanent, m: lc.moment_permanent, hl: lc.horizontal_permanent_lengthwise.unwrap_or(0.0), ml: lc.moment_permanent_lengthwise.unwrap_or(0.0) }, &variable_shares(lc, annex))
}

/// 🦶️ Every combination of signed permanent effects and variable actions: each variable action leads once for all three effects, the vertical load is favourable or unfavourable on its own, H and M share the factors of one combination.
pub fn combine_footing(p: &AnnexParams, permanent: &FootingActions, shares: &[VariableShare]) -> Vec<FootingActions> {
    let on_permanent = [p.gamma_g, PERMANENT_RELIEVING];
    let mut combinations = Vec::new();
    for lead in 0..shares.len().max(1) {
        let (relieving, adverse) = led_range(shares, lead, |share| share.vertical);
        let effects = variable_effects(shares, lead);
        for (vg, v_q) in on_permanent.iter().flat_map(|vg| [adverse, 0.0, relieving].map(|v_q| (vg, v_q))) {
            for g in on_permanent {
                combinations.extend(effects.iter().map(|[h_q, m_q, hl_q, ml_q]| FootingActions {
                    v: vg * permanent.v + p.gamma_q * v_q,
                    h: (g * permanent.h + p.gamma_q * h_q).abs(),
                    m: (g * permanent.m + p.gamma_q * m_q).abs(),
                    hl: (g * permanent.hl + p.gamma_q * hl_q).abs(),
                    ml: (g * permanent.ml + p.gamma_q * ml_q).abs(),
                }));
            }
        }
    }
    combinations
}

/// 🏛️ The combination with the largest bearing utilisation: `(actions, demand, resistance)`; a base without compression has no resistance.
pub fn governing_bearing(combinations: &[FootingActions], resistance: impl Fn(&FootingActions) -> f64) -> (FootingActions, f64, f64) {
    combinations
        .iter()
        .map(|a| if a.v > 0.0 { (*a, a.v, resistance(a).max(1.0)) } else { (*a, a.v.abs().max(a.h.hypot(a.hl)), 1.0) })
        .reduce(|worst, next| if next.1 / next.2 > worst.1 / worst.2 { next } else { worst })
        .unwrap_or((FootingActions::NONE, 0.0, 1.0))
}

/// 📏️ Widest footing [m] the search for a sufficient width tries; it bounds the search and is no value of a standard.
pub const WIDEST_FOOTING: f64 = 80.0;

/// 🔁️ The factor combinations a check has to clear: both of design approach 1, whichever the document names (EN 1997-1 2.4.7.3.4.2), otherwise the named one.
pub fn verified_combinations(approach: DesignApproach) -> Vec<DesignApproach> {
    match approach {
        DesignApproach::Da1Str | DesignApproach::Da1Geo => vec![DesignApproach::Da1Str, DesignApproach::Da1Geo],
        named => vec![named],
    }
}

/// 📏️ The least length [m] in whole centimetres above `start` and up to `end` that passes `sufficient`, itself tested; `None` when no tried one does. The registry rows the search reads are not those of the check.
pub fn least_length(start: f64, end: f64, sufficient: impl Fn(f64) -> bool) -> Option<f64> {
    if !(end < 1.0e6) {
        return None;
    }
    let metres = |centimetres: u32| f64::from(centimetres) / 100.0;
    let last = (end * 100.0 + 1e-6).floor() as u32;
    let mut tried = ((start.max(0.0) * 100.0 + 1e-6).floor() as u32).saturating_add(1);
    semio_s_plugin_norm_compliance::record_ndp_reads(|| {
        while tried <= last {
            let next = (tried + (tried / 12).max(1)).min(last);
            if let Some(found) = [tried, next].into_iter().find(|length| sufficient(metres(*length))) {
                return (tried..=found).map(metres).find(|length| sufficient(*length));
            }
            tried = next + 1;
        }
        None
    })
    .0
}

/// 📏️ The greatest length [m] in whole centimetres below `start`, 1000 m at most, and down to `end` that passes `sufficient`, itself tested; `None` when no tried one does.
pub fn greatest_length(start: f64, end: f64, sufficient: impl Fn(f64) -> bool) -> Option<f64> {
    let metres = |centimetres: u32| f64::from(centimetres) / 100.0;
    let last = (end * 100.0 - 1e-6).ceil().max(1.0) as u32;
    let mut tried = ((start.clamp(0.0, 1_000.0) * 100.0 - 1e-6).ceil().max(0.0) as u32).saturating_sub(1);
    semio_s_plugin_norm_compliance::record_ndp_reads(|| {
        while tried >= last {
            let next = tried.saturating_sub((tried / 12).max(1)).max(last);
            if let Some(found) = [tried, next].into_iter().find(|length| sufficient(metres(*length))) {
                return (found..=tried).rev().map(metres).find(|length| sufficient(*length));
            }
            tried = next - 1;
        }
        None
    })
    .0
}

/// 📏️ The least sufficient width [m] of a footing up to [`WIDEST_FOOTING`]; see [`least_length`].
pub fn find_required_width(start: f64, sufficient: impl Fn(f64) -> bool) -> Option<f64> {
    least_length(start, WIDEST_FOOTING, sufficient)
}

pub fn situation_short(situation: &str) -> &'static str {
    match parse_design_situation(situation) {
        DesignSituation::Transient => "BS-T",
        DesignSituation::Accidental => "BS-A",
        DesignSituation::Persistent => "BS-P",
    }
}

/// 🏷️ The labels of the properties window for a design situation written as text.
pub fn situation_labels(situation: &str) -> semio_s_plugin_norm_app_surface_live_core::NormFieldChoice {
    match parse_design_situation(situation) {
        DesignSituation::Transient => SituationChoice::Transient,
        DesignSituation::Accidental => SituationChoice::Accidental,
        DesignSituation::Persistent => SituationChoice::Persistent,
    }
    .labels()
}

pub fn situation_for_load_case(_doc: &En1997Snapshot, lc: &FoundationLoadCase) -> String {
    lc.design_situation.as_str().to_string()
}

/// 🔗 Fail when an id-bearing collection contains duplicate entity ids.
fn push_duplicate_ids(
    report: &mut CheckReport,
    annex: AnnexChoice,
    table: &str,
    table_en: &str,
    table_de: &str,
    ids: &[String],
    path_for: &dyn Fn(&str) -> String,
) {
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for id in ids {
        *counts.entry(id.clone()).or_insert(0) += 1;
    }
    for (id, count) in counts {
        if count < 2 {
            continue;
        }
        let path = path_for(&id);
        let subject = subject_entity(
            &id,
            &path,
            &format!("Duplicate {table_en} id"),
            &format!("Doppelte {table_de}-Id"),
        );
        let free = format!("{id}-2");
        report.push(
            CheckResult::assess(
                format!("en1997.integrity.duplicate.{table}.{id}"),
                "EN 1997 integrity",
                ClauseId::new("EN 1997-1", "1", "1.5"),
                subject.clone(),
                loc(
                    &format!("Unique {table_en} id"),
                    &format!("Eindeutige {table_de}-Id"),
                ),
            )
            .annex(annex)
            .explanation(loc(
                &format!("Duplicate {table_en} id '{id}' appears {count} times; each entity id must be unique."),
                &format!("Doppelte {table_de}-Id '{id}' kommt {count}-mal vor; jede Entitäts-Id muss eindeutig sein."),
            ))
            .status(CheckStatus::Fail)
            .remedy(Remedy::one_of(
                subject,
                vec![free.clone(), format!("{id}-unique")],
                loc(
                    &format!("Rename the duplicated '{id}' entry to a free id such as '{free}'."),
                    &format!("Den doppelten '{id}'-Eintrag auf eine freie Id wie '{free}' umbenennen."),
                ),
            ))
            .build(),
        );
    }
}

pub fn push_all_duplicate_ids(report: &mut CheckReport, doc: &En1997Snapshot) {
    let annex = doc.annex;
    push_duplicate_ids(
        report,
        annex,
        "layers",
        "layer",
        "Schicht",
        &doc.layers.iter().map(|l| l.id.clone()).collect::<Vec<_>>(),
        &|id| format!("layers[id={id}].id"),
    );
    push_duplicate_ids(
        report,
        annex,
        "footings",
        "footing",
        "Fundament",
        &doc.footings.iter().map(|f| f.id.clone()).collect::<Vec<_>>(),
        &|id| format!("footings[id={id}].id"),
    );
    for footing in &doc.footings {
        push_duplicate_ids(
            report,
            annex,
            "loadCases",
            "load case",
            "Lastfall",
            &footing.load_cases.iter().map(|lc| lc.id.clone()).collect::<Vec<_>>(),
            &|id| format!("footings[id={}].loadCases[id={id}].id", footing.id),
        );
        for lc in &footing.load_cases {
            push_duplicate_ids(
                report,
                annex,
                "variableActions",
                "variable action",
                "Veränderliche-Einwirkung",
                &lc.variable_actions.iter().map(|action| action.id.clone()).collect::<Vec<_>>(),
                &|id| format!("footings[id={}].loadCases[id={}].variableActions[id={id}].id", footing.id, lc.id),
            );
        }
    }
    push_duplicate_ids(
        report,
        annex,
        "piles",
        "pile",
        "Pfahl",
        &doc.piles.iter().map(|p| p.id.clone()).collect::<Vec<_>>(),
        &|id| format!("piles[id={id}].id"),
    );
    for pile in &doc.piles {
        push_duplicate_ids(
            report,
            annex,
            "testProfiles",
            "test profile",
            "Prüfprofil",
            &pile.test_profiles.iter().map(|t| t.id.clone()).collect::<Vec<_>>(),
            &|id| format!("piles[id={}].testProfiles[id={id}].id", pile.id),
        );
        push_duplicate_ids(
            report,
            annex,
            "variableActions",
            "variable action",
            "Veränderliche-Einwirkung",
            &pile.variable_actions.iter().map(|action| action.id.clone()).collect::<Vec<_>>(),
            &|id| format!("piles[id={}].variableActions[id={id}].id", pile.id),
        );
    }
    push_duplicate_ids(
        report,
        annex,
        "retainingWalls",
        "retaining wall",
        "Stützwand",
        &doc.retaining_walls.iter().map(|w| w.id.clone()).collect::<Vec<_>>(),
        &|id| format!("retainingWalls[id={id}].id"),
    );
    push_duplicate_ids(
        report,
        annex,
        "slopes",
        "slope",
        "Böschung",
        &doc.slopes.iter().map(|s| s.id.clone()).collect::<Vec<_>>(),
        &|id| format!("slopes[id={id}].id"),
    );
    push_duplicate_ids(
        report,
        annex,
        "upliftCases",
        "uplift case",
        "Auftriebslastfall",
        &doc.uplift_cases.iter().map(|u| u.id.clone()).collect::<Vec<_>>(),
        &|id| format!("upliftCases[id={id}].id"),
    );
    for uplift in &doc.uplift_cases {
        push_duplicate_ids(
            report,
            annex,
            "variableActions",
            "variable action",
            "Veränderliche-Einwirkung",
            &uplift.variable_actions.iter().map(|action| action.id.clone()).collect::<Vec<_>>(),
            &|id| format!("upliftCases[id={}].variableActions[id={id}].id", uplift.id),
        );
    }
    push_duplicate_ids(
        report,
        annex,
        "anchors",
        "anchor",
        "Anker",
        &doc.anchors.iter().map(|x| x.id.clone()).collect::<Vec<_>>(),
        &|id| format!("anchors[id={id}].id"),
    );
    for anchor in &doc.anchors {
        push_duplicate_ids(
            report,
            annex,
            "tests",
            "anchor test",
            "Ankerprüfung",
            &anchor.tests.iter().map(|t| t.id.clone()).collect::<Vec<_>>(),
            &|id| format!("anchors[id={}].tests[id={id}].id", anchor.id),
        );
    }
    push_duplicate_ids(
        report,
        annex,
        "embeddedWalls",
        "embedded wall",
        "Eingebettete Wand",
        &doc.embedded_walls.iter().map(|x| x.id.clone()).collect::<Vec<_>>(),
        &|id| format!("embeddedWalls[id={id}].id"),
    );
    push_duplicate_ids(
        report,
        annex,
        "pileGroups",
        "pile group",
        "Pfahlgruppe",
        &doc.pile_groups.iter().map(|x| x.id.clone()).collect::<Vec<_>>(),
        &|id| format!("pileGroups[id={id}].id"),
    );
    push_duplicate_ids(
        report,
        annex,
        "labTests",
        "laboratory test",
        "Laborversuch",
        &doc.lab_tests.iter().map(|x| x.id.clone()).collect::<Vec<_>>(),
        &|id| format!("labTests[id={id}].id"),
    );
    for test in &doc.lab_tests {
        push_duplicate_ids(
            report,
            annex,
            "points",
            "laboratory point",
            "Laborpunkt",
            &test.points.iter().map(|t| t.id.clone()).collect::<Vec<_>>(),
            &|id| format!("labTests[id={}].points[id={id}].id", test.id),
        );
    }
    push_duplicate_ids(
        report,
        annex,
        "layerWaters",
        "layer water",
        "Schichtwasser",
        &doc.layer_waters.iter().map(|x| x.id.clone()).collect::<Vec<_>>(),
        &|id| format!("layerWaters[id={id}].id"),
    );
    push_duplicate_ids(
        report,
        annex,
        "characteristicBases",
        "characteristic value basis",
        "Grundlage des charakteristischen Werts",
        &doc.characteristic_bases.iter().map(|x| x.id.clone()).collect::<Vec<_>>(),
        &|id| format!("characteristicBases[id={id}].id"),
    );
    push_duplicate_ids(
        report,
        annex,
        "investigations",
        "ground investigation",
        "Baugrunderkundung",
        &doc.investigations.iter().map(|x| x.id.clone()).collect::<Vec<_>>(),
        &|id| format!("investigations[id={id}].id"),
    );
    for row in &doc.investigations {
        push_duplicate_ids(
            report,
            annex,
            "readings",
            "investigation reading",
            "Erkundungsmesswert",
            &row.readings.iter().map(|t| t.id.clone()).collect::<Vec<_>>(),
            &|id| format!("investigations[id={}].readings[id={id}].id", row.id),
        );
    }
    push_duplicate_ids(
        report,
        annex,
        "placements",
        "placement",
        "Platzierung",
        &doc.placements.iter().map(|x| x.id.clone()).collect::<Vec<_>>(),
        &|id| format!("placements[id={id}].id"),
    );
    push_duplicate_ids(
        report,
        annex,
        "cases",
        "design case",
        "Bemessungsfall",
        &doc.cases.iter().map(|x| x.id.clone()).collect::<Vec<_>>(),
        &|id| format!("cases[id={id}].id"),
    );
    for case in &doc.cases {
        push_duplicate_ids(report, annex, "caseNumbers", "case number input", "Zahleneingabe des Falls", &case.numbers.iter().map(|x| x.id.clone()).collect::<Vec<_>>(), &|id| format!("cases[id={}].numbers[id={id}].id", case.id));
        push_duplicate_ids(report, annex, "caseTexts", "case text input", "Texteingabe des Falls", &case.texts.iter().map(|x| x.id.clone()).collect::<Vec<_>>(), &|id| format!("cases[id={}].texts[id={id}].id", case.id));
    }
}

/// 🧭️ The summary row naming the design situation and the check that governs: it warns under a failing or warning check, takes over an unverified basis with its rows, and passes only under a passing check; an information row stays information.
#[allow(clippy::too_many_arguments, reason = "the summary names its row, its subject and the situation next to the governing check")]
pub fn push_governing_situation_summary(report: &mut CheckReport, id: String, part: &str, annex: AnnexChoice, subject: SubjectRef, sit: &str, approach: ApproachChoice, governing: &CheckResult) {
    let (situation, approach, util, governing_check) = (situation_labels(sit), approach.labels(), governing.utilization, &governing.id);
    let unverified = governing.status == CheckStatus::UnverifiedBasis;
    let status = match governing.status {
        CheckStatus::Fail | CheckStatus::Warning => CheckStatus::Warning,
        kept => kept,
    };
    let mut summary = CheckResult::assess(id, part, ClauseId::new("EN 1997-1", "2", "2.4.7"), subject, loc("Governing design situation", "Maßgebende Bemessungssituation"))
        .utilization(Quantity::new(QuantityKind::Dimensionless, util), Quantity::new(QuantityKind::Dimensionless, 1.0))
        .status(status)
        .annex(annex)
        .explanation(loc(
            &format!("Governing: {} with {}; check {governing_check}; u={util:.3}.{}", situation.label_en, approach.label_en, if unverified { " The governing check has an unverified basis." } else { "" }),
            &format!("Maßgebend: {} mit {}; Nachweis {governing_check}; u={}.{}", situation.label_de, approach.label_de, semio_s_plugin_norm_compliance::german_number(format_args!("{util:.3}")), if unverified { " Die Grundlage des maßgebenden Nachweises ist ungeprüft." } else { "" }),
        ));
    if unverified {
        summary = summary.ndps(&governing.ndps().iter().map(String::as_str).collect::<Vec<_>>());
    }
    if util > 1.0 {
        for remedy in &governing.remedies {
            summary = summary.remedy(remedy.clone());
        }
    }
    report.push(summary.build());
}

pub fn id_path(collection: &str, id: &str, field: &str) -> String {
    format!("{collection}[id={id}].{field}")
}

//! 🛡️ Material conformance and document integrity of the EN 1996 masonry checks: the conformance test, the duplicate id and referential integrity checks and the building entry point. See [`super`].

use super::*;

/// 📐️ Closes a check of entered geometry: no clause limits it, so a fitting entry is information with its `value`, and one that does not fit is an input error.
pub(super) fn entered(row: semio_s_plugin_norm_compliance::CheckBuilder, value: Quantity, fits: bool) -> semio_s_plugin_norm_compliance::CheckBuilder {
    if fits { row.informative(value) } else { row.evidence_only(CheckStatus::Fail) }
}

/// 📏️ Slack of a comparison of entered lengths [m].
pub(super) const LENGTH_SLACK_M: f64 = 1e-9;

//#region ⚖️MaterialConformance
/// 🧱 Ratios of the unit and mortar conformance rules; every rule is met when its ratio is at most one.
pub(super) struct MaterialConformance {
    pub(super) mortar: f64,
    pub(super) dimension: f64,
    pub(super) aspect: f64,
    pub(super) joint: f64,
    pub(super) strength: f64,
    pub(super) fb_range: (f64, f64),
    pub(super) joint_range: (f64, f64),
}

impl MaterialConformance {
    fn ratios(&self) -> [f64; 5] {
        [self.mortar, self.dimension, self.aspect, self.joint, self.strength]
    }

    /// 🧱 The worst ratio while every rule is met; one plus the sum of the excesses of all violated rules otherwise, so repairing any single violated rule lowers it.
    pub(super) fn utilization(&self) -> f64 {
        let worst = self.ratios().into_iter().fold(0.0, f64::max);
        if worst <= 1.0 { worst } else { 1.0 + self.ratios().into_iter().map(|ratio| (ratio - 1.0).max(0.0)).sum::<f64>() }
    }
}

pub(super) fn material_conformance(wall: &MasonryWall) -> MaterialConformance {
    let class_fm = wall.mortar_class.f_m_mpa() * 1e6;
    let mortar = (wall.mortar_strength_pa - class_fm).abs() / (0.15 * class_fm.max(1e6));
    let least = wall.unit_width_m.min(wall.unit_length_m).max(1e-6);
    let aspect = if matches!(wall.unit_group, UnitGroup::Group2) { wall.unit_height_m / wall.unit_width_m.max(1e-6) / 2.5 } else { 0.0 };
    let joint_range = bed_joint_range_m(wall.mortar_type);
    let t_joint = wall.bed_joint_thickness_m.max(1e-9);
    let fb_range = match wall.unit_material {
        UnitMaterial::Aerated => (1.5e6, 10.0e6),
        UnitMaterial::Clay => (4.0e6, 100.0e6),
        _ => (2.0e6, 100.0e6),
    };
    let fb = wall.f_b_pa.max(1e-9);
    MaterialConformance {
        mortar,
        dimension: 0.09 / least,
        aspect,
        joint: (t_joint / joint_range.1).max(joint_range.0 / t_joint),
        strength: (fb / fb_range.1).max(fb_range.0 / fb),
        fb_range,
        joint_range,
    }
}
//#endregion

//#region ⚖️Evaluate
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
        let subject = SubjectRef::new(
            id.clone(),
            &path,
            loc(
                &format!("Duplicate {table_en} id"),
                &format!("Doppelte {table_de}-Id"),
            ),
        );
        let free = format!("{id}-2");
        report.push(
            CheckResult::assess(
                format!("en1996.integrity.duplicate.{table}.{id}"),
                "EN 1996 integrity",
                clause("EN 1996-1-1", "§1", "1"),
                subject.clone(),
                loc(
                    &format!("Unique {table_en} id"),
                    &format!("Eindeutige {table_de}-Id"),
                ),
            )
            .annex(annex)
            .explanation(loc(
                &format!("Duplicate {table_en} id '{id}' appears {count} times; each entity id must be unique within its parent."),
                &format!("Doppelte {table_de}-Id '{id}' kommt {count}-mal vor; jede Entitäts-Id muss innerhalb des Elternknotens eindeutig sein."),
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

fn push_referential_integrity(report: &mut CheckReport, annex: AnnexChoice, walls: &[MasonryWall]) {
    push_duplicate_ids(
        report,
        annex,
        "walls",
        "wall",
        "Wand",
        &walls.iter().map(|w| w.id.clone()).collect::<Vec<_>>(),
        &|id| format!("walls[id={id}].id"),
    );
    for wall in walls {
        let wid = &wall.id;
        push_duplicate_ids(
            report,
            annex,
            "loadCases",
            "load case",
            "Lastfall",
            &wall.load_cases.iter().map(|lc| lc.id.clone()).collect::<Vec<_>>(),
            &|id| format!("walls[id={wid}].loadCases[id={id}].id"),
        );
        push_duplicate_ids(
            report,
            annex,
            "openings",
            "opening",
            "Öffnung",
            &wall.openings.iter().map(|o| o.id.clone()).collect::<Vec<_>>(),
            &|id| format!("walls[id={wid}].openings[id={id}].id"),
        );
        push_duplicate_ids(
            report,
            annex,
            "piers",
            "pier",
            "Pfeiler",
            &wall.piers.iter().map(|r| r.id.clone()).collect::<Vec<_>>(),
            &|id| format!("walls[id={wid}].piers[id={id}].id"),
        );
        push_duplicate_ids(
            report,
            annex,
            "lintels",
            "lintel",
            "Sturz",
            &wall.lintels.iter().map(|r| r.id.clone()).collect::<Vec<_>>(),
            &|id| format!("walls[id={wid}].lintels[id={id}].id"),
        );
        push_duplicate_ids(
            report,
            annex,
            "ties",
            "tie or anchor",
            "Anker",
            &wall.ties.iter().map(|r| r.id.clone()).collect::<Vec<_>>(),
            &|id| format!("walls[id={wid}].ties[id={id}].id"),
        );
        push_duplicate_ids(
            report,
            annex,
            "prestress",
            "tendon",
            "Spannglied",
            &wall.prestress.iter().map(|r| r.id.clone()).collect::<Vec<_>>(),
            &|id| format!("walls[id={wid}].prestress[id={id}].id"),
        );
        push_duplicate_ids(
            report,
            annex,
            "confined",
            "confining element",
            "Einfassungselement",
            &wall.confined.iter().map(|r| r.id.clone()).collect::<Vec<_>>(),
            &|id| format!("walls[id={wid}].confined[id={id}].id"),
        );
        push_duplicate_ids(
            report,
            annex,
            "flanges",
            "flange wall",
            "Flanschwand",
            &wall.flanges.iter().map(|r| r.id.clone()).collect::<Vec<_>>(),
            &|id| format!("walls[id={wid}].flanges[id={id}].id"),
        );
        push_duplicate_ids(
            report,
            annex,
            "bars",
            "reinforcing bar",
            "Bewehrungsstab",
            &wall.bars.iter().map(|r| r.id.clone()).collect::<Vec<_>>(),
            &|id| format!("walls[id={wid}].bars[id={id}].id"),
        );
        for lc in &wall.load_cases {
            let lid = &lc.id;
            push_duplicate_ids(
                report,
                annex,
                "concentrated",
                "concentrated load",
                "Einzellast",
                &lc.concentrated.iter().map(|c| c.id.clone()).collect::<Vec<_>>(),
                &|id| format!("walls[id={wid}].loadCases[id={lid}].concentrated[id={id}].id"),
            );
        }
    }
}

pub fn evaluate_building(
    annex: AnnexChoice,
    masonry_class: MasonryClass,
    design_situation: DesignSituation,
    reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass,
    storeys: u32,
    walls: &[MasonryWall],
) -> CheckReport {
    evaluate_scoped(annex, masonry_class, design_situation, reliability_class, storeys, walls, Scope::All)
}

/// 📇️ The design cases of the document restricted to `scope` (one case row): the duplicate-id check of a repeated id runs on its first row, then the catalogue verification through the shared design-case bridge.
pub fn evaluate_design_cases(annex: AnnexChoice, cases: &[semio_s_artifact_norm_en1996_model::CaseRow], scope: Scope<'_>) -> CheckReport {
    let mut report = CheckReport::default();
    for (index, case) in cases.iter().enumerate().filter(|(index, _)| scope.admits("cases", *index)) {
        if cases.iter().position(|other| other.id == case.id) == Some(index) {
            let same: Vec<String> = cases.iter().filter(|other| other.id == case.id).map(|other| other.id.clone()).collect();
            push_duplicate_ids(&mut report, annex, "cases", "design case", "Bemessungsfall", &same, &|id| format!("cases[id={id}].id"));
        }
        report.extend(evaluate_design_case(&semio_s_plugin_norm_compliance::design_case::DesignCase::from(case), annex));
    }
    report
}

/// 🎯️ The evaluation restricted to `scope` (global integrity and verdict, or one wall row); the ordered concatenation of all scopes is [`evaluate_building`].
pub fn evaluate_scoped(
    annex: AnnexChoice,
    masonry_class: MasonryClass,
    design_situation: DesignSituation,
    reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass,
    storeys: u32,
    walls: &[MasonryWall],
    scope: Scope<'_>,
) -> CheckReport {
    let mut report = CheckReport::default();
    if scope.globals() {
        push_referential_integrity(&mut report, annex, walls);
        if walls.is_empty() {
            report.push(
                CheckResult::assess(
                    "en1996.subject.empty",
                    "EN 1996",
                    clause("EN 1996-1-1", "§1", "1"),
                    SubjectRef::new("building", "walls", loc("Building", "Gebäude")),
                    loc("Walls present", "Wände vorhanden"),
                )
                .not_applicable(loc("No walls in subject.", "Keine Wände im Gegenstand."))
                .annex(annex)
                .build(),
            );
        }
    }
    if scope.globals() && walls.iter().all(MasonryWall::is_sound) {
        if let Some(case) = bracing_case(annex, masonry_class, design_situation, walls) {
            report.extend(evaluate_case("M-21", &case));
        }
        if let Some(case) = system_case(annex, walls) {
            report.extend(evaluate_case("M-95", &case));
        }
    }
    for (index, wall) in walls.iter().enumerate().filter(|(index, _)| scope.admits("walls", *index)) {
        report.extend(evaluate_wall(annex, masonry_class, design_situation, reliability_class, storeys, wall));
    }
    report
}
//#endregion

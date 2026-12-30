//! 🧱️ The wall evaluation of the EN 1996 masonry checks: the clause-by-clause compliance assessment of one wall. See [`super`].

use super::*;

#[path = "📏️wall-geometry-and-material/🦀️.rs"]
mod wall_geometry_and_material;
use wall_geometry_and_material::{wall_paths_and_basics, WallBasics, check_slenderness, check_material_conformance, check_unit_and_opening_fit};

#[path = "🏋️load-case-checks/🦀️.rs"]
mod load_case_checks;
use load_case_checks::check_load_cases;

#[path = "🔥️fire-durability-and-reinforcement/🦀️.rs"]
mod fire_durability_and_reinforcement;
use fire_durability_and_reinforcement::{check_fire, check_durability, check_reinforced_masonry, check_simplified_and_basement};

#[path = "🧾️input-bounds/🦀️.rs"]
mod input_bounds;
use input_bounds::check_inputs;
pub use input_bounds::{field_label, field_labels, Bound, BoundedRow, bound_failures, chase_input_bounds, missing_input, wall_input_bounds, InputBound};

//#region ⚖️Evaluate
/// 🧱️ Every check of one wall; a wall with a number outside its schema bound shows only its input rows, because no formula has a meaning for it.
pub(super) fn evaluate_wall(annex: AnnexChoice, masonry_class: MasonryClass, default_situation: DesignSituation, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, storeys: u32, wall: &MasonryWall) -> Vec<CheckResult> {
    let mut out = Vec::new();
    check_inputs(annex, wall, &mut out);
    if !wall.is_sound() {
        return out;
    }
    let WallBasics { path_t, path_support, path_fb, path_mortar, path_mortar_f, path_unit_h, lambda, a, t } = wall_paths_and_basics(annex, wall);
    check_slenderness(annex, wall, &mut out, &path_t, &path_support, lambda, t);
    check_material_conformance(annex, wall, &mut out, &path_fb, &path_mortar_f, &path_unit_h);
    check_unit_and_opening_fit(annex, wall, &mut out);
    if wall.load_cases.is_empty() {
        let title = loc("Load cases present", "Lastfälle vorhanden");
        out.push(if matches!(wall.wall_type, WallType::NonLoadBearing) {
            let waiting = document_cases(annex, masonry_class, default_situation, reliability_class, storeys, wall).into_iter().filter(|(_, case)| case.awaits.is_some()).map(|(id, _)| id).collect::<std::collections::BTreeSet<_>>();
            let subject = wall_subject(wall, &wall_path(wall, "loadCases"));
            let row = CheckResult::assess(format!("en1996.loads.empty.{}", wall.id), "EN 1996-1-1", clause("EN 1996-1-1", "§2", "2"), subject.clone(), title).annex(annex);
            if waiting.is_empty() {
                row.not_applicable(loc("Non-load-bearing wall without load cases: only its own weight acts, wind and earth are not entered.", "Nichttragende Wand ohne Lastfälle: Es wirkt nur das Eigengewicht, Wind und Erddruck sind nicht angegeben.")).build()
            } else {
                let ids = waiting.into_iter().collect::<Vec<_>>().join(", ");
                row.evidence_only(CheckStatus::UnverifiedBasis)
                    .explanation(loc(&format!("No load case is entered, but checks of this non-load-bearing wall need a load and are not verified: {ids}."), &format!("Kein Lastfall ist eingegeben, aber Nachweise dieser nichttragenden Wand brauchen eine Last und sind nicht geführt: {ids}.")))
                    .remedy(Remedy::advisory(subject, loc("Enter at least one load case; enter 0 for a load that does not act.", "Mindestens einen Lastfall eingeben; für eine Last, die nicht wirkt, 0 eingeben.")))
                    .build()
            }
        } else {
            missing_input(
                annex,
                format!("en1996.loads.empty.{}", wall.id),
                wall_subject(wall, &wall_path(wall, "loadCases")),
                title,
                loc("No load case is entered: compression, shear, flexure and the fire load ratio of the wall are not verified.", "Kein Lastfall ist eingegeben: Druck, Querkraft, Biegung und das Brandlastverhältnis der Wand sind nicht nachgewiesen."),
                loc("Enter at least one load case.", "Mindestens einen Lastfall eingeben."),
            )
        });
    } else {
        check_load_cases(annex, masonry_class, default_situation, reliability_class, wall, &mut out);
    }
    check_fire(annex, masonry_class, default_situation, wall, &mut out);
    check_durability(annex, wall, &mut out, &path_mortar);
    check_reinforced_masonry(annex, wall, &mut out, &wall_path(wall, "asHorizontalM2"), a);
    check_simplified_and_basement(annex, masonry_class, default_situation, reliability_class, storeys, wall, &mut out);
    out.extend(document_case_results(annex, masonry_class, default_situation, reliability_class, storeys, wall));
    for check in out.iter_mut().filter(|check| check.status == CheckStatus::Fail && check.remedies.is_empty()) {
        check.remedies.push(joint_remedy(wall));
    }
    out
}

/// 🧩️ The way out of a failing row that no single value of the wall can clear.
fn joint_remedy(wall: &MasonryWall) -> Remedy {
    Remedy::advisory(
        wall_subject(wall, &wall_path(wall, "thicknessM")),
        loc(
            "No single value clears this row: combine a thicker wall, a deeper floor bearing and stronger units, or reduce the load and its eccentricity.",
            "Kein einzelner Wert erfüllt diese Zeile: eine dickere Wand, ein tieferes Deckenauflager und festere Steine verbinden oder die Last und ihre Ausmitte verringern.",
        ),
    )
}
//#endregion

//! 🧮️ En1998 diff algebra: `inverse` and `absorb` hold their laws over the scalars, a nested building patch, the stated zeros and every keyed list of the document.

use crate::*;
use protocol::os_spr::protocol_laws::{assert_diff_algebra_inverse_law, assert_mutation_diff_absorb_law};
use semio_s_artifact_norm_en1998_model::{En1998Site, En1998TankShellAssessment};
use semio_s_plugin_norm_compliance::design_case::{CaseNumber, CaseRow, CaseRowDelta};
use semio_s_plugin_norm_compliance::{AnnexChoice, StatedZero, StatedZerosRows};

fn base() -> En1998Snapshot {
    let mut base = En1998Snapshot::full_showcase();
    base.cases.push(CaseRow { id: "case-1".into(), label_en: "Base shear".into(), label_de: "Fundamentschub".into(), entry_id: "C98-01".into(), numbers: vec![CaseNumber { id: "mass".into(), value: 1.0 }], texts: vec![] });
    base.tank_shell_assessments.push(En1998TankShellAssessment { id: "shell-1".into(), tank_id: base.tanks[0].id.clone(), scope: "cylindrical-steel".into(), height_m: 10.0, roster_source: "drawing".into(), sections: vec![] });
    base
}

fn removing(base: &En1998Snapshot) -> En1998Diff {
    let building = &base.buildings[0];
    let patch = En1998BuildingPatch { plan_regular: Some(!building.plan_regular), storeys: En1998StoreyDelta::removal(&building.storeys, 1), ..Default::default() };
    En1998Diff {
        annex: Some(AnnexChoice::En),
        site: Some(En1998Site { a_gr: base.site.a_gr + 0.1, ..base.site.clone() }),
        buildings: En1998BuildingDelta::modification(building.id.clone(), patch),
        bridges: En1998BridgeDelta::removal(&base.bridges, 0),
        assessments: En1998AssessmentDelta::removal(&base.assessments, 0),
        silos: En1998SiloDelta::removal(&base.silos, 0),
        tanks: En1998TankDelta::removal(&base.tanks, 0),
        foundations: En1998FoundationDelta::removal(&base.foundations, 0),
        retaining_walls: En1998RetainingWallDelta::removal(&base.retaining_walls, 0),
        towers: En1998TowerDelta::removal(&base.towers, 0),
        soil_layers: En1998SoilLayerDelta::removal(&base.soil_layers, 0),
        diaphragms: En1998DiaphragmDelta::removal(&base.diaphragms, 0),
        accelerograms: En1998AccelerogramDelta::removal(&base.accelerograms, 0),
        piers: En1998PierDelta::removal(&base.piers, 0),
        bearings: En1998BearingDelta::removal(&base.bearings, 0),
        joints: En1998JointDelta::removal(&base.joints, 0),
        tie_beams: En1998TieBeamDelta::removal(&base.tie_beams, 0),
        slopes: En1998SlopeDelta::removal(&base.slopes, 0),
        placements: En1998PlacementDelta::removal(&base.placements, 0),
        isolation_systems: En1998IsolationSystemDelta::removal(&base.isolation_systems, 0),
        pier_bases: En1998PierBaseDelta::removal(&base.pier_bases, 0),
        critical_regions: En1998CriticalRegionDelta::removal(&base.critical_regions, 0),
        cases: CaseRowDelta::removal(&base.cases, 0),
        tank_shell_assessments: En1998TankShellAssessmentDelta::removal(&base.tank_shell_assessments, 0),
        stated_zeros: Some(StatedZerosRows::stating(StatedZero { path: "site.sApR".into(), reason: "zone map".into() })),
    }
}

fn restoring(base: &En1998Snapshot) -> En1998Diff {
    En1998Diff {
        annex: Some(AnnexChoice::De),
        site: Some(En1998Site { a_gr: base.site.a_gr + 0.2, ..base.site.clone() }),
        buildings: En1998BuildingDelta::removal(&base.buildings, 1),
        bridges: En1998BridgeDelta::insertion(0, base.bridges[0].clone()),
        assessments: En1998AssessmentDelta::insertion(0, base.assessments[0].clone()),
        silos: En1998SiloDelta::insertion(0, base.silos[0].clone()),
        tanks: En1998TankDelta::insertion(0, base.tanks[0].clone()),
        foundations: En1998FoundationDelta::insertion(0, base.foundations[0].clone()),
        retaining_walls: En1998RetainingWallDelta::insertion(0, base.retaining_walls[0].clone()),
        towers: En1998TowerDelta::insertion(0, base.towers[0].clone()),
        soil_layers: En1998SoilLayerDelta::insertion(0, base.soil_layers[0].clone()),
        diaphragms: En1998DiaphragmDelta::insertion(0, base.diaphragms[0].clone()),
        accelerograms: En1998AccelerogramDelta::insertion(0, base.accelerograms[0].clone()),
        piers: En1998PierDelta::insertion(0, base.piers[0].clone()),
        bearings: En1998BearingDelta::insertion(0, base.bearings[0].clone()),
        joints: En1998JointDelta::insertion(0, base.joints[0].clone()),
        tie_beams: En1998TieBeamDelta::insertion(0, base.tie_beams[0].clone()),
        slopes: En1998SlopeDelta::insertion(0, base.slopes[0].clone()),
        placements: En1998PlacementDelta::insertion(0, base.placements[0].clone()),
        isolation_systems: En1998IsolationSystemDelta::insertion(0, base.isolation_systems[0].clone()),
        pier_bases: En1998PierBaseDelta::insertion(0, base.pier_bases[0].clone()),
        critical_regions: En1998CriticalRegionDelta::insertion(0, base.critical_regions[0].clone()),
        cases: CaseRowDelta::insertion(0, base.cases[0].clone()),
        tank_shell_assessments: En1998TankShellAssessmentDelta::insertion(0, base.tank_shell_assessments[0].clone()),
        stated_zeros: Some(StatedZerosRows::withdrawing("site.sApR")),
    }
}

#[semio_framework_async_macros::async_test]
async fn the_inverse_of_a_diff_restores_the_base() {
    let base = base();
    let removed = protocol::apply_diff_cold(&removing(&base), &base).expect("the removals apply");
    assert_diff_algebra_inverse_law(&base, &removing(&base)).await;
    assert_diff_algebra_inverse_law(&removed, &restoring(&base)).await;
}

#[semio_framework_async_macros::async_test]
async fn absorbing_two_diffs_equals_applying_them_in_sequence() {
    let base = base();
    assert_mutation_diff_absorb_law(&base, removing(&base), restoring(&base)).await;
}

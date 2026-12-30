use super::*;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧷️ The mode of a member is solved up to 64 restraints between its ends and left out beyond them, however long the member is, so no length or spacing decides the size of the matrices.
#[test]
fn a_member_with_more_restraints_than_the_kernel_solves_has_no_mode() {
    let document = En1993Snapshot::compliant_heb240_frame();
    let member = &document.members[0];
    let section = document.sections.iter().find(|s| s.id == member.section_id).expect("section");
    let material = document.materials.iter().find(|m| m.id == member.material_id).expect("material");
    for (length, spacing, restraints) in [(4.0, 4.0, 0), (4.0, 0.0, 0), (4.0, 1.0, 3), (4.0, 1.5, 2), (6.5, 0.1, 64), (6.6, 0.1, 65), (1.0e6, 2.5, 399_999), (1.0e6, 1.0e-3, 999_999_998)] {
        let changed = SteelMember { length, ltb_restraint_spacing: spacing, ..member.clone() };
        let counted = restraint_count(&changed);
        assert!(counted.abs_diff(restraints) <= usize::from(restraints > 1_000), "{length} m every {spacing} m: {counted}");
        assert_eq!(solve(&changed, section, material, 1.0).is_some(), counted <= RESTRAINTS_SOLVED, "{length} m every {spacing} m");
    }
}

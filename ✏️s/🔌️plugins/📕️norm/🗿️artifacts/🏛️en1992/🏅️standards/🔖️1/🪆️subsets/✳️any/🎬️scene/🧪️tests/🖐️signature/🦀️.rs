//! 🖐️ The RC section designer diagram: outline, cover line, one bar point per bar, the cover and width markers bound to their fields and a table twin row per bar.

use super::*;
use model::En1992Snapshot;
use scene::projection_kit::test_support::revision;
use scene::{Series, Validate};
use semio_s_artifact_norm_en1992_checks as checks;

fn designer_of(document: &En1992Snapshot) -> Vec<Diagram2d> {
    let mut report = CheckReport::default();
    document.members.iter().for_each(|m| report.extend(checks::evaluate_member(document, m)));
    diagrams(document, &report, None).into_iter().filter(|d| d.id.starts_with("rc-section:")).collect()
}

#[test]
fn every_member_has_a_valid_section_designer_with_one_bar_point_per_bar() {
    let document = En1992Snapshot::example(norm::AnnexChoice::De);
    let designers = designer_of(&document);
    assert_eq!(designers.len(), diagrams(&document, &CheckReport::default(), None).iter().filter(|d| d.id.starts_with("section-geometry:")).count());
    for diagram in &designers {
        assert!(diagram.validate().is_ok(), "{}", diagram.id);
        let bars = diagram.series.iter().find_map(|s| match s { Series::Scatter { id, points, .. } if id == "bars" => Some(points.len()), _ => None }).expect("bars series");
        assert_eq!(diagram.table_twin.columns[0].values.len(), bars.max(1));
        assert!(diagram.series.iter().any(|s| matches!(s, Series::Polygon { id, .. } if id == "concrete")));
    }
}

#[test]
fn the_cover_marker_rests_on_the_nominal_cover_and_writes_the_cover_field() {
    let document = En1992Snapshot::example(norm::AnnexChoice::De);
    let diagram = designer_of(&document).into_iter().next().expect("designer");
    let member = document.members.iter().find(|m| diagram.id.ends_with(&m.id)).expect("member");
    let marker = diagram.markers.iter().find(|m| m.id == "reference:cover").expect("cover marker");
    let binding = marker.binding.as_ref().expect("bound");
    assert_eq!(binding.path, format!("members[id={}].cover", member.id));
    assert!((binding.map.base + marker.at.x - member.cover).abs() < 1e-9, "x - y_min is the cover");
}

#[test]
fn only_a_rectangular_member_offers_the_width_marker() {
    let mut document = En1992Snapshot::example(norm::AnnexChoice::De);
    let member = document.members[0].clone();
    let rectangular = designer_of(&document).into_iter().find(|d| d.id.ends_with(&member.id)).expect("designer");
    assert!(rectangular.markers.iter().any(|m| m.id == "reference:width" && m.binding.as_ref().is_some_and(|b| b.path.ends_with(".width"))));
    document.members[0].section_points = vec![model::SectionPoint { id: "p0".into(), y: -0.2, z: -0.3 }, model::SectionPoint { id: "p1".into(), y: 0.2, z: -0.3 }, model::SectionPoint { id: "p2".into(), y: 0.0, z: 0.3 }];
    let general = designer_of(&document).into_iter().find(|d| d.id.ends_with(&member.id));
    assert!(general.is_none_or(|d| d.markers.iter().all(|m| m.id != "reference:width")));
}

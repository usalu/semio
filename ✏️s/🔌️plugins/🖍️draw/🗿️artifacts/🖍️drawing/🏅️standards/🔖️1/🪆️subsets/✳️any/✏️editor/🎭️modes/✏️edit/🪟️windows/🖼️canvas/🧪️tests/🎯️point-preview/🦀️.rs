//! 🧪️ The canvas point-preview membership and movement order share a neutral fixture.
use super::{index_moved_points, SelectedPoints};
use semio_s_artifact_draw_drawing_geometry::editing::PathPoint;
use semio_s_artifact_draw_drawing_editor_interaction::points::parse_point_id;
use semio_s_artifact_draw_drawing_transform::drag_path_points::mutation::DrawingPathPointTarget;

const CURRENT: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const STALE: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn digest(name: &str) -> &str {
    match name {
        "current" => CURRENT,
        "stale" => STALE,
        _ => "invalid",
    }
}

#[test]
fn moved_points_preserve_a_layer_id_spanning_utf8_chunks() {
    let id = "ä".repeat(8192);
    let target = DrawingPathPointTarget { layer_id: id.as_str().into(), index: 4, point: PathPoint::Anchor };
    assert!(target.layer_id.chunks().len() > 1);
    let targets = [target];
    let result = index_moved_points(&targets);
    assert_eq!(result[id.as_str()][0].index, 4);
    assert!(result.get(&id[..id.len() - 2]).is_none());
}

fn point(name: &str) -> PathPoint {
    match name {
        "anchor" => PathPoint::Anchor,
        "control1" => PathPoint::Control1,
        "control2" => PathPoint::Control2,
        _ => panic!("Unknown point {name}"),
    }
}

#[test]
fn point_preview_matches_neutral_order_and_membership() {
    let rows = include_str!("preview.tsv").lines().map(|line| line.split('\t').collect::<Vec<_>>()).collect::<Vec<_>>();
    let ids = rows.iter().filter(|row| row[0] == "selection").map(|row| format!("{}:{}:{}:{}", row[1], digest(row[2]), row[3], row[4])).collect::<Vec<_>>();
    let movements = rows.iter().filter(|row| row[0] == "movement").map(|row| DrawingPathPointTarget {
        layer_id: row[1].into(),
        index: row[3].parse().unwrap(),
        point: point(row[4]),
    }).collect::<Vec<_>>();
    let selected = SelectedPoints::new(&ids);
    let moved = index_moved_points(&movements);
    for row in &rows {
        if row[0] == "query" {
            let id = format!("{}:{}:{}:{}", row[1], digest(row[2]), row[3], row[4]);
            let reference = parse_point_id(&id).unwrap();
            let contains = selected.for_layer(reference.layer_id).is_some_and(|layer| layer.contains(&(reference.geometry, reference.index, reference.point as u8)));
            assert_eq!(contains, row[5] == "true", "{id}");
        } else if row[0] == "order" {
            let expected = row[2].split(',').filter_map(|entry| entry.split_once(':')).map(|(index, role)| (index.parse::<usize>().unwrap(), point(role))).collect::<Vec<_>>();
            let found = moved.get(row[1]).into_iter().flatten().map(|reference| (reference.index, reference.point)).collect::<Vec<_>>();
            assert_eq!(found, expected, "{}", row[1]);
        }
    }
}

use super::*;

fn close(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9
}

#[test]
fn typed_coordinates_resolve_absolute_relative_polar_and_distance_forms() {
    assert!(close(parse_point("3,4", None, None).unwrap(), [3.0, 4.0]));
    assert!(close(parse_point("@3,4", Some([1.0, 1.0]), None).unwrap(), [4.0, 5.0]));
    assert!(close(parse_point("@2<90", Some([1.0, 1.0]), None).unwrap(), [1.0, 3.0]));
    assert!(close(parse_point("2<180", None, None).unwrap(), [-2.0, 0.0]));
    assert!(close(parse_point("5", Some([0.0, 0.0]), Some([3.0, 4.0])).unwrap(), [3.0, 4.0]));
    assert_eq!(parse_point("@1,1", None, None), None);
    assert_eq!(parse_point("a,b", None, None), None);
    assert_eq!(parse_point("5", Some([0.0, 0.0]), Some([0.0, 0.0])), None);
}

#[test]
fn ortho_and_polar_constrain_the_direction() {
    assert_eq!(ortho([0.0, 0.0], [5.0, 1.0]), [5.0, 0.0]);
    assert_eq!(ortho([0.0, 0.0], [1.0, -5.0]), [0.0, -5.0]);
    assert!(close(polar([0.0, 0.0], [10.0, 10.1], 45.0, 0.5).unwrap(), [10.05, 10.05]));
    assert_eq!(polar([0.0, 0.0], [10.0, 4.0], 45.0, 0.5), None);
}

#[test]
fn measurements_of_length_area_and_angle() {
    let square = [[0.0, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
    assert_eq!(path_length(&square[..3]), 7.0);
    assert_eq!(polygon_area(&square), 12.0);
    assert!((angle_between([0.0, 0.0], [1.0, 0.0], [0.0, 1.0]) - 90.0).abs() < 1e-9);
    assert!((angle_between([0.0, 0.0], [0.0, 1.0], [1.0, 0.0]) - 270.0).abs() < 1e-9);
}

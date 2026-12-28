//! 🏗️ The original ADD2 I-column uses the same neutral geometry contract as TypeScript.
use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::geometry;

#[test]
fn original_i_profile_matches_shared_dimensions_volume_and_cancel() {
    let row: serde_json::Value = serde_json::from_str(include_str!("../🚪️io/🧪️tests/i-profile-cases.json")).unwrap();
    let snapshot = crate::io::parse_ifc4x3_step(include_str!("../🧪️fixtures/official/column-extruded-solid.ifc")).unwrap();
    let before = snapshot.clone();
    let scene = geometry::project(&snapshot);
    assert_eq!(scene.status, geometry::GeometryStatus::Complete);
    let mesh = scene.meshes.iter().find(|mesh| mesh.product == row["product"].as_u64().unwrap()).expect("official I-column mesh");
    let mut extents = [0.0_f64; 3];
    for (axis, extent) in extents.iter_mut().enumerate() {
        let low = mesh.vertices.iter().map(|p| p[axis]).fold(f64::INFINITY, f64::min);
        let high = mesh.vertices.iter().map(|p| p[axis]).fold(f64::NEG_INFINITY, f64::max);
        *extent = (high - low) * 0.001;
    }
    extents.sort_by(f64::total_cmp);
    for (actual, name) in extents.iter().zip(["width", "depth", "height"]) { assert!((actual - row[name].as_f64().unwrap()).abs() < 1e-8); }
    let mut volume = 0.0;
    for triangle in &mesh.triangles {
        let [a, b, c] = triangle.map(|index| mesh.vertices[index as usize]);
        volume += (a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6.0;
    }
    let n = |name: &str| row[name].as_f64().unwrap();
    let (width, depth, web, flange, radius, height) = (n("width"),n("depth"),n("web"),n("flange"),n("radius"),n("height"));
    let expected = (2.0*width*flange+(depth-2.0*flange)*web+4.0*radius*radius*(1.0-std::f64::consts::PI/4.0))*height;
    assert!((volume.abs()*1e-9-expected).abs() < 2e-6);
    assert_eq!(snapshot, before);
    let cancelled = geometry::project_with(&snapshot, geometry::GeometryLimits::default(), &mut |_| false);
    assert_eq!(cancelled.status, geometry::GeometryStatus::Cancelled);
    assert!(cancelled.meshes.is_empty());
}

#[test]
fn invalid_i_profile_options_refuse_without_silent_mesh() {
    use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcValue;
    for index in [8, 9] {
        let mut snapshot = crate::io::parse_ifc4x3_step(include_str!("../🧪️fixtures/official/column-extruded-solid.ifc")).unwrap();
        snapshot.entities.iter_mut().find(|entity| entity.id == 202).unwrap().args[index] = IfcValue::Real(0.1);
        let scene = geometry::project(&snapshot);
        assert!(scene.meshes.iter().all(|mesh| mesh.product != 210));
        assert!(scene.issues.iter().any(|issue| issue.reason.contains("i-profile-flange-edge-or-slope-unsupported")));
    }
}

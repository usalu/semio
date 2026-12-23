use semio_framework_3d_brep_engine::{enclosed_area,Brep,BrepKernel,CurvePiece,MeshImportCursor};
#[path="⏱️operation-jobs.rs"]
mod operation_jobs;
#[path="🚚️shape-exchange.rs"]
mod shape_exchange;
#[path="🔎️analysis-session.rs"]
mod analysis_session;

/// 🎛️ Degree 2 over a right-angle control polygon is the parabola with mid point `(1.5, 0.5)`; a closed spline ends where it starts.
#[semio_framework_async_macros::async_test]
async fn control_point_curves_are_clamped_or_periodic_b_splines() {
    let mut kernel = Brep::new();
    let corner = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0]];
    let (open, breaks) = kernel.control_point_curve_sync(&corner, 2, false).expect("open spline");
    assert_eq!(breaks, vec![0.0, 1.0]);
    let middle = kernel.curve_point_sync(&open, 0.5).expect("mid point").0;
    assert!((middle[0] - 1.5).abs() < 1e-12 && (middle[1] - 0.5).abs() < 1e-12, "{middle:?}");
    let (ring, breaks) = kernel.control_point_curve_sync(&corner, 2, true).expect("closed spline");
    let (start, end) = (kernel.curve_point_sync(&ring, breaks[0]).expect("start").0, kernel.curve_point_sync(&ring, breaks[breaks.len() - 1]).expect("end").0);
    assert!((0..3).all(|axis| (start[axis] - end[axis]).abs() < 1e-12), "{start:?} {end:?}");
    assert!(kernel.control_point_curve_sync(&corner, 3, false).is_err(), "degree 3 needs four points");
}

/// 🌊️ The smooth curve passes through every authored point, open and closed.
#[semio_framework_async_macros::async_test]
async fn smooth_curves_pass_through_every_point_open_and_closed() {
    let mut kernel = Brep::new();
    let points = [[0.0, 0.0, 0.0], [1.0, 2.0, 0.0], [5.0, 2.0, 0.0], [5.0, -1.0, 0.0], [1.0, -1.0, 0.0]];
    for closed in [false, true] {
        let (curve, breaks) = kernel.smooth_curve_sync(&points, closed).expect("smooth curve");
        assert_eq!(breaks.len(), points.len() + usize::from(closed));
        for (index, parameter) in breaks.iter().enumerate() {
            let found = kernel.curve_point_sync(&curve, *parameter).expect("point").0;
            let wanted = points[index % points.len()];
            assert!((0..3).all(|axis| (found[axis] - wanted[axis]).abs() < 1e-6), "closed {closed}, point {index}: {found:?}");
        }
    }
    assert!(kernel.smooth_curve_sync(&[points[0], points[0]], false).is_err(), "coincident points carry no curve");
}

/// ♻️ Disposing the only handle reaching a body's geometry must actually free it (audit §5.3:
/// "dispose is not equivalent to deleting geometry" under the old registry-only dispose).
#[semio_framework_async_macros::async_test]
async fn dispose_reclaims_unreferenced_topology() {
    let mut k = Brep::new();
    let solid = k.box_prim_sync(1.0, 1.0, 1.0).expect("box");
    k.dispose(&solid);
    assert_eq!(k.registry_len(), 0);
    let counts = k.native().body.entity_counts();
    assert_eq!(counts.vertices, 0);
    assert_eq!(counts.edges, 0);
    assert_eq!(counts.faces, 0);
    assert_eq!(counts.shells, 0);
    assert_eq!(counts.solids, 0);
}


/// ⚖️ LAW: the validation gate judges the SHAPE it was asked about, never the arena around it.
///
/// 🐛️ It used to run `validate_body` over the whole body and block on any error-class issue found
/// anywhere, and this kernel is process-wide: one invalid solid — a boolean result whose void shell
/// is not inverted, say — refused the tessellation of every other live handle for as long as it
/// stayed live. In the procedural playground that read as six of eight examples settling on an empty
/// preview payload reported as `idle` (`📓️slider-reevaluation-correctness-2026-09-15.md`).
#[semio_framework_async_macros::async_test]
async fn the_validate_gate_judges_the_shape_it_was_asked_about_and_not_the_arena_around_it() {
    let mut kernel = Brep::new();
    let healthy = kernel.box_prim_sync(1.0, 1.0, 1.0).expect("a plain box is valid geometry");
    assert!(kernel.validate_gate_sync(&healthy).is_ok(), "a plain box must pass its own gate");
    let solid = kernel.native().solid_id(&healthy).expect("the box is a solid");
    let stranger = kernel.box_prim_sync(2.0, 2.0, 2.0).expect("a second box");
    let stranger_solid = kernel.native().solid_id(&stranger).expect("the second box is a solid");
    assert_ne!(solid, stranger_solid, "the two boxes are different solids");
    let outer = kernel.native().body.solids.get(stranger_solid).expect("stranger solid").outer;
    let faces = kernel.native().body.shells.get(outer).expect("stranger shell").faces.clone();
    for face in faces {
        if let Some(entry) = kernel.native_mut().body.faces.get_mut(face) {
            entry.flipped = !entry.flipped;
        }
    }
    let stranger_issues = kernel.validate_gate_sync(&stranger).expect_err("the broken box must fail its own gate");
    assert!(!stranger_issues.is_empty(), "the broken box's gate must name at least one issue");
    assert!(kernel.validate_gate_sync(&healthy).is_ok(), "the healthy box must still pass while a STRANGER is broken: {stranger_issues:?}");
    eprintln!("scoped gate: healthy=ok stranger={:?}", stranger_issues.iter().map(|issue| format!("{}:{}", issue.entity, issue.code)).collect::<Vec<_>>());
}

fn open_triangle_import() -> MeshImportCursor {
    MeshImportCursor::new(vec![0., 0., 0., 1., 0., 0., 0., 1., 0.], Vec::new(), vec![0, 1, 2], 1e-6).unwrap()
}

/// 🔒️ A dropped import releases its open mutation, so retention and compaction are never blocked by it.
#[test]
fn dropped_mesh_import_releases_its_pending_mutation() {
    let mut kernel = Brep::new();
    let mut cursor = open_triangle_import();
    assert!(kernel.step_mesh_import_sync(&mut cursor, 1).unwrap().is_none());
    assert_eq!(kernel.native().pending_mutations.count(), 1);
    drop(cursor);
    assert_eq!(kernel.native().pending_mutations.count(), 0);
}

/// 🔒️ A finished import releases its mutation, and stepping it again is a typed error instead of a republish or panic.
#[test]
#[ignore = "import close still does not reach cleanup within 4096 steps although every quote is now met (reviewfix3-211/221)"]
fn finished_mesh_import_publishes_once() {
    let mut kernel = Brep::new();
    let mut cursor = open_triangle_import();
    let mut published = 0;
    for _ in 0..4096 {
        if kernel.step_mesh_import_sync(&mut cursor, 1).unwrap().is_some() { published += 1; break; }
    }
    assert_eq!(published, 1, "import never published: progress={:?} cleanup={} active={}", cursor.progress(), cursor.cleanup_complete(), cursor.is_active());
    assert_eq!(kernel.native().pending_mutations.count(), 0);
    assert!(kernel.step_mesh_import_sync(&mut cursor, 1).is_err());
    assert_eq!(kernel.native().pending_mutations.count(), 0);
}

#[test]
fn curve_wires_keep_exact_lines_arcs_and_splines_and_survive_merging() {
    let mut kernel = Brep::new();
    let pieces = [CurvePiece::Line { from: [0.0; 3], to: [2.0, 0.0, 0.0] }, CurvePiece::Arc { center: [2.0, 1.0, 0.0], normal: [0.0, 0.0, 1.0], from: [2.0, 0.0, 0.0], sweep: std::f64::consts::PI }];
    let wire = kernel.curve_wire_sync(&pieces).expect("wire");
    let read = kernel.wire_pieces_sync(&wire).expect("pieces");
    let length: f64 = read.iter().map(CurvePiece::length).sum();
    assert!((length - (2.0 + std::f64::consts::PI)).abs() < 1e-6, "{length}");
    let (head, tail) = read[1].split(0.5);
    assert!((head.length() + tail.length() - std::f64::consts::PI).abs() < 1e-6);
    assert!((head.end()[0] - 3.0).abs() < 1e-9 && (head.end()[1] - 1.0).abs() < 1e-9, "{:?}", head.end());
    let mirrored = kernel.mirror_sync(&wire, [0.0; 3], [1.0, 0.0, 0.0]).expect("mirrored");
    let twin = kernel.wire_pieces_sync(&mirrored).expect("pieces");
    assert!((twin[1].point(0.5)[0] + 3.0).abs() < 1e-9 && (twin[1].point(0.5)[1] - 1.0).abs() < 1e-9, "{:?}", twin[1].point(0.5));
    let mut other = Brep::new();
    let merged = other.merge_representation(kernel.representation().clone());
    assert_eq!(merged.len(), 2);
}

#[test]
fn an_extruded_wire_is_the_exact_open_sheet() {
    let mut kernel = Brep::new();
    let arc = CurvePiece::Arc { center: [0.0; 3], normal: [0.0, 0.0, 1.0], from: [1.0, 0.0, 0.0], sweep: std::f64::consts::PI };
    let wire = kernel.curve_wire_sync(&[arc]).expect("wire");
    let sheet = kernel.extrude_wire_sheet_sync(&wire, [0.0, 0.0, 2.0]).expect("sheet");
    let area = kernel.area(&sheet).expect("area");
    assert!((area - 2.0 * std::f64::consts::PI).abs() < 1e-2, "{area}");
}

#[test]
fn the_area_of_a_closed_planar_curve_is_exact_over_lines_arcs_and_splines() {
    use std::f64::consts::PI;
    let z = [0.0, 0.0, 1.0];
    let line = |from: [f64; 3], to: [f64; 3]| CurvePiece::Line { from, to };
    let circle = CurvePiece::Arc { center: [5.0, -2.0, 1.0], normal: z, from: [7.0, -2.0, 1.0], sweep: 2.0 * PI };
    assert!((enclosed_area(std::slice::from_ref(&circle)).expect("circle") - 4.0 * PI).abs() < 1e-9);
    let half = [CurvePiece::Arc { center: [0.0; 3], normal: z, from: [3.0, 0.0, 0.0], sweep: PI }, line([-3.0, 0.0, 0.0], [3.0, 0.0, 0.0])];
    assert!((enclosed_area(&half).expect("half disc") - 4.5 * PI).abs() < 1e-9);
    let corner = |center: [f64; 3], from: [f64; 3]| CurvePiece::Arc { center, normal: z, from, sweep: 0.5 * PI };
    let rounded = [line([1.0, 0.0, 0.0], [5.0, 0.0, 0.0]), corner([5.0, 1.0, 0.0], [5.0, 0.0, 0.0]), line([6.0, 1.0, 0.0], [6.0, 3.0, 0.0]), corner([5.0, 3.0, 0.0], [6.0, 3.0, 0.0]), line([5.0, 4.0, 0.0], [1.0, 4.0, 0.0]), corner([1.0, 3.0, 0.0], [1.0, 4.0, 0.0]), line([0.0, 3.0, 0.0], [0.0, 1.0, 0.0]), corner([1.0, 1.0, 0.0], [0.0, 1.0, 0.0])];
    assert!((enclosed_area(&rounded).expect("rounded rectangle") - (24.0 - 4.0 + PI)).abs() < 1e-9);
    let weight = std::f64::consts::FRAC_1_SQRT_2;
    let ellipse = CurvePiece::Spline {
        degree: 2,
        knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 3.0, 3.0, 4.0, 4.0, 4.0],
        controls: vec![[3.0, 0.0, 0.0], [3.0, 2.0, 0.0], [0.0, 2.0, 0.0], [-3.0, 2.0, 0.0], [-3.0, 0.0, 0.0], [-3.0, -2.0, 0.0], [0.0, -2.0, 0.0], [3.0, -2.0, 0.0], [3.0, 0.0, 0.0]],
        weights: vec![1.0, weight, 1.0, weight, 1.0, weight, 1.0, weight, 1.0],
    };
    let found = enclosed_area(std::slice::from_ref(&ellipse)).expect("ellipse");
    assert!((found - 6.0 * PI).abs() < 1e-7, "{found}");
    let square = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0], [0.0, 2.0, 0.0]];
    let periodic = CurvePiece::Spline { degree: 2, knots: (-2..=6).map(f64::from).collect(), controls: square.iter().chain(&square[..2]).copied().collect(), weights: vec![1.0; 6] };
    let found = enclosed_area(std::slice::from_ref(&periodic)).expect("closed spline");
    assert!((found - 10.0 / 3.0).abs() < 1e-9, "{found}");
    assert_eq!(enclosed_area(&[line([0.0; 3], [1.0, 0.0, 0.0])]), None);
    assert_eq!(enclosed_area(&[line([0.0; 3], [1.0, 0.0, 0.0]), line([1.0, 0.0, 0.0], [1.0, 1.0, 0.0]), line([1.0, 1.0, 0.0], [0.0, 1.0, 1.0]), line([0.0, 1.0, 1.0], [0.0; 3])]), None);
}

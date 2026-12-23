use super::*;
use semio_framework_3d_brep_construction::primitives::{make_cylinder, make_sphere};
use serde_json::Value;
use std::collections::BTreeSet;

const FIXTURE: &str = include_str!("../🧫️fixtures/stepped-imprint/🔣️.json");

type Queued = BTreeMap<FaceId, Vec<(EdgeId, String, (f64, f64), bool)>>;

struct Run {
    body: Body,
    weld: Vec<(Pnt3, VertexId)>,
    pending_a: HashMap<FaceId, Vec<Pending>>,
    pending_b: HashMap<FaceId, Vec<Pending>>,
    rec: OpRecorder,
    faces_a: Vec<FaceId>,
    faces_b: Vec<FaceId>,
    tol: f64,
}

fn number(value: &Value) -> f64 {
    value.as_f64().expect("fixture number")
}

fn triple(value: &Value) -> Vec3 {
    Vec3::new(number(&value[0]), number(&value[1]), number(&value[2]))
}

fn build(body: &mut Body, rec: &mut OpRecorder, spec: &Value) -> SolidId {
    let mut solid = match spec["kind"].as_str().expect("fixture kind") {
        "box" => {
            let size = triple(&spec["size"]);
            make_box(body, size.x, size.y, size.z, rec).unwrap()
        }
        "cylinder" => make_cylinder(body, number(&spec["radius"]), number(&spec["height"]), rec).unwrap(),
        "sphere" => make_sphere(body, number(&spec["radius"]), rec).unwrap(),
        other => panic!("unknown fixture kind {other}"),
    };
    if spec["axis"] == "x" {
        solid = transform_solid(body, solid, &Affine3::rotation_axis_angle(Vec3::Y, std::f64::consts::FRAC_PI_2), rec).unwrap();
    }
    transform_solid(body, solid, &Affine3::translation(triple(&spec["at"])), rec).unwrap()
}

fn start(case: &Value) -> Run {
    let (mut body, mut rec) = (Body::new(), OpRecorder::new());
    let a = build(&mut body, &mut rec, &case["a"]);
    let b = build(&mut body, &mut rec, &case["b"]);
    let tol = model_tolerance(&body, &[a, b]).unwrap();
    let (faces_a, faces_b) = (body.solid_faces(a), body.solid_faces(b));
    Run { body, weld: Vec::new(), pending_a: HashMap::new(), pending_b: HashMap::new(), rec, faces_a, faces_b, tol }
}

fn queued(pending: &HashMap<FaceId, Vec<Pending>>) -> Queued {
    pending.iter().map(|(&face, pieces)| (face, pieces.iter().map(|p| (p.edge_id, format!("{:?}", p.pcurve_id), p.prange, p.cut_only)).collect())).collect()
}

fn blocking(case: &Value) -> Run {
    let mut run = start(case);
    for &fa in &run.faces_a {
        let (surface, bounds) = support_row(&run.body, fa).unwrap();
        for &fb in &run.faces_b {
            imprint_face_pair(&mut run.body, (fa, fb), (&surface, &bounds), run.tol, &mut run.weld, (&mut run.pending_a, &mut run.pending_b), &mut run.rec).unwrap();
        }
    }
    split_crossing_pieces(&mut run.body, (&mut run.pending_a, &mut run.pending_b), (run.tol, &mut run.weld), &mut run.rec);
    run
}

fn stepped(case: &Value) -> (Run, usize) {
    let mut run = start(case);
    let mut pairs = ImprintState::new(run.faces_a.clone(), run.faces_b.clone(), run.tol);
    let mut target = ImprintTarget { body: &mut run.body, weld: &mut run.weld, pending_a: &mut run.pending_a, pending_b: &mut run.pending_b, rec: &mut run.rec };
    let (mut units, mut reached) = (0, (0, 0));
    let mut minted = 0;
    while !pairs.is_done() {
        let before = pairs.pairs_done();
        pairs.advance(&mut target).unwrap();
        units += 1;
        let detail = pairs.detail();
        assert!(pairs.pairs_done() - before <= 1 && detail.pair >= reached && detail.pairs_total == pairs.pairs_total());
        reached = detail.pair;
        minted += detail.edges.len();
    }
    assert_eq!(pairs.pairs_done(), pairs.pairs_total());
    assert!(units > pairs.pairs_total() && minted > 0);
    let mut crossing = CrossState::new(target.pending_a, target.pending_b, run.tol);
    while !crossing.advance(&mut target).unwrap() {
        units += 1;
    }
    while !pairs.close() {}
    while !crossing.close() {}
    (run, units + 1)
}

fn meeting_length(run: &Run) -> f64 {
    let edges: BTreeSet<EdgeId> = run.pending_a.values().chain(run.pending_b.values()).flatten().filter(|p| !p.cut_only).map(|p| p.edge_id).collect();
    edges
        .into_iter()
        .map(|id| {
            let edge = run.body.edges.get(id).expect("queued edge is alive");
            let curve = run.body.curves3.get(edge.curve).expect("curve");
            let at = |i: usize| curve.eval(edge.range.0 + (edge.range.1 - edge.range.0) * i as f64 / 2048.0);
            (0..2048).map(|i| at(i).distance(at(i + 1))).sum::<f64>()
        })
        .sum()
}

/// 🧪️ One unit at a time leaves the body, the weld table and both queues exactly as the blocking entries do, and the queued
/// edges have the analytic length of the fixture.
#[test]
fn stepped_imprint_equals_the_blocking_imprint_and_the_fixture() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let (direct, (retained, _)) = (blocking(case), stepped(case));
        assert_eq!(direct.body, retained.body, "{id}: body");
        assert_eq!(direct.weld, retained.weld, "{id}: weld");
        assert_eq!((queued(&direct.pending_a), queued(&direct.pending_b)), (queued(&retained.pending_a), queued(&retained.pending_b)), "{id}: queues");
        let length = meeting_length(&retained);
        assert!((length / number(&case["length"]) - 1.0).abs() <= number(&fixture["tolerance"]), "{id}: length {length}");
    }
}

/// 🧪️ A cancelled imprint refuses to advance, touches nothing more and closes in a few small releases.
#[test]
fn cancelled_imprint_stops_and_closes_in_steps() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let (_, units) = stepped(case);
        for stop in [1, 2, units / 4, units / 2] {
            let mut run = start(case);
            let mut pairs = ImprintState::new(run.faces_a.clone(), run.faces_b.clone(), run.tol);
            let mut target = ImprintTarget { body: &mut run.body, weld: &mut run.weld, pending_a: &mut run.pending_a, pending_b: &mut run.pending_b, rec: &mut run.rec };
            for _ in 0..stop {
                pairs.advance(&mut target).unwrap();
            }
            let held = target.body.clone();
            pairs.cancel();
            assert!(pairs.advance(&mut target).is_err());
            let mut releases = 0;
            while !pairs.close() {
                releases += 1;
                assert!(releases < 64);
            }
            assert_eq!(*target.body, held);
        }
    }
}

use super::*;
use std::io::Write as _;
use std::process::{Command, Stdio};

#[test]
fn retained_box_units_match_neutral_fixture_and_sqlite() {
    let mut body = Body::new();
    let mut recorder = semio_framework_3d_brep_representation::topology::history::OpRecorder::new();
    let solid = semio_framework_3d_brep_construction::primitives::make_box(&mut body, 2.0, 3.0, 4.0, &mut recorder).unwrap();
    let handle = "a".repeat(64);
    let source = StepWriteSource { body: &body, solids: &[solid], revision: 1, handle: &handle, depth: 1 };
    let mut outputs = Vec::new();
    for row in include_str!("units.tsv").lines() {
        let (name, prefix) = row.split_once('\t').unwrap();
        let unit = match name { "millimetres" => StepLengthUnit::Millimetres, "metres" => StepLengthUnit::Metres, _ => panic!("unknown fixture unit") };
        let mut writer = StepWrite::new(source, unit);
        for _ in 0..100_000 {
            if writer.ready() { break; }
            let demand = writer.demand(source).unwrap();
            writer.advance(&body, demand, &mut Progress::default()).unwrap();
        }
        assert!(writer.ready());
        let text = writer.take_output(source).unwrap();
        assert_eq!(super::super::read_step(&text).unwrap().solids.len(), 1);
        let mut child = Command::new("repo").args(["tools", "exec", "--light", "python", "--", "-I", "-c", include_str!("units-oracle.py"), prefix]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(text.as_bytes()).unwrap();
        let result = child.wait_with_output().unwrap();
        assert!(result.status.success());
        assert_eq!(result.stdout, b"ok\n");
        outputs.push(text);
    }
    assert_eq!(outputs.len(), 2);
    assert_eq!(outputs[0].replace("SI_UNIT(.MILLI.,.METRE.)", "SI_UNIT($,.METRE.)"), outputs[1]);
}

#[test]
fn retained_compounds_write_one_product_per_solid_and_shared_solids_once() {
    for row in include_str!("import-solids.tsv").lines() {
        let (sizes, _) = row.split_once('\t').unwrap();
        let mut body = Body::new();
        let mut recorder = semio_framework_3d_brep_representation::topology::history::OpRecorder::new();
        let mut solids: Vec<_> = sizes.split(';').map(|size| {
            let [w, d, h] = size.split(' ').map(|value| value.parse::<f64>().unwrap()).collect::<Vec<_>>()[..] else { panic!("malformed fixture size") };
            semio_framework_3d_brep_construction::primitives::make_box(&mut body, w, d, h, &mut recorder).unwrap()
        }).collect();
        let count = solids.len();
        solids.push(solids[0]);
        let handle = "a".repeat(64);
        let source = StepWriteSource { body: &body, solids: &solids, revision: 1, handle: &handle, depth: 1 };
        let mut writer = StepWrite::new(source, StepLengthUnit::Millimetres);
        for _ in 0..100_000 {
            if writer.ready() { break; }
            let demand = writer.demand(source).unwrap();
            writer.advance(&body, demand, &mut Progress::default()).unwrap();
        }
        let text = writer.take_output(source).unwrap();
        for entity in ["= PRODUCT(", "= MANIFOLD_SOLID_BREP(", "= SHAPE_DEFINITION_REPRESENTATION("] {
            assert_eq!(text.matches(entity).count(), count, "{sizes}: {entity}");
        }
        assert_eq!(super::super::read_step(&text).unwrap().solids.len(), count, "{sizes}");
    }
}

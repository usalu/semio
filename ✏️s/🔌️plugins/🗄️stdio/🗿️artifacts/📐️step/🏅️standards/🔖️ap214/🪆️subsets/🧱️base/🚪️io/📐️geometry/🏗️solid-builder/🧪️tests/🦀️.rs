use super::*;
use std::fmt::Write as _;
use semio_framework_3d_brep_construction::primitives::make_box;

#[semio_framework_async_macros::async_test]
async fn read_step_takes_coedge_orientation_from_its_declared_slot() {
    let mut body = Body::new();
    let solid = make_box(&mut body, 2.0, 3.0, 4.0, &mut OpRecorder::new()).unwrap();
    let text = write_step(&body, &[solid]).unwrap();
    let baseline = read_step(&text).unwrap();
    let expected: Vec<_> = baseline.coedges.iter().map(|(_, edge)| (edge.edge, edge.forward)).collect();
    assert!(expected.iter().any(|(_, forward)| *forward));
    assert!(expected.iter().any(|(_, forward)| !*forward));

    for row in include_str!("orientations.tsv").lines() {
        let [name, label, replacement, expected_status] = row.split('\t').collect::<Vec<_>>()[..] else {
            panic!("malformed orientation fixture");
        };
        let mut edited = String::new();
        let mut changed = 0;
        for line in text.lines() {
            if let Some((prefix, attrs)) = line.split_once("ORIENTED_EDGE('',") {
                changed += 1;
                let attrs = if replacement.is_empty() {
                    attrs.to_string()
                } else {
                    let (endpoints, _) = attrs.rsplit_once(',').unwrap();
                    format!("{endpoints}, {replacement});")
                };
                writeln!(edited, "{prefix}ORIENTED_EDGE({label},{attrs}").unwrap();
            } else {
                writeln!(edited, "{line}").unwrap();
            }
        }
        assert_eq!(changed, expected.len(), "{name}");
        let read = read_step(&edited);
        if expected_status == "refused" {
            assert!(matches!(read, Err(StepError::Syntax(message)) if message.contains("orientation")), "{name}");
        } else {
            let actual: Vec<_> = read.unwrap().coedges.iter().map(|(_, edge)| (edge.edge, edge.forward)).collect();
            assert_eq!(actual, expected, "{name}");
        }
    }
}

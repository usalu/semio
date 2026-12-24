//! 🔀️ The 2D CAD byte API over the shared fixture, judged by the third-party `dxf` and `ruststep` readers.

use super::*;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_cad::io::SemioCadFormat;
use semio_s_artifact_stdio_semio_cad::schema::snapshot::{CadEntity, CadEntityRecord, CadLayer, SemioCadSnapshot, STDIO_SEMIOCAD_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_cad_import::decode_cad;

fn fixture() -> SemioCadSnapshot {
    let value: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔀️bytes/🔣️.json")).expect("fixture");
    let point = |value: &serde_json::Value| SemioPoint2 { x: value[0].as_f64().expect("x"), y: value[1].as_f64().expect("y") };
    let layer = value["layer"].as_str().expect("layer").to_string();
    let lines = value["lines"].as_array().expect("lines").iter().map(|line| CadEntity::Line { a: point(&line[0]), b: point(&line[1]) });
    let circles = value["circles"].as_array().expect("circles").iter().map(|circle| CadEntity::Circle { center: point(&circle[0]), radius: circle[1].as_f64().expect("radius") });
    let entities = lines.chain(circles).enumerate().map(|(index, entity)| CadEntityRecord { handle: format!("{:X}", index + 1), layer: layer.clone(), entity }).collect();
    SemioCadSnapshot { schema: STDIO_SEMIOCAD_DOCUMENT_SCHEMA.into(), layers: vec![CadLayer { name: layer, color_index: 7, line_type: "CONTINUOUS".into(), visible: true }], blocks: Vec::new(), entities }
}

fn geometry(cad: &SemioCadSnapshot) -> Vec<&CadEntity> {
    cad.entities.iter().map(|record| &record.entity).collect()
}

#[test]
fn every_format_round_trips_lines_and_circles_without_loss() {
    let cad = fixture();
    for format in [SemioCadFormat::Dxf, SemioCadFormat::Dwg, SemioCadFormat::Step] {
        let written = encode_cad(&cad, format).expect("encode");
        assert!(written.notices.is_empty(), "{format:?}: {:?}", written.notices);
        let read = decode_cad(&written.value, format).expect("decode");
        assert_eq!(geometry(&read.value), geometry(&cad), "{format:?}");
    }
}

#[test]
fn the_dxf_crate_reads_the_same_lines_and_circles() {
    let bytes = encode_cad(&fixture(), SemioCadFormat::Dxf).expect("encode").value;
    let drawing = dxf::Drawing::load(&mut bytes.as_slice()).expect("third-party reader accepts the file");
    let (mut lines, mut circles) = (0, 0);
    for entity in drawing.entities() {
        assert_eq!(entity.common.layer, "walls");
        match entity.specific {
            dxf::entities::EntityType::Line(_) => lines += 1,
            dxf::entities::EntityType::Circle(ref circle) => {
                assert_eq!((circle.center.x, circle.center.y, circle.radius), (2.0, 1.0, 0.5));
                circles += 1;
            }
            ref other => panic!("unexpected entity {other:?}"),
        }
    }
    assert_eq!((lines, circles), (2, 1));
}

#[test]
fn ruststep_reads_the_step_export() {
    let bytes = encode_cad(&fixture(), SemioCadFormat::Step).expect("encode").value;
    let exchange = ruststep::parser::parse(std::str::from_utf8(&bytes).expect("utf-8")).expect("third-party reader accepts the file");
    assert!(exchange.data.iter().any(|section| !section.entities.is_empty()));
}

use super::*;
use crate::standards::v_r12::subsets::any::io::text::snapshot::entity_codec::{dec_dxf_entity, enc_dxf_entity};
use crate::standards::v_r12::subsets::any::io::text::snapshot::{parse_dxf_document, print_dxf_document};
use serde_json::Value;

const BEFORE: &str = include_str!("../../../../../../🧪️tests/🧫️fixtures/🆕️modern-entities/⬅️before.dxf");
const EXPECTED: &str = include_str!("../../../../../../🧪️tests/🧫️fixtures/🆕️modern-entities/🔣️expected.json");

fn numbers(value: &Value) -> Vec<f64> {
    value.as_array().expect("array").iter().map(|n| n.as_f64().expect("number")).collect()
}

fn points(value: &Value) -> Vec<[f64; 3]> {
    value.as_array().expect("array").iter().map(|p| numbers(p).try_into().expect("point")).collect()
}

fn indices(value: &Value) -> Vec<Vec<usize>> {
    value.as_array().expect("array").iter().map(|face| numbers(face).into_iter().map(|n| n as usize).collect()).collect()
}

#[test]
fn an_r2000_file_reads_into_the_typed_entities() {
    let expected: Value = serde_json::from_str(EXPECTED).expect("expected");
    let document = parse_dxf_document(BEFORE).expect("parse");
    assert_eq!(document.entities.iter().map(DxfEntity::kind_name).collect::<Vec<_>>(), expected["kinds"].as_array().unwrap().iter().map(|k| k.as_str().unwrap()).collect::<Vec<_>>());
    assert!(document.entities.iter().all(|e| e.layer() == expected["layer"].as_str().unwrap()));
    assert_eq!(document.tables.layers[0].name, "walls");
    let [DxfEntity::LwPolyline(lw), DxfEntity::Ellipse(ellipse), DxfEntity::Spline(spline), DxfEntity::MText(mtext), DxfEntity::Face3d(face), DxfEntity::Point(point), DxfEntity::Mesh(mesh), DxfEntity::PolyfaceMesh(polyface), DxfEntity::Other(hatch)] = &document.entities[..] else { panic!("{:?}", document.entities) };
    assert_eq!((lw.closed, lw.elevation), (true, expected["lwPolyline"]["elevation"].as_f64().unwrap()));
    assert_eq!(lw.vertices.iter().map(|v| [v.x, v.y, v.bulge]).collect::<Vec<_>>(), points(&expected["lwPolyline"]["vertices"]));
    assert!(lw.unknown_group_codes.iter().any(|(code, _)| *code == 1001));
    assert_eq!((ellipse.center.to_vec(), ellipse.major_axis.to_vec(), ellipse.ratio, ellipse.end_param), (numbers(&expected["ellipse"]["center"]), numbers(&expected["ellipse"]["majorAxis"]), 0.5, expected["ellipse"]["endParam"].as_f64().unwrap()));
    assert_eq!((spline.degree, spline.flags, spline.knots.clone()), (2, 8, numbers(&expected["spline"]["knots"])));
    assert_eq!(spline.control_points, points(&expected["spline"]["controlPoints"]));
    assert_eq!(spline.sample(2)[1].to_vec(), numbers(&expected["spline"]["midpoint"]));
    assert_eq!((mtext.height, mtext.width, mtext.rotation), (2.0, 20.0, 30.0));
    assert_eq!(mtext.plain_text(), expected["mtext"]["plainText"].as_str().unwrap());
    assert_eq!((face.points.to_vec(), face.invisible_edges), (points(&expected["face3d"]["points"]), 1));
    assert_eq!(point.position.to_vec(), numbers(&expected["point"]));
    assert_eq!((mesh.vertices.clone(), mesh.faces.clone()), (points(&expected["mesh"]["vertices"]), indices(&expected["mesh"]["faces"])));
    assert_eq!((mesh.edges.clone(), mesh.creases.clone()), (vec![[0, 1]], numbers(&expected["mesh"]["creases"])));
    assert_eq!((polyface.vertices.clone(), polyface.faces.clone()), (points(&expected["polyface"]["vertices"]), indices(&expected["polyface"]["faces"])));
    assert_eq!(polyface.hidden_edges, vec![4, 0]);
    assert_eq!(hatch.kind, "HATCH");
}

#[test]
fn printing_and_reading_again_keeps_the_document() {
    let document = parse_dxf_document(BEFORE).expect("parse");
    let text = print_dxf_document(&document);
    assert!(text.is_ascii(), "R2000 is not UTF-8");
    assert_eq!(parse_dxf_document(&text).expect("parse again"), document);
    for entity in &document.entities {
        assert_eq!(&dec_dxf_entity(&enc_dxf_entity(entity)).expect("decode"), entity);
    }
}

#[test]
fn new_entities_raise_the_stated_version() {
    let ellipse = DxfEntity::Ellipse(DxfEllipse { major_axis: [1.0, 0.0, 0.0], ratio: 0.5, end_param: 1.0, normal: [0.0, 0.0, 1.0], layer: "0".into(), ..DxfEllipse::default() });
    let text = print_dxf_document(&DxfSnapshot { entities: vec![ellipse.clone()], ..DxfSnapshot::default() });
    let document = parse_dxf_document(&text).expect("parse");
    assert_eq!(version(&document.header_vars), Some("AC1015"));
    assert_eq!(document.entities, vec![ellipse]);
}

#[test]
fn an_independent_reader_reads_the_written_file() {
    use dxf::entities::EntityType;
    let text = print_dxf_document(&parse_dxf_document(BEFORE).expect("parse"));
    let drawing = dxf::Drawing::load(&mut text.as_bytes()).expect("dxf-rs reads the output");
    let entities: Vec<&EntityType> = drawing.entities().map(|e| &e.specific).collect();
    let [EntityType::LwPolyline(lw), EntityType::Ellipse(ellipse), EntityType::Spline(spline), EntityType::MText(mtext), EntityType::Face3D(face), EntityType::ModelPoint(point), EntityType::Polyline(polyface)] = &entities[..] else { panic!("{entities:?}") };
    assert_eq!(lw.vertices.iter().map(|v| (v.x, v.y, v.bulge)).collect::<Vec<_>>(), [(0.0, 0.0, 1.0), (10.0, 0.0, 0.0), (10.0, 5.0, 0.0)]);
    assert_eq!((ellipse.center.x, ellipse.major_axis.x, ellipse.minor_axis_ratio), (1.0, 4.0, 0.5));
    assert_eq!((spline.degree_of_curve, spline.control_points.len(), spline.knot_values.len()), (2, 3, 6));
    assert!(mtext.text.contains("che") && mtext.rotation_angle == 30.0, "{mtext:?}");
    assert_eq!((face.fourth_corner.y, face.fourth_corner.z), (1.0, 2.0));
    assert_eq!((point.location.x, point.location.y, point.location.z), (7.0, 8.0, 9.0));
    assert_eq!(polyface.vertices().count(), 6);
}

#[test]
fn the_output_of_an_independent_writer_reads_into_the_typed_entities() {
    use dxf::entities::{Entity, EntityType};
    let mut drawing = dxf::Drawing::new();
    drawing.header.version = dxf::enums::AcadVersion::R2000;
    let mut lw = dxf::entities::LwPolyline::default();
    lw.vertices = vec![dxf::LwPolylineVertex { x: 1.0, y: 2.0, bulge: 0.5, ..Default::default() }, dxf::LwPolylineVertex { x: 3.0, y: 4.0, ..Default::default() }];
    let ellipse = dxf::entities::Ellipse { center: dxf::Point::new(1.0, 1.0, 0.0), major_axis: dxf::Vector::new(2.0, 0.0, 0.0), minor_axis_ratio: 0.25, start_parameter: 0.0, end_parameter: 1.5, ..Default::default() };
    let mtext = dxf::entities::MText { insertion_point: dxf::Point::new(5.0, 6.0, 0.0), initial_text_height: 2.5, text: "a\\Pb".into(), ..Default::default() };
    for specific in [EntityType::LwPolyline(lw), EntityType::Ellipse(ellipse), EntityType::MText(mtext)] {
        drawing.add_entity(Entity::new(specific));
    }
    let mut bytes = Vec::new();
    drawing.save(&mut bytes).expect("dxf-rs writes");
    let document = parse_dxf_document(std::str::from_utf8(&bytes).expect("utf-8")).expect("parse");
    let [DxfEntity::LwPolyline(lw), DxfEntity::Ellipse(ellipse), DxfEntity::MText(mtext)] = &document.entities[..] else { panic!("{:?}", document.entities) };
    assert_eq!(lw.vertices.iter().map(|v| (v.x, v.y, v.bulge)).collect::<Vec<_>>(), [(1.0, 2.0, 0.5), (3.0, 4.0, 0.0)]);
    assert_eq!((ellipse.center, ellipse.ratio, ellipse.end_param), ([1.0, 1.0, 0.0], 0.25, 1.5));
    assert_eq!((mtext.position, mtext.height, mtext.plain_text().as_str()), ([5.0, 6.0, 0.0], 2.5, "a\nb"));
}

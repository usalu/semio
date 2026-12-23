//! 🧪️ Every fixture obeys the shared card laws; areas, line ends and arrow heads are checked against their closed forms.

use super::*;
use laws::{check_case, check_entry, check_refused, rasterize, svg, BoxServices};

fn draw(size: [f64; 2], content: &str) -> CardDrawing {
    check_case(&ENTRY, size, content, None, &BoxServices, 0.0)
}

fn paths(nodes: &[CardNode]) -> Vec<&CardPath> {
    nodes.iter().flat_map(|node| match node {
        CardNode::Path(path) => vec![path],
        CardNode::Group { children, .. } => paths(children),
        CardNode::Image(_) => Vec::new(),
    }).collect()
}

fn points(path: &CardPath) -> Vec<CardPoint> {
    path.segments.iter().flat_map(CardSegment::points).collect()
}

fn close(left: &[CardPoint], right: &[CardPoint]) {
    assert!(left.len() == right.len() && left.iter().zip(right).all(|(a, b)| (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9), "{left:?} {right:?}");
}

fn write(name: &str, drawing: &CardDrawing) {
    if let Some(folder) = std::env::var_os("SEMIO_CARD_SVG") {
        std::fs::write(std::path::Path::new(&folder).join(format!("shape {name}.svg")), svg(drawing)).unwrap();
    }
}

#[test]
fn shapes_obey_the_card_laws() {
    check_entry(&ENTRY);
    for (name, content) in CardContent::parse(include_str!("../🧫️fixtures/🔣️cases.json").trim()).unwrap().iter() {
        let CardValue::Text(content) = content else { panic!("{name}") };
        write(name, &draw([160.0, 120.0], content));
    }
}

#[test]
fn areas_match_their_closed_forms() {
    let corners = 1.0 - (8.0f64 * 8.0 + 24.0 * 24.0 + 40.0 * 40.0) * (1.0 - PI / 4.0) / 10_000.0;
    for (content, expected) in [
        ("\"shape\":\"ellipse\"", PI / 4.0),
        ("\"shape\":\"rectangle\"", 1.0),
        ("\"shape\":\"polygon\",\"corners\":6", 6.0 * (TAU / 6.0).sin() / 8.0),
        ("\"shape\":\"star\",\"corners\":6", 6.0 * 0.4 * (TAU / 12.0).sin() / 4.0),
        ("\"shape\":\"rectangle\",\"separateCorners\":true,\"radiusTopLeft\":8,\"radiusTopRight\":24,\"radiusBottomLeft\":40", corners),
    ] {
        let raster = rasterize(&draw([100.0, 100.0], &format!("{{\"fill\":\"#000000ff\",\"strokeWidth\":0,{content}}}")), 100);
        let area = 1.0 - f64::from(raster.iter().sum::<f32>()) / raster.len() as f64;
        assert!((area - expected).abs() < 0.004, "{content}: {area} {expected}");
    }
}

#[test]
fn oversized_corner_radii_shrink_together() {
    let drawing = draw([100.0, 50.0], r#"{"radiusTopLeft":80,"radiusTopRight":20,"separateCorners":true,"shape":"rectangle","strokeWidth":0}"#);
    let outline = points(paths(&drawing.nodes)[0]);
    close(&[outline[0]], &[[50.0, 0.0]]);
    close(&[outline[1]], &[[87.5, 0.0]]);
}

#[test]
fn lines_end_inside_the_card_by_their_cap() {
    for (content, from, to) in [
        (r#""direction":"horizontal""#, [0.0, 50.0], [200.0, 50.0]),
        (r#""direction":"vertical""#, [100.0, 0.0], [100.0, 100.0]),
        (r#""direction":"horizontal","cap":"round""#, [5.0, 50.0], [195.0, 50.0]),
        (r#""direction":"vertical","cap":"square""#, [100.0, 5.0], [100.0, 95.0]),
        (r#""direction":"falling","cap":"round""#, [5.0, 5.0], [195.0, 95.0]),
        (r#""direction":"rising","cap":"round""#, [5.0, 95.0], [195.0, 5.0]),
    ] {
        let drawing = draw([200.0, 100.0], &format!("{{\"shape\":\"line\",\"strokeWidth\":10,{content}}}"));
        close(&points(paths(&drawing.nodes)[0]), &[from, to]);
    }
    let drawing = draw([200.0, 100.0], r#"{"direction":"falling","shape":"line","strokeWidth":10}"#);
    let ends = points(paths(&drawing.nodes)[0]);
    let along = [(ends[1][0] - ends[0][0]), (ends[1][1] - ends[0][1])];
    let length = along[0].hypot(along[1]);
    assert!((ends[0][0] - 5.0 * along[1] / length).abs() < 1e-6 && (ends[0][1] - 5.0 * along[0] / length).abs() < 1e-6, "{ends:?}");
}

#[test]
fn arrow_heads_touch_the_ends_and_the_shaft_stops_inside_them() {
    let drawing = draw([200.0, 100.0], r#"{"arrowSize":5,"endArrow":"triangle","shape":"line","startArrow":"triangle","strokeWidth":4}"#);
    let parts = paths(&drawing.nodes);
    assert_eq!(parts.len(), 3);
    close(&points(parts[0]), &[[15.0, 50.0], [185.0, 50.0]]);
    close(&points(parts[1]), &[[0.0, 50.0], [20.0, 40.0], [20.0, 60.0]]);
    close(&points(parts[2]), &[[200.0, 50.0], [180.0, 60.0], [180.0, 40.0]]);
    let bar = draw([200.0, 100.0], r#"{"endArrow":"bar","shape":"line","strokeWidth":4}"#);
    close(&points(paths(&bar.nodes)[1]), &[[198.0, 58.0], [198.0, 42.0]]);
    let open = draw([200.0, 100.0], r#"{"endArrow":"open","shape":"line","strokeWidth":4}"#);
    let tip = 200.0 - 2.0 * 5.0f64.sqrt();
    close(&points(paths(&open.nodes)[1]), &[[tip - 16.0, 58.0], [tip, 50.0], [tip - 16.0, 42.0]]);
    let faded = draw([200.0, 100.0], r##"{"endArrow":"triangle","shape":"line","stroke":"#00000080","strokeWidth":4}"##);
    assert!(matches!(&faded.nodes[..], [CardNode::Group { alpha, children, .. }] if (*alpha - 128.0 / 255.0).abs() < 1e-6 && children.len() == 2));
}

#[test]
fn two_arrow_heads_share_a_short_line_without_overlapping() {
    let drawing = draw([60.0, 100.0], r#"{"arrowSize":20,"endArrow":"triangle","shape":"line","startArrow":"triangle","strokeWidth":4}"#);
    let parts = paths(&drawing.nodes);
    close(&[points(parts[1])[1], points(parts[2])[1]], &[[24.0, 38.0], [36.0, 62.0]]);
}

#[test]
fn dashes_carry_their_gap_and_never_vanish() {
    let dash = |content: &str| paths(&draw([100.0, 50.0], content).nodes)[0].stroke.clone().unwrap().dash;
    assert_eq!(dash(r#"{"dash":6}"#), [6.0, 6.0]);
    assert_eq!(dash(r#"{"dash":6,"gap":2}"#), [6.0, 2.0]);
    assert_eq!(dash(r#"{"gap":2}"#), [0.0f64; 0]);
    assert_eq!(dash(r#"{"dash":0.001}"#), [0.25, 0.25]);
}

#[test]
fn every_variant_draws_in_every_frame() {
    let mut index = 0;
    for size in [[160.0, 120.0], [120.0, 12.0], [9.0, 140.0], [1.0, 1.0]] {
        for width in [1.0, 14.0] {
            for [shape, field, value] in [
                ["line", "cap", "butt"], ["line", "cap", "round"], ["line", "cap", "square"],
                ["line", "endArrow", "triangle"], ["line", "endArrow", "open"], ["line", "endArrow", "bar"], ["line", "endArrow", "dot"],
                ["polygon", "join", "miter"], ["star", "join", "miter"], ["star", "join", "bevel"], ["rectangle", "cap", "square"],
            ] {
                for direction in ["horizontal", "vertical", "falling", "rising"] {
                    let content = format!("{{\"arrowSize\":6,\"corners\":3,\"direction\":\"{direction}\",\"inset\":0.2,\"shape\":\"{shape}\",\"startArrow\":\"{}\",\"{field}\":\"{value}\",\"strokeWidth\":{width}}}", if field == "endArrow" { value } else { "none" });
                    let drawing = draw(size, &content);
                    index += 1;
                    if size[0] > 1.0 {
                        write(&format!("sweep {index}"), &drawing);
                    }
                    if shape != "line" {
                        break;
                    }
                }
            }
        }
    }
}

#[test]
fn hostile_content_is_bounded_and_an_empty_card_is_refused() {
    for content in [r#"{"corners":1e300,"shape":"polygon"}"#, r#"{"corners":-5,"inset":-1,"shape":"star","strokeWidth":1e300}"#, r#"{"arrowSize":1e300,"endArrow":"triangle","shape":"line","dash":-4}"#, r#"{"shape":5,"join":true,"fill":"red"}"#] {
        let input = CardInput { size: [50.0, 40.0], content: CardContent::parse(content).unwrap(), asset: None, fidelity: CardFidelity::Exact { pixels_per_unit: 1.0 } };
        let Some(CardTurn::Ready { drawing, .. }) = job::run((ENTRY.open)(input), 1, &BoxServices, |_, _| true) else { panic!("{content}") };
        assert!(paths(&drawing.nodes).iter().all(|path| path.segments.len() < 200 && points(path).iter().flatten().all(|value| value.abs() <= 100.0)), "{content}");
    }
    assert_eq!(check_refused(&ENTRY, [0.0, 40.0], "{}", None, &BoxServices), "card.shape.size");
    assert_eq!(check_refused(&ENTRY, [f64::NAN, 40.0], "{}", None, &BoxServices), "card.shape.size");
}

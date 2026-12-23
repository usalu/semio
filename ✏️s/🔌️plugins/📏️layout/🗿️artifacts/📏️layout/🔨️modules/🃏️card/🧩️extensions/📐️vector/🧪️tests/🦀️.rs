//! 🧪️ Every fixture obeys the shared card laws; geometry, colours, warnings, refusals and bounds are checked directly.

use super::*;
use laws::{check_case, check_entry, check_refused, svg, BoxServices};

const SIZE: [f64; 2] = [160.0, 120.0];

fn cases() -> Vec<(String, String)> {
    let text = include_str!("../🧫️fixtures/🔣️cases.json").trim();
    CardContent::parse(text).unwrap().iter().map(|(name, value)| match value {
        CardValue::Text(content) => (name.to_string(), content.clone()),
        _ => panic!("{name}"),
    }).collect()
}

fn source(text: &str) -> CardContent {
    CardContent::default().with("source", CardValue::Text(text.into()))
}

fn turns(content: CardContent, asset: Option<CardAsset>, units: usize, size: [f64; 2]) -> (CardDrawing, Vec<&'static str>) {
    let job = (ENTRY.open)(CardInput { size, content, asset, fidelity: CardFidelity::Exact { pixels_per_unit: 1.0 } });
    match run(job, units, &BoxServices, |_, _| true) {
        Some(CardTurn::Ready { drawing, issues }) => (drawing, issues.iter().map(|issue| issue.code).collect()),
        other => panic!("not drawn: {other:?}"),
    }
}

fn drawn(text: &str) -> (CardDrawing, Vec<&'static str>) {
    turns(source(text), None, 64, SIZE)
}

fn of(name: &str) -> (CardDrawing, Vec<&'static str>) {
    let content = cases().into_iter().find(|case| case.0 == name).unwrap().1;
    turns(CardContent::parse(&content).unwrap(), None, 64, SIZE)
}

fn paths(drawing: &CardDrawing) -> Vec<&CardPath> {
    flatten(drawing, &drawing::IDENTITY).into_iter().filter_map(|primitive| match primitive {
        flatten::CardPrimitive::Path { path, .. } => Some(path),
        _ => None,
    }).collect()
}

fn root(body: &str) -> String {
    format!("<svg xmlns='http://www.w3.org/2000/svg' width='160' height='120'>{body}</svg>")
}

#[test]
fn vectors_obey_the_card_laws() {
    check_entry(&ENTRY);
    for (name, content) in cases() {
        let drawing = check_case(&ENTRY, SIZE, &content, None, &BoxServices, 0.0);
        assert!(!drawing.nodes.is_empty(), "{name}");
        if let Some(folder) = std::env::var_os("SEMIO_CARD_SVG") {
            std::fs::write(std::path::Path::new(&folder).join(format!("vector {name}.svg")), svg(&drawing)).unwrap();
        }
    }
}

#[test]
fn only_unsupported_features_warn_and_each_once() {
    for (name, _) in cases() {
        let codes = of(&name).1;
        let expected: &[&str] = match name.as_str() {
            "substitutes" => &["vector.blend", "vector.css", "vector.external", "vector.gradient", "vector.pattern", "vector.filter", "vector.mask", "vector.marker", "vector.vector-effect", "vector.image", "vector.foreign-object", "vector.animation", "vector.element", "vector.font-style", "vector.text-feature", "vector.script"],
            "tint" => &[],
            _ => &[],
        };
        let mut sorted = codes.clone();
        sorted.sort_unstable();
        let mut wanted = expected.to_vec();
        wanted.sort_unstable();
        assert_eq!(sorted, wanted, "{name}");
    }
}

#[test]
fn substitutes_are_solid() {
    let fills: Vec<_> = paths(&of("substitutes").0).iter().filter_map(|path| path.fill).collect();
    assert_eq!(fills[0], [0.5, 0.0, 0.5, 1.0]);
    assert_eq!(fills[1], [128.0 / 255.0, 128.0 / 255.0, 0.0, 1.0]);
}

#[test]
fn geometry_matches_closed_forms() {
    let (drawing, _) = drawn(&root("<circle cx='60' cy='60' r='50'/><path d='M10 60A50 50 0 0 1 110 60'/>"));
    for path in paths(&drawing) {
        let mut at = [0.0f64; 2];
        for segment in &path.segments {
            if let CardSegment::Cubic { ctrl1, ctrl2, to } = *segment {
                for step in 0..=8 {
                    let t = f64::from(step) / 8.0;
                    let point: [f64; 2] = std::array::from_fn(|k| (1.0 - t).powi(3) * at[k] + 3.0 * (1.0 - t).powi(2) * t * ctrl1[k] + 3.0 * (1.0 - t) * t * t * ctrl2[k] + t.powi(3) * to[k]);
                    assert!(((point[0] - 60.0).hypot(point[1] - 60.0) - 50.0).abs() < 0.02, "{point:?}");
                }
                at = to;
            } else if let Some(to) = segment.points().last() {
                at = to;
            }
        }
    }
}

#[test]
fn clips_intersect_and_units_follow_css() {
    let shown = |body: &str| {
        let raster = laws::rasterize(&drawn(&root(body)).0, 160);
        1.0 - f64::from(raster.iter().sum::<f32>()) / raster.len() as f64
    };
    let nested = "<clipPath id='a'><rect width='80' height='120'/></clipPath><clipPath id='b' clip-path='url(#a)'><rect width='160' height='60'/></clipPath><rect width='160' height='120' clip-path='url(#b)'/>";
    assert!((shown(nested) - 0.25).abs() < 1e-3);
    assert_eq!(shown("<clipPath id='a'/><rect width='160' height='120' clip-path='url(#a)'/>"), 0.0);
    let (drawing, _) = drawn("<svg width='120pt' height='90pt'><rect x='10' y='60' width='30' height='30'/></svg>");
    let mut bounds = path::EMPTY;
    extend_nodes(&mut bounds, &drawing.nodes, &IDENTITY, false);
    assert_eq!(bounds, [10.0, 60.0, 40.0, 90.0]);
}

#[test]
fn fields_recolor_back_and_fade() {
    let (drawing, _) = of("tint");
    assert!(matches!(drawing.nodes.as_slice(), [CardNode::Group { alpha, .. }] if *alpha == 0.5), "the card fades as one unit");
    let painted = paths(&drawing);
    assert_eq!(painted[0].fill, Some([1.0, 238.0 / 255.0, 204.0 / 255.0, 1.0]));
    let ink = [0.2, 0.4, 0.6];
    assert_eq!(painted[1].fill, Some([ink[0], ink[1], ink[2], 1.0]));
    assert_eq!(painted[1].stroke.as_ref().unwrap().color, [ink[0], ink[1], ink[2], 1.0]);
    assert_eq!(painted[2].fill, Some([ink[0], ink[1], ink[2], 136.0 / 255.0]));
}

#[test]
fn text_is_outlined_and_anchored() {
    let left = |anchor: &str| paths(&drawn(&root(&format!("<text x='80' y='60' font-size='10' text-anchor='{anchor}'>abcd</text>"))).0)[0].segments[0].points().next().unwrap();
    assert_eq!(left("start"), [80.5, 53.0]);
    assert_eq!(left("middle"), [68.5, 53.0]);
    assert_eq!(left("end"), [56.5, 53.0]);
}

#[test]
fn a_linked_file_draws_like_typed_source_and_typed_source_wins() {
    let text = root("<rect width='9' height='9'/>");
    let asset = |bytes: Vec<u8>| Some(CardAsset { mime: "image/svg+xml".into(), bytes });
    let typed = drawn(&text).0;
    assert_eq!(turns(CardContent::default(), asset(text.clone().into_bytes()), 1, SIZE).0, typed);
    let utf16: Vec<u8> = [0xff, 0xfe].into_iter().chain(text.encode_utf16().flat_map(u16::to_le_bytes)).collect();
    assert_eq!(turns(CardContent::default(), asset(utf16), 1, SIZE).0, typed);
    assert_eq!(turns(source(&text), asset(b"<svg/>".to_vec()), 1, SIZE).0, typed);
    let (empty, codes) = turns(CardContent::default(), None, 1, SIZE);
    assert!(empty.nodes.is_empty() && codes == ["vector.empty"]);
}

#[test]
fn what_is_not_svg_is_refused() {
    let refused = |text: &str| check_refused(&ENTRY, SIZE, &source(text).canonical(), None, &BoxServices);
    assert_eq!(refused("hello"), "vector.not-svg");
    assert_eq!(refused("<html><body/></html>"), "vector.not-svg");
    assert_eq!(refused("<svg><rect></svg>"), "vector.syntax");
    assert_eq!(refused("<svg width=9/>"), "vector.syntax");
    assert_eq!(refused("<svg"), "vector.syntax");
    let asset = |bytes: &[u8]| check_refused(&ENTRY, SIZE, "{}", Some(&CardAsset { mime: "image/svg+xml".into(), bytes: bytes.to_vec() }), &BoxServices);
    assert_eq!(asset(&[0x1f, 0x8b, 8]), "vector.compressed");
    assert_eq!(asset(&[0x89, b'P', b'N', b'G']), "vector.encoding");
    assert_eq!(asset(b"<svg>\xff</svg>"), "vector.encoding");
}

#[test]
fn hostile_input_stays_bounded() {
    let mut bomb = String::from("<rect id='u0' width='1' height='1'/>");
    for level in 1..12 {
        bomb.push_str(&format!("<g id='u{level}'>{}</g>", format!("<use href='#u{}'/>", level - 1).repeat(10)));
    }
    assert!(drawn(&root(&format!("<defs>{bomb}</defs><use href='#u11'/>"))).1.contains(&"vector.limit"));
    assert!(drawn(&root("<g id='a'><use href='#a'/></g>")).1.contains(&"vector.limit"));
    assert!(drawn(&root(&format!("{}{}", "<g>".repeat(5000), "</g>".repeat(5000)))).1.contains(&"vector.limit"));
    assert!(drawn(&root(&"<g/>".repeat(30_000))).1.contains(&"vector.limit"));
    let entities = format!("<!DOCTYPE svg [<!ENTITY a '{}'>]>{}", "x".repeat(10_000), root(&format!("<text>{}</text>", "&a;".repeat(10_000))));
    assert!(drawn(&entities).1.contains(&"vector.limit"));
    drawn(&root("<g transform='scale(1e200)'><g transform='scale(1e200)'><rect width='1e999' height='5'/></g></g><path d='M1e308 0 l1e308 0 a1e308 1 0 0 0 1 1'/>"));
    let zoom = format!("{}<rect width='1e9' height='1e9'/>{}", "<g transform='scale(1e11)'>".repeat(40), "</g>".repeat(40));
    let (drawing, codes) = drawn(&root(&zoom));
    assert!(codes.contains(&"vector.limit") && flatten(&drawing, &drawing::IDENTITY).is_empty());
    drawn("<svg width='1e-300' height='1e-300' viewBox='0 0 1e-300 1e-300'><rect width='1' height='1'/></svg>");
    drawn(&root(&"<!a>".repeat(50_000)));
    for (_, content) in cases() {
        let CardValue::Text(text) = CardContent::parse(&content).unwrap().get("source").unwrap().clone() else { panic!() };
        for end in (0..text.len()).filter(|end| text.is_char_boundary(*end)).step_by(7) {
            let job = (ENTRY.open)(CardInput { size: SIZE, content: source(&text[..end]), asset: None, fidelity: CardFidelity::Exact { pixels_per_unit: 1.0 } });
            assert!(run(job, 64, &BoxServices, |_, _| true).is_some());
        }
    }
}

#[test]
fn long_drawings_report_progress_and_parts() {
    let text = root(&"<rect width='1' height='1'/>".repeat(500));
    let job = (ENTRY.open)(CardInput { size: SIZE, content: source(&text), asset: None, fidelity: CardFidelity::Preview { pixels_per_unit: 1.0 } });
    let (mut parts, mut shown) = (0, 0);
    run(job, 16, &BoxServices, |progress, partial| {
        assert!(progress.done < progress.total);
        if let Some(partial) = partial {
            let count = paths(partial).len();
            assert!(count >= shown);
            (parts, shown) = (parts + 1, count);
        }
        true
    });
    assert!(parts >= 2 && shown > 0 && shown <= 500, "{parts} {shown}");
}

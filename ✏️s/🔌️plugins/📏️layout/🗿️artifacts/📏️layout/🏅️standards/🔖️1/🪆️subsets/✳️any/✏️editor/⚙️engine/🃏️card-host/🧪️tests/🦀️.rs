//! 🧪️ Laws of the card host: dragging never reopens a job, resizing lends the last drawing, the cache stays bounded and the
//! encoders write the same picture the preview shows.

use super::*;
use crate::encode::{base64, pdf_piece, svg_piece};
use semio_s_artifact_layout_card::drawing::{placement, rectangle};
use semio_s_artifact_layout_card::laws::BoxServices;
use semio_s_artifact_layout_card_registry::entry;

const STAR: &str = r##"{"fill":"#ef444480","inset":0.5,"shape":"star","strokeWidth":0}"##;
const DASHED: &str = r##"{"dash":6,"radius":20,"shape":"rectangle","strokeWidth":4}"##;

fn host() -> CardHost {
    CardHost::new(entry, CARD_CACHE_BYTES)
}

fn png(_: u32, _: u32, pixels: &[u8]) -> Option<Vec<u8>> {
    Some(pixels.to_vec())
}

struct Slow(usize);

impl CardJob for Slow {
    fn step(&mut self, _: CardBudget, _: &dyn CardServices) -> CardTurn {
        self.0 -= 1;
        let drawing = CardDrawing { size: [10.0, 10.0], nodes: vec![CardNode::Path(CardPath { segments: rectangle(0.0, 0.0, 10.0, 10.0), fill: Some([0.0; 4]), ..CardPath::default() })] };
        match self.0 {
            0 => CardTurn::Ready { drawing, issues: Vec::new() },
            left => CardTurn::Pending { progress: CardProgress { done: 3 - left, total: 3 }, partial: None },
        }
    }
}

static SLOW_DESCRIPTOR: CardDescriptor = CardDescriptor { kind: "slow", label: CardLabel { en: "Slow", de: "Langsam" }, description: CardLabel { en: "Slow", de: "Langsam" }, icon: "clock", default_size: [10.0, 10.0], fields: &[], media: &[] };
static SLOW: CardEntry = CardEntry { descriptor: &SLOW_DESCRIPTOR, open: |_| Box::new(Slow(3)) };

fn slow(kind: &str) -> Option<&'static CardEntry> {
    (kind == "slow").then_some(&SLOW)
}

#[test]
fn a_thousand_drag_steps_open_one_job() {
    let mut host = host();
    let key = CardKey::preview("shape", "{}", 0, [160.0, 120.0], 1.0);
    let first = host.settle(&key, || None, 8, &BoxServices).finished.expect("drawn");
    for step in 0..1000 {
        let view = host.advance(&key, || panic!("a drag reads no asset"), 1, &BoxServices);
        assert_eq!(view.status, CardStatus::Ready);
        let finished = view.finished.expect("cached");
        assert!(Rc::ptr_eq(&first, &finished));
        let nodes = canvas::layers("card", &finished, [f64::from(step), 7.0, 160.0, 120.0], f64::from(step) * 0.01, png);
        assert!(nodes[0].contains("\"transform\":[") && nodes[0].contains("\"fillRule\":\"nonzero\""));
    }
    assert_eq!(host.opens(), 1);
}

#[test]
fn a_resize_lends_the_last_drawing_while_the_new_one_runs() {
    let mut host = CardHost::new(slow, CARD_CACHE_BYTES);
    let small = CardKey::preview("slow", "{}", 0, [10.0, 10.0], 1.0);
    assert_eq!(host.advance(&small, || None, 1, &BoxServices).status, CardStatus::Pending(CardProgress { done: 1, total: 3 }));
    assert!(host.settle(&small, || None, 8, &BoxServices).status.done());
    let large = CardKey::preview("slow", "{}", 0, [40.0, 10.0], 1.0);
    let view = host.advance(&large, || None, 1, &BoxServices);
    assert!(matches!(view.status, CardStatus::Stale(_)));
    let stale = view.finished.expect("lent");
    assert_eq!(placement(stale.drawing.size, 0.0, 0.0, 40.0, 10.0, 0.0)[0], 4.0);
    assert!(host.settle(&large, || None, 8, &BoxServices).status.done());
    assert_eq!(host.opens(), 2);
}

#[test]
fn an_unknown_kind_and_bad_content_paint_a_placeholder() {
    let mut host = host();
    for (kind, content, code) in [("nope", "{}", "card.unknown-kind"), ("shape", "{", "card.content")] {
        let view = host.settle(&CardKey::preview(kind, content, 0, [20.0, 10.0], 1.0), || None, 1, &BoxServices);
        assert_eq!(view.status, CardStatus::Refused);
        let finished = view.finished.expect("placeholder");
        assert_eq!(finished.issues[0].code, code);
        assert!(!finished.issues[0].de.is_empty());
    }
}

#[test]
fn eviction_keeps_the_bytes_bounded_and_the_latest_drawing() {
    let mut host = CardHost::new(entry, 2000);
    for width in 0..100 {
        let key = CardKey::preview("shape", "{}", 0, [100.0 + f64::from(width), 80.0], 1.0);
        assert!(host.settle(&key, || None, 8, &BoxServices).status.done());
        assert!(host.bytes() <= 2000, "{}", host.bytes());
    }
}

#[test]
fn a_dashed_stroke_outline_covers_only_the_dashes_and_clips_cut_lines() {
    let stroke = CardStroke { dash: vec![2.0, 2.0], ..CardStroke::solid([0.0, 0.0, 0.0, 1.0], 2.0) };
    let line = [CardSegment::Move { to: [0.0, 0.0] }, CardSegment::Line { to: [12.0, 0.0] }];
    assert_eq!(paint::stroke_outline(&line, &stroke).iter().filter(|segment| matches!(segment, CardSegment::Close)).count(), 3);
    let clip = paint::CardClipPaint { segments: rectangle(3.0, -5.0, 4.0, 10.0), even_odd: false };
    let cut = paint::clipped(paint::lines(&line, &IDENTITY), &[clip]);
    assert_eq!(cut, vec![paint::CardLine { points: vec![[3.0, 0.0], [7.0, 0.0]], closed: false }]);
}

fn scene() -> (Vec<paint::CardPaint>, CardDrawing) {
    let mut host = host();
    let mut card = |content: &str, size: [f64; 2]| host.settle(&CardKey::exact("shape", content, 0, size), || None, 8, &BoxServices).finished.expect("drawn").drawing.clone();
    let place = |drawing: CardDrawing, x: f64, y: f64, rotation: f64, clip: Option<CardClip>| CardNode::Group { transform: placement(drawing.size, x, y, drawing.size[0], drawing.size[1], rotation), clip, alpha: 1.0, children: drawing.nodes };
    let hole = CardClip { segments: [rectangle(0.0, 0.0, 90.0, 70.0), rectangle(30.0, 20.0, 30.0, 30.0)].concat(), rule: CardRule::EvenOdd };
    let nodes = vec![
        place(card("{}", [90.0, 70.0]), 10.0, 10.0, 0.0, None),
        place(card(STAR, [90.0, 90.0]), 60.0, 30.0, 0.0, None),
        place(card(DASHED, [90.0, 60.0]), 160.0, 20.0, 0.0, None),
        place(card("{}", [90.0, 40.0]), 40.0, 120.0, 0.5, None),
        place(card(r##"{"fill":"#22c55eff","shape":"rectangle","strokeWidth":0}"##, [90.0, 70.0]), 160.0, 110.0, 0.0, Some(hole)),
    ];
    let page = CardDrawing { size: [260.0, 200.0], nodes };
    (paint::paints(&page, &IDENTITY), page)
}

fn pieces(mut piece: impl FnMut(usize) -> Option<String>) -> String {
    (0..).map_while(|index| piece(index)).collect()
}

fn pdf(paints: &[paint::CardPaint], [width, height]: [f64; 2]) -> Vec<u8> {
    let states: String = paints.iter().enumerate().map(|(at, one)| {
        let paint::CardShape::Path(path) = &one.shape else { return String::new() };
        format!("/GS{at} << /ca {} /CA {} >> ", path.fill.map_or(1.0, |color| color[3]), path.stroke.as_ref().map_or(1.0, |stroke| stroke.color[3]))
    }).collect();
    let content: String = paints.iter().enumerate().map(|(at, one)| pieces(|index| pdf_piece(one, height, &format!("GS{at}"), index))).collect();
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {width} {height}] /Resources << /ExtGState << {states}>> >> /Contents 4 0 R >>"),
        format!("<< /Length {} >>\nstream\n{content}\nendstream", content.len() + 1),
    ];
    let mut out = String::from("%PDF-1.4\n");
    let offsets: Vec<usize> = objects.iter().enumerate().map(|(at, body)| {
        let offset = out.len();
        out.push_str(&format!("{} 0 obj\n{body}\nendobj\n", at + 1));
        offset
    }).collect();
    let xref = out.len();
    out.push_str(&format!("xref\n0 5\n0000000000 65535 f \n{}", offsets.iter().map(|offset| format!("{offset:010} 00000 n \n")).collect::<String>()));
    out.push_str(&format!("trailer\n<< /Size 5 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n"));
    out.into_bytes()
}

#[test]
fn encoders_write_clips_dashes_and_both_fill_rules() {
    let (paints, page) = scene();
    let [width, height] = page.size;
    let text = String::from_utf8(pdf(&paints, page.size)).expect("ascii");
    for operator in ["W* n", "[6 6] 0 d", " rg", "1 j"] {
        assert!(text.contains(operator), "{operator}");
    }
    let svg: String = paints.iter().enumerate().map(|(at, one)| pieces(|index| svg_piece(one, &format!("c{at}"), index))).collect();
    assert!(svg.contains("clip-rule=\"evenodd\"") && svg.contains("stroke-dasharray=\"6 6\""));
    assert_eq!(svg.matches("<g ").count(), svg.matches("</g>").count());
    let outlined: String = paints.iter().map(|one| {
        let paint::CardShape::Path(path) = &one.shape else { return String::new() };
        let mut parts = Vec::new();
        parts.push(paint::CardPaint { shape: paint::CardShape::Path(CardPath { stroke: None, ..path.clone() }), ..one.clone() });
        if let Some(stroke) = &path.stroke {
            parts.push(paint::CardPaint { shape: paint::CardShape::Path(CardPath { segments: paint::stroke_outline(&path.segments, stroke), rule: CardRule::NonZero, fill: Some(stroke.color), stroke: None }), ..one.clone() });
        }
        parts.iter().enumerate().map(|(part, one)| pieces(|index| svg_piece(one, &format!("o{part}{:p}", path), index))).collect()
    }).collect();
    if let Ok(folder) = std::env::var("SEMIO_CARD_SVG") {
        let wrap = |body: &str| format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\">{body}</svg>");
        for (name, bytes) in [
            ("host.pdf", pdf(&paints, page.size)),
            ("host.svg", wrap(&svg).into_bytes()),
            ("host-outlined.svg", wrap(&outlined).into_bytes()),
            ("host-reference.svg", semio_s_artifact_layout_card::laws::svg(&page).into_bytes()),
        ] {
            std::fs::write(format!("{folder}/{name}"), bytes).expect("write oracle input");
        }
    }
    assert_eq!(base64(b"card"), "Y2FyZA==");
}

#[test]
fn the_raster_matches_the_reference_rasterizer() {
    let (paints, page) = scene();
    let [width, height] = page.size.map(|side| side as u32);
    let mut pixels = vec![1.0f32; (width * height * 3) as usize];
    for one in &paints {
        let paint::CardShape::Path(path) = &one.shape else { continue };
        let raster = paint::CardRaster::new(one);
        let colors = [path.fill.unwrap_or_default(), path.stroke.as_ref().map_or([0.0; 4], |stroke| stroke.color)];
        for y in 0..height {
            for x in 0..width {
                for (coverage, color) in raster.sample(x, y).into_iter().zip(colors) {
                    let alpha = coverage * color[3];
                    let at = ((y * width + x) * 3) as usize;
                    (0..3).for_each(|channel| pixels[at + channel] = color[channel] * alpha + pixels[at + channel] * (1.0 - alpha));
                }
            }
        }
    }
    let reference = semio_s_artifact_layout_card::laws::rasterize(&page, width as usize);
    let difference = pixels.iter().zip(&reference).map(|(a, b)| f64::from((a - b).abs())).sum::<f64>() / reference.len() as f64;
    assert_eq!(pixels.len(), reference.len());
    assert!(difference < 0.01, "mean difference {difference}");
}

#[test]
fn a_translucent_group_reaches_the_canvas_and_the_encoders_as_one_unit() {
    let square = |x: f64, fill: CardColor| CardNode::Path(CardPath { segments: rectangle(x, 0.0, 10.0, 10.0), rule: CardRule::NonZero, fill: Some(fill), stroke: None });
    let drawing = CardDrawing { size: [20.0, 10.0], nodes: vec![CardNode::Group { transform: IDENTITY, clip: None, alpha: 0.5, children: vec![square(0.0, [0.0, 0.0, 0.0, 1.0]), square(5.0, [0.0, 0.0, 0.0, 1.0])] }] };
    let pixels = semio_s_artifact_layout_card::laws::rasterize(&drawing, 20);
    assert!((pixels[2 * 3] - 0.5).abs() < 1e-6 && (pixels[7 * 3] - 0.5).abs() < 1e-6, "the overlap is no darker than the rest");
    let finished = CardFinished::new(drawing.clone(), Vec::new(), false);
    let nodes = canvas::layers("x", &finished, [0.0, 0.0, 20.0, 10.0], 0.0, |_, _, _| None);
    assert_eq!(nodes.len(), 2);
    assert!(nodes.iter().all(|node| node.contains("\"groups\":[{\"id\":\"x.card.g0\",\"opacity\":0.5,\"blendMode\":\"normal\"}]")), "{nodes:?}");
    let svg: String = paint::paints(&drawing, &IDENTITY).iter().flat_map(|paint| (0..).map_while(|index| encode::svg_piece(paint, "c", index))).collect();
    assert!(svg.starts_with("<g opacity=\"0.5\">") && svg.ends_with("</g>"), "{svg}");
}

#[test]
fn peeking_lends_a_finished_drawing_without_running_a_job() {
    let mut host = CardHost::new(slow, CARD_CACHE_BYTES);
    let key = CardKey::preview("slow", "{}", 0, [10.0, 10.0], 1.0);
    host.advance(&key, || None, 1, &BoxServices);
    assert!(host.peek("slow", "{}", 0, [10.0, 10.0]).is_none());
    let finished = host.settle(&key, || None, 8, &BoxServices).finished.expect("drawn");
    assert!(Rc::ptr_eq(&finished, &host.peek("slow", "{}", 0, [10.0, 10.0]).expect("peeked")));
    assert!(host.peek("slow", "{}", 1, [10.0, 10.0]).is_none());
    assert_eq!(host.opens(), 1);
}

fn area(pieces: &[Vec<[f64; 2]>]) -> f64 {
    pieces.iter().map(|piece| piece.iter().zip(piece.iter().cycle().skip(1)).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>().abs() * 0.5).sum()
}

fn ring(points: &[[f64; 2]]) -> paint::CardLine {
    paint::CardLine { points: points.to_vec(), closed: true }
}

#[test]
fn trapezoids_fill_concave_outlines_holes_and_clips_exactly() {
    let concave = ring(&[[0.0, 0.0], [60.0, 0.0], [60.0, 40.0], [40.0, 40.0], [40.0, 10.0], [20.0, 10.0], [20.0, 40.0], [0.0, 40.0]]);
    assert!((area(&paint::trapezoids(&[(vec![concave.clone()], false)])) - 1800.0).abs() < 1e-6);
    let hole = ring(&[[5.0, 15.0], [15.0, 15.0], [15.0, 25.0], [5.0, 25.0]]);
    let reversed = ring(&[[5.0, 15.0], [5.0, 25.0], [15.0, 25.0], [15.0, 15.0]]);
    for (inner, even_odd, expected) in [(&hole, true, 1700.0), (&hole, false, 1800.0), (&reversed, false, 1700.0)] {
        let pieces = paint::trapezoids(&[(vec![concave.clone(), inner.clone()], even_odd)]);
        assert!((area(&pieces) - expected).abs() < 1e-6, "{expected}: {}", area(&pieces));
        assert!(pieces.iter().all(|piece| (3..=4).contains(&piece.len())));
    }
    let bow = ring(&[[0.0, 0.0], [10.0, 10.0], [10.0, 0.0], [0.0, 10.0]]);
    assert!((area(&paint::trapezoids(&[(vec![bow], false)])) - 50.0).abs() < 1e-6);
    let clip = ring(&[[0.0, 0.0], [30.0, 0.0], [30.0, 40.0], [0.0, 40.0]]);
    assert!((area(&paint::trapezoids(&[(vec![concave], false), (vec![clip], false)])) - 900.0).abs() < 1e-6);
    let square = ring(&[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]]);
    assert_eq!(paint::trapezoids(&[(vec![square], false)]).len(), 1);
}

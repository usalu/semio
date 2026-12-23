//! 🧪️ Every fixture obeys the shared card laws; parsing and breaking match third parties; layout matches closed forms.

use super::*;
use laws::{check_case, check_entry, svg, BoxServices};
use markdown::Span;

const PAGE: [f64; 2] = [240.0, 160.0];

fn flat(text: &str) -> Vec<(String, String)> {
    let record = CardContent::parse(text.trim()).unwrap();
    record.iter().map(|(key, value)| match value {
        CardValue::Text(text) => (key.to_string(), text.clone()),
        other => panic!("{key}: {other:?}"),
    }).collect()
}

fn draw(content: &str, size: [f64; 2], services: &dyn CardServices, units: usize) -> (CardDrawing, Vec<CardIssue>) {
    let content = CardContent::parse(content).unwrap();
    content.validate(&DESCRIPTOR).unwrap();
    let job = (ENTRY.open)(CardInput { size, content, asset: None, fidelity: CardFidelity::Exact { pixels_per_unit: 1.0 } });
    match run(job, units, services, |_, _| true) {
        Some(CardTurn::Ready { drawing, issues }) => (drawing, issues),
        other => panic!("not drawn: {other:?}"),
    }
}

fn codes(issues: &[CardIssue]) -> Vec<&str> {
    assert!(issues.iter().all(|issue| !issue.en.is_empty() && !issue.de.is_empty()));
    issues.iter().map(|issue| issue.code).collect()
}

/// Left, top, right and bottom of every filled path, after all group maps.
fn boxes(drawing: &CardDrawing) -> Vec<[f64; 4]> {
    flatten(drawing, &IDENTITY).into_iter().map(|primitive| match primitive {
        CardPrimitive::Path { path, map, .. } => path.segments.iter().flat_map(CardSegment::points).map(|point| drawing::apply(&map, point)).fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]),
        CardPrimitive::Image { .. } => panic!("no images"),
        CardPrimitive::Open { .. } | CardPrimitive::Close => panic!("no translucent groups"),
    }).collect()
}

fn text_content(markdown: &str, rest: &str) -> String {
    let content = CardContent::default().with("markdown", CardValue::Text(markdown.into())).canonical();
    if rest.is_empty() { content } else { format!("{},{rest}}}", &content[..content.len() - 1]) }
}

#[test]
fn every_fixture_obeys_the_card_laws() {
    check_entry(&ENTRY);
    for (name, content) in flat(include_str!("../🧫️fixtures/🔣️cases.json")) {
        let drawing = check_case(&ENTRY, PAGE, &content, None, &BoxServices, 0.0);
        if let Some(folder) = std::env::var_os("SEMIO_CARD_SVG") {
            std::fs::write(std::path::Path::new(&folder).join(format!("text {name}.svg")), svg(&drawing)).unwrap();
        }
    }
    let used: BTreeSet<String> = flat(include_str!("../🧫️fixtures/🔣️cases.json")).iter().flat_map(|(_, content)| CardContent::parse(content).unwrap().iter().map(|(key, _)| key.to_string()).collect::<Vec<_>>()).collect();
    assert!(FIELDS.iter().all(|field| used.contains(field.key)), "{used:?}");
}

#[test]
fn parsing_matches_the_third_party_dumps() {
    let expected: HashMap<_, _> = flat(include_str!("../🧫️fixtures/🔣️parsed.json")).into_iter().collect();
    let sources = flat(include_str!("../🧫️fixtures/🔣️markdown.json"));
    assert_eq!(sources.len(), expected.len());
    for (name, source) in sources {
        assert_eq!(markdown::dump(&markdown::parse(&source)), expected[&name], "{name}");
    }
}

struct Cells;

impl Measure for Cells {
    fn piece(&mut self, piece: &Piece) -> f64 {
        piece.text.chars().count() as f64
    }
    fn space(&mut self, _: &Piece) -> f64 {
        1.0
    }
}

fn filled(text: &str, columns: f64) -> Vec<String> {
    let words = wrap::words(&[Span { text: text.into(), bold: false, italic: false, code: false }]);
    let mut cursor = Cursor::default();
    let mut lines = Vec::new();
    while !cursor.done(&words) {
        let line = cursor.line(&words, columns, &mut Cells);
        let spelled: String = line.words.iter().map(|(word, ..)| word.pieces.iter().map(|piece| piece.text.as_str()).collect::<String>() + if word.space { " " } else { "" }).collect();
        lines.push(spelled.trim_end_matches(' ').to_string());
    }
    lines
}

#[test]
fn breaking_matches_the_third_party_and_closed_forms() {
    for (input, expected) in flat(include_str!("../🧫️fixtures/🔣️wrapped.json")) {
        let (columns, text) = input.split_once('|').unwrap();
        assert_eq!(filled(text, columns.parse().unwrap()).join("\n"), expected, "{input}");
    }
    assert_eq!(filled("well-known e-mail -5 10-20", 6.0), ["well-", "known", "e-mail", "-5", "10-20"]);
    assert_eq!(filled("abcdefghij kl", 4.0), ["abcd", "efgh", "ij", "kl"]);
    assert_eq!(filled(&"x".repeat(10_000), 7.0).len(), 10_000usize.div_ceil(7));
    assert_eq!(filled("日本語の文章。「括弧」です", 4.0), ["日本語の", "文章。", "「括弧」", "です"]);
    assert_eq!(filled("a\u{a0}b c", 1.0), ["a", "\u{a0}", "b", "c"]);
    assert_eq!(filled("e\u{301}e\u{301}e\u{301}", 2.0), ["e\u{301}", "e\u{301}", "e\u{301}"]);
    assert_eq!(filled("one two\u{200b}three", 5.0), ["one", "two", "three"]);
}

#[test]
fn lines_sit_where_alignment_and_spacing_say() {
    let style = "\"fontSize\":10,\"lineHeight\":2,\"padding\":10";
    for (align, left) in [("left", 10.0), ("center", 40.0), ("right", 70.0)] {
        let (drawing, issues) = draw(&text_content("abcde", &format!("\"align\":\"{align}\",{style}")), [110.0, 60.0], &BoxServices, 1);
        assert!(issues.is_empty());
        let [x, y, right, bottom] = boxes(&drawing)[0];
        assert!((x - (left + 0.5)).abs() < 1e-9 && (right - (left + 29.5)).abs() < 1e-9, "{align}: {x} {right}");
        assert!((bottom - 23.0).abs() < 1e-9 && (y - 16.0).abs() < 1e-9, "{y} {bottom}");
    }
    for (vertical, top) in [("top", 16.0), ("middle", 26.0), ("bottom", 36.0)] {
        let (drawing, _) = draw(&text_content("abcde", &format!("\"verticalAlign\":\"{vertical}\",{style}")), [110.0, 60.0], &BoxServices, 1);
        assert!((boxes(&drawing)[0][1] - top).abs() < 1e-9, "{vertical}");
    }
    let (drawing, _) = draw(&text_content("aaa bbb ccc ddd", &format!("\"align\":\"justify\",{style}")), [80.0, 80.0], &BoxServices, 1);
    let lines = boxes(&drawing);
    assert!((lines[0][2] - 69.5).abs() < 1e-9, "a justified line reaches the right edge: {lines:?}");
    assert!((lines[1][2] - 51.5).abs() < 1e-9, "the last line stays left: {lines:?}");
    let (drawing, _) = draw(&text_content("a\n\nb", &format!("\"paragraphSpacing\":7,{style}")), [110.0, 90.0], &BoxServices, 1);
    let lines = boxes(&drawing);
    assert!((lines[0][1] - 16.0).abs() < 1e-9 && (lines[1][1] - 43.0).abs() < 1e-9, "{lines:?}");
}

#[test]
fn columns_overflow_and_shrinking_behave() {
    let style = "\"fontSize\":10,\"lineHeight\":1,\"padding\":0,\"paragraphSpacing\":0";
    let five = "aaaa bbbb cccc dddd eeee";
    let (drawing, issues) = draw(&text_content(five, &format!("\"columns\":2,{style}")), [58.0, 30.0], &BoxServices, 1);
    assert!(issues.is_empty(), "{issues:?}");
    let groups = match &drawing.nodes[0] {
        CardNode::Group { children, .. } => children.len(),
        other => panic!("{other:?}"),
    };
    assert_eq!(groups, 2);
    let (drawing, issues) = draw(&text_content(five, style), [24.0, 25.0], &BoxServices, 1);
    assert_eq!(codes(&issues), ["text-overset"]);
    assert!(matches!(&drawing.nodes[0], CardNode::Group { clip: Some(_), .. }));
    assert_eq!(boxes(&drawing).len(), 3, "the line crossing the edge is drawn and clipped");
    let (drawing, issues) = draw(&text_content(five, &format!("\"shrinkToFit\":true,{style}")), [24.0, 25.0], &BoxServices, 1);
    assert!(issues.is_empty(), "{issues:?}");
    assert!(boxes(&drawing).iter().all(|b| b[2] <= 24.0 + 1e-9 && b[3] <= 25.0 + 1e-9), "{:?}", boxes(&drawing));
    assert!(boxes(&drawing).iter().any(|b| b[3] > 20.0), "shrinking keeps the largest size that fits");
    let (_, issues) = draw(&text_content(five, &format!("\"shrinkToFit\":true,{style}")), [24.0, 0.5], &BoxServices, 1);
    assert_eq!(codes(&issues), ["text-overset"]);
    let (drawing, issues) = draw(&text_content("hidden", "\"padding\":500"), PAGE, &BoxServices, 1);
    assert_eq!((drawing.nodes.len(), codes(&issues)), (0, vec!["text-overset"]));
    let (drawing, issues) = draw(&text_content("", ""), PAGE, &BoxServices, 1);
    assert_eq!((drawing.nodes.len(), issues.len()), (0, 0));
}

struct SansOnly;

impl CardServices for SansOnly {
    fn outline(&self, text: &str, family: &str, size: f64) -> Option<CardOutline> {
        (family == SANS).then(|| BoxServices.outline(text, family, size)).flatten()
    }
}

struct Bare;

impl CardServices for Bare {
    fn outline(&self, _: &str, _: &str, _: f64) -> Option<CardOutline> {
        None
    }
}

#[test]
fn a_missing_face_warns_and_never_panics() {
    let (drawing, issues) = draw(&text_content("a `b`", ""), PAGE, &SansOnly, 1);
    assert_eq!(codes(&issues), ["text-face-missing"]);
    assert!(issues[0].en.contains(MONO));
    assert_eq!(boxes(&drawing).len(), 1);
    let (_, issues) = draw(&text_content("- a\n\n1. b", "\"fontFamily\":\"Anta\""), PAGE, &Bare, 1);
    assert_eq!(codes(&issues), ["text-face-missing"]);
}

#[test]
fn weight_slant_and_markers_are_synthesised() {
    let ink = |markdown: &str| {
        let drawing = draw(&text_content(markdown, "\"padding\":0"), PAGE, &BoxServices, usize::MAX).0;
        let all = boxes(&drawing);
        all.iter().fold([f64::MAX, f64::MIN], |w, b| [w[0].min(b[0]), w[1].max(b[2])])
    };
    let [plain, bold, italic] = ["x", "**x**", "*x*"].map(ink);
    assert!(bold[1] - bold[0] > plain[1] - plain[0]);
    assert!((italic[1] - italic[0]) - (plain[1] - plain[0]) - SLANT * 0.7 * 12.0 < 1e-9 && italic[1] > plain[1]);
    let (drawing, _) = draw(&text_content("> - x\n> 1. y", ""), PAGE, &BoxServices, 1);
    assert_eq!(boxes(&drawing).len(), 5, "bar, two markers and two lines");
}

#[test]
fn partial_drawings_grow_and_hostile_text_is_safe() {
    let long = "word ".repeat(200);
    let job = (ENTRY.open)(CardInput { size: [200.0, 4000.0], content: CardContent::default().with("markdown", CardValue::Text(long)), asset: None, fidelity: CardFidelity::Preview { pixels_per_unit: 1.0 } });
    let mut partials = Vec::new();
    run(job, 1, &BoxServices, |progress, partial| {
        assert!(progress.done < progress.total);
        partials.extend(partial.map(|drawing| flatten(drawing, &IDENTITY).len()));
        true
    });
    assert!(partials.windows(2).all(|pair| pair[0] <= pair[1]) && partials.last() > partials.first());
    for hostile in ["**", "[", "![](", "<", "&", "`", "> > > > > > > > > > > x", "- - - - x", "#", "1.", "-", "\\", "a\\\n", "****a****", "\u{200b}\u{301}\u{200d}", "*_*_*_*_", "[[[[[[[[[[[[x](y)](y)](y)](y)](y)](y)](y)](y)](y)](y)](y)](y)"] {
        draw(&text_content(hostile, "\"columns\":12,\"padding\":0"), [3.0, 3.0], &BoxServices, 1);
        draw(&text_content(hostile, "\"shrinkToFit\":true"), PAGE, &BoxServices, 1);
    }
}

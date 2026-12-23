//! 🧪️ Laws of the card contract itself, over a card that draws one swatch per unit of work.

use crate::drawing::{apply, compose, placement, rectangle};
use crate::laws::{check_case, check_entry, difference, rasterize, BoxServices};
use crate::*;

static FIELDS: &[CardField] = &[
    CardField { key: "count", label: CardLabel { en: "Count", de: "Anzahl" }, kind: CardFieldKind::Number { minimum: 1.0, maximum: 9.0, step: 1.0 }, default: "3" },
    CardField { key: "ink", label: CardLabel { en: "Ink", de: "Farbe" }, kind: CardFieldKind::Color, default: "\"#336699ff\"" },
];
static SWATCHES: CardDescriptor = CardDescriptor {
    kind: "swatches",
    label: CardLabel { en: "Swatches", de: "Farbfelder" },
    description: CardLabel { en: "One rectangle per count", de: "Ein Rechteck je Anzahl" },
    icon: "square",
    default_size: [90.0, 30.0],
    fields: FIELDS,
    media: &[],
};
static ENTRIES: &[CardEntry] = &[CardEntry { descriptor: &SWATCHES, open: |input| Box::new(Swatches { input, nodes: Vec::new() }) }];

struct Swatches {
    input: CardInput,
    nodes: Vec<CardNode>,
}

impl CardJob for Swatches {
    fn step(&mut self, budget: CardBudget, _: &dyn CardServices) -> CardTurn {
        let total = self.input.content.number(&SWATCHES, "count") as usize;
        let fill = Some(self.input.content.color(&SWATCHES, "ink"));
        let width = self.input.size[0] / total as f64;
        for _ in 0..budget.units.min(total - self.nodes.len()) {
            let segments = rectangle(self.nodes.len() as f64 * width, 0.0, width * 0.5, self.input.size[1]);
            self.nodes.push(CardNode::Path(CardPath { segments, fill, ..CardPath::default() }));
        }
        let drawing = CardDrawing { size: self.input.size, nodes: self.nodes.clone() };
        if self.nodes.len() == total {
            CardTurn::Ready { drawing, issues: Vec::new() }
        } else {
            CardTurn::Pending { progress: CardProgress { done: self.nodes.len(), total }, partial: Some(drawing) }
        }
    }
}

#[test]
fn a_kind_passes_the_shared_laws() {
    check_entry(&ENTRIES[0]);
    let drawing = check_case(&ENTRIES[0], [90.0, 30.0], r##"{"count":4,"ink":"#ff0000ff"}"##, None, &BoxServices, 0.0);
    assert_eq!(drawing.nodes.len(), 4);
    assert!(entry_of(ENTRIES, "swatches").is_some() && entry_of(ENTRIES, "other").is_none());
}

#[test]
fn a_turn_callback_cancels() {
    let input = CardInput { size: [90.0, 30.0], content: CardContent::default(), asset: None, fidelity: CardFidelity::Preview { pixels_per_unit: 1.0 } };
    assert_eq!(run((ENTRIES[0].open)(input), 1, &BoxServices, |progress, partial| progress.done < 2 && partial.is_some()), None);
}

fn fixture(source: &str) -> Vec<(String, String)> {
    let text = |value: &CardValue| if let CardValue::Text(text) = value { text.clone() } else { panic!("a fixture maps text to text") };
    CardContent::parse(source.trim()).unwrap().iter().map(|(key, value)| (key.into(), text(value))).collect()
}

#[test]
fn content_is_canonical() {
    for (input, canonical) in fixture(include_str!("../🧫️fixtures/🔣️canonical.json")) {
        assert_eq!(CardContent::parse(&input).unwrap().canonical(), canonical, "{input}");
        assert_eq!(CardContent::parse(&canonical).unwrap().canonical(), canonical);
    }
    for (input, expected) in fixture(include_str!("../🧫️fixtures/🔣️refused.json")) {
        let found = match CardContent::parse(&input) {
            Err(CardContentError::Syntax { .. }) => "syntax",
            Err(CardContentError::DuplicateKey { .. }) => "duplicate",
            other => panic!("{input}: {other:?}"),
        };
        assert_eq!(found, expected, "{input}");
    }
}

#[test]
fn a_resumable_scan_admits_exactly_the_canonical_text() {
    use crate::content::CanonicalScan;
    let texts = fixture(include_str!("../🧫️fixtures/🔣️canonical.json")).into_iter().chain(fixture(include_str!("../🧫️fixtures/🔣️refused.json"))).flat_map(|(input, other)| [input, other]);
    for text in texts {
        let expected = CardContent::parse(&text).is_ok_and(|record| record.canonical() == text);
        for budget in [1, 7, usize::MAX] {
            let mut scan = CanonicalScan::default();
            let found = std::iter::repeat_with(|| scan.step(&text, budget)).find_map(|turn| turn);
            assert_eq!(found, Some(expected), "{budget} {text}");
        }
    }
}

#[test]
fn a_descriptor_admits_content() {
    let with = |key, value| CardContent::default().with(key, value).validate(&SWATCHES);
    assert_eq!(with("count", CardValue::Number(9.0)), Ok(()));
    assert_eq!(with("count", CardValue::Number(99.0)), Err(CardContentError::InvalidField { key: "count".into() }));
    assert_eq!(with("ink", CardValue::Text("red".into())), Err(CardContentError::InvalidField { key: "ink".into() }));
    assert_eq!(with("other", CardValue::Flag(true)), Err(CardContentError::UnknownField { key: "other".into() }));
}

#[test]
fn placement_turns_about_the_centre() {
    let numbers = |text: &str| text.split(' ').map(|number| number.parse::<f64>().unwrap()).collect::<Vec<_>>();
    for (input, expected) in fixture(include_str!("../🧫️fixtures/🔣️placement.json")) {
        let at = numbers(&input);
        let map = placement([at[0], at[1]], at[2], at[3], at[4], at[5], at[6]);
        assert!(map.iter().zip(numbers(&expected)).all(|(left, right)| (left - right).abs() < 1e-9), "{input}: {map:?}");
        let centre = apply(&map, [at[0] / 2.0, at[1] / 2.0]);
        assert!((centre[0] - at[2] - at[4] / 2.0).abs() < 1e-9 && (centre[1] - at[3] - at[5] / 2.0).abs() < 1e-9);
        assert_eq!(compose(&map, &IDENTITY), map);
    }
}

#[test]
fn nested_clips_intersect_and_holes_stay_open() {
    let red = Some([1.0, 0.0, 0.0, 1.0]);
    let clip = |x, y, w, h| Some(CardClip { segments: rectangle(x, y, w, h), rule: CardRule::NonZero });
    let full = CardNode::Path(CardPath { segments: rectangle(0.0, 0.0, 8.0, 8.0), fill: red, ..CardPath::default() });
    let inner = CardNode::Group { transform: [1.0, 0.0, 0.0, 1.0, 4.0, 0.0], clip: clip(0.0, 0.0, 8.0, 4.0), alpha: 1.0, children: vec![full.clone()] };
    let nested = CardDrawing { size: [8.0, 8.0], nodes: vec![CardNode::Group { transform: IDENTITY, clip: clip(0.0, 0.0, 8.0, 8.0), alpha: 1.0, children: vec![inner] }] };
    let quarter = CardDrawing { size: [8.0, 8.0], nodes: vec![CardNode::Path(CardPath { segments: rectangle(4.0, 0.0, 4.0, 4.0), fill: red, ..CardPath::default() })] };
    assert_eq!(difference(&nested, &quarter, 8), 0.0);
    let ring = [rectangle(0.0, 0.0, 8.0, 8.0), rectangle(2.0, 2.0, 4.0, 4.0)].concat();
    let ring = |rule| CardDrawing { size: [8.0, 8.0], nodes: vec![CardNode::Path(CardPath { segments: ring.clone(), rule, fill: red, stroke: None })] };
    assert_eq!(rasterize(&ring(CardRule::EvenOdd), 8)[(4 * 8 + 4) * 3 + 1], 1.0);
    assert!(rasterize(&ring(CardRule::NonZero), 8)[(4 * 8 + 4) * 3 + 1] < 0.4);
}

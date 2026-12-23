//! 🔷️ The shape card: one ellipse, rounded rectangle, polygon or star that fills its frame.

use semio_s_artifact_layout_card::*;
use std::f64::consts::{PI, TAU};

const fn label(en: &'static str, de: &'static str) -> CardLabel {
    CardLabel { en, de }
}

static FIELDS: &[CardField] = &[
    CardField {
        key: "shape",
        label: label("Shape", "Form"),
        kind: CardFieldKind::Choice {
            options: &[
                CardChoice { value: "ellipse", label: label("Ellipse", "Ellipse") },
                CardChoice { value: "rectangle", label: label("Rectangle", "Rechteck") },
                CardChoice { value: "polygon", label: label("Polygon", "Vieleck") },
                CardChoice { value: "star", label: label("Star", "Stern") },
            ],
        },
        default: "\"ellipse\"",
    },
    CardField { key: "corners", label: label("Corners", "Ecken"), kind: CardFieldKind::Number { minimum: 3.0, maximum: 64.0, step: 1.0 }, default: "5" },
    CardField { key: "inset", label: label("Star inset", "Sterntiefe"), kind: CardFieldKind::Number { minimum: 0.05, maximum: 1.0, step: 0.05 }, default: "0.4" },
    CardField { key: "radius", label: label("Corner radius", "Eckenradius"), kind: CardFieldKind::Number { minimum: 0.0, maximum: 10_000.0, step: 1.0 }, default: "0" },
    CardField { key: "fill", label: label("Fill", "Füllung"), kind: CardFieldKind::Color, default: "\"#3b82f6ff\"" },
    CardField { key: "stroke", label: label("Stroke", "Kontur"), kind: CardFieldKind::Color, default: "\"#1e293bff\"" },
    CardField { key: "strokeWidth", label: label("Stroke width", "Konturbreite"), kind: CardFieldKind::Number { minimum: 0.0, maximum: 1000.0, step: 0.5 }, default: "1" },
    CardField { key: "dash", label: label("Dash length", "Strichlänge"), kind: CardFieldKind::Number { minimum: 0.0, maximum: 1000.0, step: 0.5 }, default: "0" },
];

/// 📇️ What the host shows for shape cards.
pub static DESCRIPTOR: CardDescriptor = CardDescriptor {
    kind: "shape",
    label: label("Shape", "Form"),
    description: label("An ellipse, rectangle, polygon or star", "Eine Ellipse, ein Rechteck, ein Vieleck oder ein Stern"),
    icon: "shapes",
    default_size: [160.0, 120.0],
    fields: FIELDS,
    media: &[],
};

/// 🧩️ The registry row.
pub const ENTRY: CardEntry = CardEntry { descriptor: &DESCRIPTOR, open: |input| Box::new(ShapeJob(input)) };

struct ShapeJob(CardInput);

impl CardJob for ShapeJob {
    fn step(&mut self, _: CardBudget, _: &dyn CardServices) -> CardTurn {
        let (content, size) = (&self.0.content, self.0.size);
        let width = content.number(&DESCRIPTOR, "strokeWidth").min(size[0].min(size[1]));
        let inner = [size[0] - width, size[1] - width];
        let corners = content.number(&DESCRIPTOR, "corners").round() as usize;
        let segments = match content.text(&DESCRIPTOR, "shape").as_str() {
            "rectangle" => rounded(width * 0.5, inner, content.number(&DESCRIPTOR, "radius")),
            "polygon" => ring(size, inner, corners, |_| 1.0),
            "star" => {
                let inset = content.number(&DESCRIPTOR, "inset");
                ring(size, inner, corners * 2, |index| if index % 2 == 0 { 1.0 } else { inset })
            }
            _ => rounded(width * 0.5, inner, f64::INFINITY),
        };
        let dash = content.number(&DESCRIPTOR, "dash");
        let stroke = (width > 0.0).then(|| CardStroke {
            dash: if dash > 0.0 { vec![dash, dash] } else { Vec::new() },
            join: CardJoin::Round,
            ..CardStroke::solid(content.color(&DESCRIPTOR, "stroke"), width)
        });
        let path = CardPath { segments, rule: CardRule::NonZero, fill: Some(content.color(&DESCRIPTOR, "fill")), stroke };
        CardTurn::Ready { drawing: CardDrawing { size, nodes: vec![CardNode::Path(path)] }, issues: Vec::new() }
    }
}

fn ring(size: [f64; 2], inner: [f64; 2], count: usize, reach: impl Fn(usize) -> f64) -> Vec<CardSegment> {
    let mut segments: Vec<_> = (0..count)
        .map(|index| {
            let (sin, cos) = (index as f64 / count as f64 * TAU - PI / 2.0).sin_cos();
            let to = [size[0] * 0.5 + cos * inner[0] * 0.5 * reach(index), size[1] * 0.5 + sin * inner[1] * 0.5 * reach(index)];
            if index == 0 { CardSegment::Move { to } } else { CardSegment::Line { to } }
        })
        .collect();
    segments.push(CardSegment::Close);
    segments
}

fn rounded(at: f64, [width, height]: [f64; 2], radius: f64) -> Vec<CardSegment> {
    const KAPPA: f64 = 0.552_284_749_830_793_4;
    let radius = if radius.is_finite() { let radius = radius.min(width * 0.5).min(height * 0.5); [radius, radius] } else { [width * 0.5, height * 0.5] };
    if radius[0] <= 0.0 || radius[1] <= 0.0 {
        return drawing::rectangle(at, at, width, height);
    }
    let [pull_x, pull_y] = radius.map(|radius| radius * (1.0 - KAPPA));
    let [rx, ry] = radius;
    let (left, top, right, bottom) = (at, at, at + width, at + height);
    vec![
        CardSegment::Move { to: [left + rx, top] },
        CardSegment::Line { to: [right - rx, top] },
        CardSegment::Cubic { ctrl1: [right - pull_x, top], ctrl2: [right, top + pull_y], to: [right, top + ry] },
        CardSegment::Line { to: [right, bottom - ry] },
        CardSegment::Cubic { ctrl1: [right, bottom - pull_y], ctrl2: [right - pull_x, bottom], to: [right - rx, bottom] },
        CardSegment::Line { to: [left + rx, bottom] },
        CardSegment::Cubic { ctrl1: [left + pull_x, bottom], ctrl2: [left, bottom - pull_y], to: [left, bottom - ry] },
        CardSegment::Line { to: [left, top + ry] },
        CardSegment::Cubic { ctrl1: [left, top + pull_y], ctrl2: [left + pull_x, top], to: [left + rx, top] },
        CardSegment::Close,
    ]
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

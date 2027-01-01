//! 🎯️ "Select same": which layers share a paint, a stroke weight, an opacity, a font or a type with the selected ones; twin of `🟦️.ts`.

/// 🎚️ Half of one 8-bit step: colours that show the same count as the same.
pub const SIMILARITY_TOLERANCE: f64 = 1.0 / 510.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Paint {
    Solid([f64; 4]),
    Gradient { kind: &'static str, stops: Vec<(f64, [f64; 4])> },
    Pattern { key: String, opacity: f64 },
}

#[derive(Clone, Debug)]
pub struct Item {
    pub id: String,
    pub kind: String,
    pub fill: Option<Paint>,
    pub stroke: Option<(Paint, f64)>,
    pub opacity: f64,
    pub font: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Criterion {
    Fill,
    Stroke,
    StrokeWidth,
    Kind,
    Appearance,
    Opacity,
    Font,
}

fn near(a: f64, b: f64, tolerance: f64) -> bool {
    (a - b).abs() <= tolerance
}

fn same_color(a: &[f64; 4], b: &[f64; 4], tolerance: f64) -> bool {
    a.iter().zip(b).all(|(a, b)| near(*a, *b, tolerance))
}

/// 🎨️ Whether two paints look alike; a gradient is compared by its kind and stops, not by where it lies.
pub fn same_paint(a: Option<&Paint>, b: Option<&Paint>, tolerance: f64) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Paint::Solid(a)), Some(Paint::Solid(b))) => same_color(a, b, tolerance),
        (Some(Paint::Pattern { key, opacity }), Some(Paint::Pattern { key: other, opacity: other_opacity })) => key == other && near(*opacity, *other_opacity, tolerance),
        (Some(Paint::Gradient { kind, stops }), Some(Paint::Gradient { kind: other, stops: others })) => {
            kind == other && stops.len() == others.len() && stops.iter().zip(others).all(|(a, b)| near(a.0, b.0, tolerance) && same_color(&a.1, &b.1, tolerance))
        }
        _ => false,
    }
}

fn matches(a: &Item, b: &Item, criterion: Criterion, tolerance: f64) -> bool {
    let colour = match (&a.stroke, &b.stroke) {
        (Some(a), Some(b)) => same_paint(Some(&a.0), Some(&b.0), tolerance),
        (a, b) => a.is_none() && b.is_none(),
    };
    let weight = match (&a.stroke, &b.stroke) {
        (Some(a), Some(b)) => near(a.1, b.1, 1e-9),
        (a, b) => a.is_none() && b.is_none(),
    };
    match criterion {
        Criterion::Kind => a.kind == b.kind,
        Criterion::Fill => same_paint(a.fill.as_ref(), b.fill.as_ref(), tolerance),
        Criterion::Stroke => colour,
        Criterion::StrokeWidth => weight,
        Criterion::Appearance => colour && weight && same_paint(a.fill.as_ref(), b.fill.as_ref(), tolerance),
        Criterion::Opacity => near(a.opacity, b.opacity, tolerance),
        Criterion::Font => a.font.is_some() && a.font == b.font,
    }
}

/// 🎯️ The ids of the items like any selected one, in the order of `items`; empty without a selection.
pub fn similar(items: &[Item], selected: &[String], criterion: Criterion, tolerance: f64) -> Vec<String> {
    let references: Vec<&Item> = items.iter().filter(|item| selected.contains(&item.id)).collect();
    items.iter().filter(|item| references.iter().any(|reference| matches(reference, item, criterion, tolerance))).map(|item| item.id.clone()).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

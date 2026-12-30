//! 🎞️ Combination track: scrubs the generated combination columns; every action glyph carries one factor field per column (γ·ψ of the action on its member in that column, 0 outside it), so the scalar field of the viewport follows the selected combination.

use super::combinations::Column;
use super::kit::Out;
use super::scene::projection_kit::tracks;
use super::scene::*;

pub(crate) const TRACK_COMBINATION: &str = "combination";

/// ✂️ The largest number of factor fields of one scene, over all glyphs and combinations.
const FIELD_BUDGET: usize = 65_536;

/// 🔢️ How many of the `columns` the track scrubs: every glyph and gamma band holds one field per stop, so their product stays within [`FIELD_BUDGET`].
pub(crate) fn stops(document: &super::model::En1990Snapshot, columns: usize) -> usize {
    (FIELD_BUDGET / (document.effects.len() + document.members.len()).max(1)).clamp(1, columns.max(1)).min(columns)
}

/// 🎞️ The columns the track scrubs: the first [`stops`] ones, the active one always among them.
pub(crate) fn scrubbed<'a>(document: &super::model::En1990Snapshot, columns: &'a [Column], active: Option<&Column>) -> std::borrow::Cow<'a, [Column]> {
    let stops = stops(document, columns.len());
    if stops == columns.len() {
        return columns.into();
    }
    let mut kept = columns[..stops].to_vec();
    if let (Some(active), Some(last)) = (active.filter(|active| kept.iter().all(|column| column.id != active.id)), kept.last_mut()) {
        *last = active.clone();
    }
    kept.into()
}

/// 🔖️ The field id carrying the factors of one combination column.
pub(crate) fn field_id(column: &Column) -> String {
    format!("combination:{}", column.id)
}

fn caption(column: &Column) -> (String, String) {
    let (en, de) = column.family.title();
    let lead = column.leading();
    (format!("{en} · {} · lead {lead}", column.combination.equation.label()), format!("{de} · {} · führend {lead}", column.combination.equation.label()))
}

/// 🎞️ Adds the combination track and the factor fields of every action glyph; nothing is added below two columns, since there is nothing to scrub.
pub(crate) fn project(document: &super::model::En1990Snapshot, columns: &[Column], active: Option<&Column>, out: &mut Out) {
    let stops: Vec<_> = columns.iter().map(|c| { let (en, de) = caption(c); (en, de, Some(field_id(c)), None) }).collect();
    let Some(track) = tracks::indexed(TRACK_COMBINATION, TrackKind::Combination, ("Combination", "Kombination"), stops) else { return };
    out.global();
    let first = field_id(active.unwrap_or(&columns[0]));
    out.entities = std::mem::take(&mut out.entities).into_iter().map(|mut e| {
        if matches!(e.geometry, Geometry::Load(_)) {
            let (action, member) = e.entity.id.split_once(':').unwrap_or((e.entity.id.as_str(), ""));
            let factors = super::combinations::factors_on_member(document, member, action, columns);
            let fields = columns.iter().zip(factors).map(|(c, factor)| ScalarField { id: field_id(c), unit: QuantityKind::Dimensionless, samples: FieldSamples::Instance { values: vec![factor.unwrap_or(0.0)] } }).collect();
            e.appearance.channel = ColourChannel::Fields { active: first.clone(), fields };
            e = e.sealed();
        }
        e
    }).collect();
    out.track(track);
}

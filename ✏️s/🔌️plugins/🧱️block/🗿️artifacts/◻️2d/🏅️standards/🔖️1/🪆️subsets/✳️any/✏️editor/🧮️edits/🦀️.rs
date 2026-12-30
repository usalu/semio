//! 🧮️ What every editing command of the block 2D editor does to the document: one mutation list per gesture, so one gesture
//! is one undo step, and a localized refusal instead of a silent no-op.

use semio_s_artifact_block_2d_model::{block2d_color, block2d_half_extent, block2d_is_rectangle, block2d_rim, Block2dHandleKind, Block2dHandleTemplate, Block2dSnapshot, BLOCK2D_CANVAS_SCALE};
use semio_s_artifact_block_2d_mutations::Block2dMutation;
use semio_s_artifact_block_2d_schema::next_id;
use semio_s_artifact_block_2d_mut_handles as handle_leaves;
use semio_s_artifact_block_2d_mut_meta as meta_leaves;
use semio_s_artifact_block_2d_mut_node_kind as kind_leaves;
use semio_s_plugin_block::{BlockAttribute, BlockAuthor, BlockCompatibilityRule};
use semio_s_plugin_block_exchange::{language, Language};
use crate::config::Block2dConfigMutation;
use semio_framework::kernel::Effect;
use semio_plugin::Emit;

/// 🪟️ The share of the rim radius within which a dragged handle snaps onto the rim.
pub const BLOCK2D_RIM_SNAP: f64 = 0.15;
/// 📋️ The clipboard schema of copied handles.
pub const BLOCK2D_CLIPBOARD_SCHEMA: &str = "block.2d.clipboard";

/// 🚫️ Why a gesture changed nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    NothingSelected,
    UnknownTarget,
    UnknownField,
    InvalidNumber,
    InvalidColor,
    EmptyValue,
    MissingRuleKind,
    DuplicateRule,
    DuplicateAttribute,
    UnknownExample,
    InvalidDocument,
}

impl Refusal {
    /// 🗣️ The notice in `language`.
    pub fn message(self, language: Language) -> &'static str {
        let (en, de) = match self {
            Self::NothingSelected => ("Select a handle or a handle kind first.", "Wählen Sie zuerst einen Griff oder eine Griffart aus."),
            Self::UnknownTarget => ("That entry is no longer in the block.", "Dieser Eintrag ist nicht mehr im Block."),
            Self::UnknownField => ("That field cannot be edited.", "Dieses Feld kann nicht bearbeitet werden."),
            Self::InvalidNumber => ("Enter a number; sizes and distances must be greater than zero.", "Geben Sie eine Zahl ein; Größen und Abstände müssen größer als null sein."),
            Self::InvalidColor => ("Enter a colour such as #3366cc or hsl(206 52% 48%).", "Geben Sie eine Farbe wie #3366cc oder hsl(206 52% 48%) ein."),
            Self::EmptyValue => ("This field must not be empty.", "Dieses Feld darf nicht leer sein."),
            Self::MissingRuleKind => ("A rule needs two existing handle kinds.", "Eine Regel braucht zwei vorhandene Griffarten."),
            Self::DuplicateRule => ("These two handle kinds already have a rule.", "Für diese zwei Griffarten gibt es bereits eine Regel."),
            Self::DuplicateAttribute => ("An attribute with this key already exists.", "Ein Attribut mit diesem Schlüssel existiert bereits."),
            Self::UnknownExample => ("Unknown example.", "Unbekanntes Beispiel."),
            Self::InvalidDocument => ("The text is not a block 2D document.", "Der Text ist kein Block-2D-Dokument."),
        };
        match language {
            Language::En => en,
            Language::De => de,
        }
    }
}

pub type Edits = Result<Vec<Block2dMutation>, Refusal>;

/// 📨️ The emission of a gesture: its mutations, else the notice of its refusal in `locale`.
pub fn answer(edits: Edits, locale: &str) -> Emit<Block2dMutation, Block2dConfigMutation> {
    match edits {
        Ok(mutations) => Emit::mutations(mutations),
        Err(refusal) => notice(refusal, locale),
    }
}

/// 📣️ The notice of `refusal`, silent in a view that states no supported language.
pub fn notice(refusal: Refusal, locale: &str) -> Emit<Block2dMutation, Block2dConfigMutation> {
    language(locale).map_or_else(Emit::default, |language| Emit::effect(Effect::Notify { message: refusal.message(language).to_string() }))
}

/// 🎯️ The selected handle and handle-kind ids of the `handle` interaction domain.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    pub handles: Vec<String>,
    pub kinds: Vec<String>,
}

impl Selection {
    /// 🔎️ Splits the canonical `handle:{id}` and `handleKind:{id}` targets.
    pub fn of<'a>(targets: impl IntoIterator<Item = &'a String>) -> Self {
        let mut selection = Self::default();
        for target in targets {
            if let Some(id) = target.strip_prefix("handle:") {
                selection.handles.push(id.to_string());
            } else if let Some(id) = target.strip_prefix("handleKind:") {
                selection.kinds.push(id.to_string());
            }
        }
        selection
    }
}

fn tidy(value: f64) -> f64 {
    (value * 1e9).round() / 1e9
}

fn number(text: &str) -> Result<f64, Refusal> {
    text.trim().replace(',', ".").parse::<f64>().ok().filter(|value| value.is_finite()).ok_or(Refusal::InvalidNumber)
}

fn handle_of<'a>(snapshot: &'a Block2dSnapshot, id: &str) -> Result<&'a Block2dHandleTemplate, Refusal> {
    snapshot.handles.iter().find(|handle| handle.id == id).ok_or(Refusal::UnknownTarget)
}

/// 🧭️ The middle of the widest angular gap between `occupied` angles; straight up on an empty rim.
pub fn free_angle(occupied: &[f64]) -> f64 {
    let turn = std::f64::consts::TAU;
    let mut angles: Vec<f64> = occupied.iter().filter(|angle| angle.is_finite()).map(|angle| angle.rem_euclid(turn)).collect();
    angles.sort_by(f64::total_cmp);
    let Some(last) = angles.last().copied() else { return -std::f64::consts::FRAC_PI_2 };
    let mut best = (angles[0] + turn - last, last);
    for pair in angles.windows(2) {
        if pair[1] - pair[0] > best.0 + 1e-9 {
            best = (pair[1] - pair[0], pair[0]);
        }
    }
    let middle = (best.1 + best.0 / 2.0).rem_euclid(turn);
    tidy(if middle > std::f64::consts::PI { middle - turn } else { middle })
}

fn new_handle_kind(snapshot: &Block2dSnapshot) -> Block2dHandleKind {
    let id = next_id(snapshot.handle_kinds.iter().map(|kind| kind.id.as_str()), "handle-kind-");
    Block2dHandleKind { id: id.clone(), name: id.clone(), label: id, color: "#888888".into(), default_wire_kind: "cable.link".into() }
}

/// 🌿️ Adds one handle of the selected kind (else the selected handle's, else the first, else a new one) into the widest free
/// gap of the rim.
pub fn add_handle(snapshot: &Block2dSnapshot, selection: &Selection) -> Edits {
    let chosen = selection
        .kinds
        .iter()
        .find(|id| snapshot.handle_kinds.iter().any(|kind| &kind.id == *id))
        .cloned()
        .or_else(|| selection.handles.iter().find_map(|id| handle_of(snapshot, id).ok()).map(|handle| handle.handle_kind.clone()))
        .or_else(|| snapshot.handle_kinds.first().map(|kind| kind.id.clone()));
    let mut edits: Vec<Block2dMutation> = Vec::new();
    let kind = chosen.unwrap_or_else(|| {
        let kind = new_handle_kind(snapshot);
        let id = kind.id.clone();
        edits.push(handle_leaves::create_handle_kind::create_handle_kind(kind));
        id
    });
    let angle = free_angle(&snapshot.handles.iter().map(|handle| handle.angle).collect::<Vec<_>>());
    let id = next_id(snapshot.handles.iter().map(|handle| handle.id.as_str()), "handle-");
    edits.push(handle_leaves::create_handle::create_handle(Block2dHandleTemplate { id, handle_kind: kind, angle, radius: tidy(block2d_rim(snapshot, angle)) }));
    Ok(edits)
}

/// 🗑️ Deletes `handles`, then the `kinds` with every handle and compatibility rule that references them.
fn delete(snapshot: &Block2dSnapshot, handles: &[String], kinds: &[String]) -> Edits {
    let kinds: Vec<&Block2dHandleKind> = snapshot.handle_kinds.iter().filter(|kind| kinds.contains(&kind.id)).collect();
    let doomed = |id: &str| kinds.iter().any(|kind| kind.id == id);
    let mut edits: Vec<Block2dMutation> = snapshot.handles.iter().filter(|handle| handles.contains(&handle.id) || doomed(&handle.handle_kind)).map(|handle| handle_leaves::delete_handle::delete_handle(handle.id.clone())).collect();
    edits.extend(snapshot.compatibility.iter().filter(|rule| doomed(&rule.source) || doomed(&rule.target)).map(|rule| meta_leaves::remove_compatibility_rule::remove_compatibility_rule::<Block2dMutation>(rule.id.clone())));
    edits.extend(kinds.iter().map(|kind| handle_leaves::delete_handle_kind::delete_handle_kind::<Block2dMutation>(kind.id.clone())));
    if edits.is_empty() { Err(Refusal::UnknownTarget) } else { Ok(edits) }
}

pub fn delete_selection(snapshot: &Block2dSnapshot, selection: &Selection) -> Edits {
    if selection.handles.is_empty() && selection.kinds.is_empty() {
        return Err(Refusal::NothingSelected);
    }
    delete(snapshot, &selection.handles, &selection.kinds)
}

pub fn remove_handle(snapshot: &Block2dSnapshot, id: &str) -> Edits {
    delete(snapshot, &[id.to_string()], &[])
}

pub fn remove_handle_kind(snapshot: &Block2dSnapshot, id: &str) -> Edits {
    delete(snapshot, &[], &[id.to_string()])
}

/// 👯️ Copies every selected handle into a free gap, and every selected handle kind under a new id.
pub fn duplicate_selection(snapshot: &Block2dSnapshot, selection: &Selection) -> Edits {
    let mut edits: Vec<Block2dMutation> = Vec::new();
    let mut kind_ids: Vec<String> = snapshot.handle_kinds.iter().map(|kind| kind.id.clone()).collect();
    for kind in snapshot.handle_kinds.iter().filter(|kind| selection.kinds.contains(&kind.id)) {
        let id = next_id(kind_ids.iter().map(String::as_str), "handle-kind-");
        kind_ids.push(id.clone());
        edits.push(handle_leaves::create_handle_kind::create_handle_kind(Block2dHandleKind { id: id.clone(), name: id, ..kind.clone() }));
    }
    let mut angles: Vec<f64> = snapshot.handles.iter().map(|handle| handle.angle).collect();
    let mut ids: Vec<String> = snapshot.handles.iter().map(|handle| handle.id.clone()).collect();
    for handle in snapshot.handles.iter().filter(|handle| selection.handles.contains(&handle.id)) {
        let id = next_id(ids.iter().map(String::as_str), "handle-");
        let angle = free_angle(&angles);
        ids.push(id.clone());
        angles.push(angle);
        edits.push(handle_leaves::create_handle::create_handle(Block2dHandleTemplate { id, handle_kind: handle.handle_kind.clone(), angle, radius: tidy(block2d_rim(snapshot, angle)) }));
    }
    if edits.is_empty() { Err(Refusal::NothingSelected) } else { Ok(edits) }
}

/// 🚚️ Moves the targeted handles by a canvas offset; a handle that lands near the rim snaps onto it unless the move is `free`.
pub fn translate(snapshot: &Block2dSnapshot, targets: &[String], dx: f64, dy: f64, free: bool) -> Edits {
    if !dx.is_finite() || !dy.is_finite() {
        return Err(Refusal::InvalidNumber);
    }
    let selection = Selection::of(targets);
    if selection.handles.is_empty() {
        return Err(Refusal::NothingSelected);
    }
    let edits: Vec<Block2dMutation> = snapshot
        .handles
        .iter()
        .filter(|handle| selection.handles.contains(&handle.id))
        .map(|handle| {
            let x = handle.radius * handle.angle.cos() + dx / BLOCK2D_CANVAS_SCALE;
            let y = handle.radius * handle.angle.sin() + dy / BLOCK2D_CANVAS_SCALE;
            let angle = y.atan2(x);
            let distance = x.hypot(y);
            let rim = block2d_rim(snapshot, angle);
            let radius = if !free && (distance - rim).abs() <= rim * BLOCK2D_RIM_SNAP { rim } else { distance };
            handle_leaves::move_handle::move_handle(handle.id.clone(), tidy(angle), tidy(radius))
        })
        .collect();
    if edits.is_empty() { Err(Refusal::UnknownTarget) } else { Ok(edits) }
}

/// 🔄️ Turns the targeted handles around the centre; a handle on the rim stays on it.
pub fn rotate(snapshot: &Block2dSnapshot, targets: &[String], delta: f64) -> Edits {
    if !delta.is_finite() {
        return Err(Refusal::InvalidNumber);
    }
    let selection = Selection::of(targets);
    if selection.handles.is_empty() {
        return Err(Refusal::NothingSelected);
    }
    let edits: Vec<Block2dMutation> = snapshot
        .handles
        .iter()
        .filter(|handle| selection.handles.contains(&handle.id))
        .map(|handle| {
            let (sin, cos) = (handle.angle + delta).sin_cos();
            let angle = sin.atan2(cos);
            let before = block2d_rim(snapshot, handle.angle);
            let radius = if (handle.radius - before).abs() <= before * 0.01 { block2d_rim(snapshot, angle) } else { handle.radius };
            handle_leaves::move_handle::move_handle(handle.id.clone(), tidy(angle), tidy(radius))
        })
        .collect();
    if edits.is_empty() { Err(Refusal::UnknownTarget) } else { Ok(edits) }
}

/// ✍️ One field of one handle: its kind, its angle in degrees or its distance from the centre.
pub fn patch_handle(snapshot: &Block2dSnapshot, id: &str, field: &str, value: &str) -> Edits {
    let handle = handle_of(snapshot, id)?;
    Ok(vec![match field {
        "kind" => {
            if !snapshot.handle_kinds.iter().any(|kind| kind.id == value) {
                return Err(Refusal::UnknownTarget);
            }
            handle_leaves::change_handle_handle_kind::change_handle_handle_kind(handle.id.clone(), value.to_string())
        }
        "angle" => handle_leaves::move_handle::move_handle(handle.id.clone(), tidy(number(value)?.to_radians()), handle.radius),
        "radius" => handle_leaves::move_handle::move_handle(handle.id.clone(), handle.angle, Some(number(value)?).filter(|radius| *radius > 0.0).ok_or(Refusal::InvalidNumber)?),
        _ => return Err(Refusal::UnknownField),
    }])
}

/// ✍️ One field of one handle kind.
pub fn patch_handle_kind(snapshot: &Block2dSnapshot, id: &str, field: &str, value: &str) -> Edits {
    if !snapshot.handle_kinds.iter().any(|kind| kind.id == id) {
        return Err(Refusal::UnknownTarget);
    }
    if value.trim().is_empty() {
        return Err(Refusal::EmptyValue);
    }
    let (id, value) = (id.to_string(), value.to_string());
    Ok(vec![match field {
        "name" => handle_leaves::rename_handle_kind::rename_handle_kind(id, value),
        "label" => handle_leaves::change_handle_kind_label::change_handle_kind_label(id, value),
        "color" => {
            block2d_color(&value).ok_or(Refusal::InvalidColor)?;
            handle_leaves::change_handle_kind_color::change_handle_kind_color(id, value)
        }
        "wire" => handle_leaves::change_handle_kind_default_wire_kind::change_handle_kind_default_wire_kind(id, value),
        _ => return Err(Refusal::UnknownField),
    }])
}

/// 🏷️ One field of the node kind, its shape or its description.
pub fn patch_node_kind(snapshot: &Block2dSnapshot, field: &str, value: &str) -> Edits {
    let optional = || Some(value.to_string()).filter(|text| !text.is_empty());
    Ok(vec![match field {
        "name" => kind_leaves::rename_node_kind::rename_node_kind(value.to_string()),
        "label" => kind_leaves::change_node_kind_label::change_node_kind_label(value.to_string()),
        "variant" => kind_leaves::change_node_kind_variant::change_node_kind_variant(optional()),
        "description" => kind_leaves::change_node_kind_description::change_node_kind_description(value.to_string()),
        "icon" => kind_leaves::change_node_kind_icon::change_node_kind_icon(optional()),
        "unit" => kind_leaves::change_node_kind_unit::change_node_kind_unit(optional()),
        "metaDescription" => meta_leaves::change_meta_description::change_meta_description(value.to_string()),
        "shape" | "radius" | "width" | "height" | "color" | "iconKind" => presentation(snapshot, field, value)?,
        _ => return Err(Refusal::UnknownField),
    }])
}

fn presentation(snapshot: &Block2dSnapshot, field: &str, value: &str) -> Result<Block2dMutation, Refusal> {
    let mut next = snapshot.presentation.clone();
    let text = Some(value.trim().to_string()).filter(|text| !text.is_empty());
    let size = || match &text {
        None => Ok(None),
        Some(text) => number(text).ok().filter(|size| *size > 0.0).map(Some).ok_or(Refusal::InvalidNumber),
    };
    match field {
        "shape" => match text.as_deref() {
            None | Some("circle") => {
                next.shape = text.clone();
                next.width = None;
                next.height = None;
            }
            Some("rectangle") => {
                let [half_width, half_height] = block2d_half_extent(snapshot);
                if !block2d_is_rectangle(&snapshot.presentation) {
                    next.width = Some(half_width * 2.0);
                    next.height = Some(half_height * 2.0);
                }
                next.shape = text.clone();
                next.radius = None;
            }
            Some(_) => return Err(Refusal::UnknownField),
        },
        "radius" => next.radius = size()?,
        "width" => next.width = size()?,
        "height" => next.height = size()?,
        "color" => {
            if text.as_deref().is_some_and(|color| block2d_color(color).is_none()) {
                return Err(Refusal::InvalidColor);
            }
            next.color = text.clone();
        }
        _ => next.icon_kind = text.clone(),
    }
    Ok(kind_leaves::update_presentation::update_presentation(next.shape, next.radius, next.width, next.height, next.color, next.icon_kind))
}

/// 🔗️ A two-way rule between two existing handle kinds that have none yet.
pub fn add_compatibility_rule(snapshot: &Block2dSnapshot, source: &str, target: &str) -> Edits {
    if [source, target].iter().any(|id| !snapshot.handle_kinds.iter().any(|kind| kind.id == *id)) {
        return Err(Refusal::MissingRuleKind);
    }
    if snapshot.compatibility.iter().any(|rule| (rule.source == source && rule.target == target) || (rule.source == target && rule.target == source)) {
        return Err(Refusal::DuplicateRule);
    }
    let id = next_id(snapshot.compatibility.iter().map(|rule| rule.id.as_str()), "compat-");
    Ok(vec![meta_leaves::add_compatibility_rule::add_compatibility_rule(BlockCompatibilityRule { id, source: source.into(), target: target.into(), bidirectional: true })])
}

pub fn remove_compatibility_rule(snapshot: &Block2dSnapshot, id: &str) -> Edits {
    if !snapshot.compatibility.iter().any(|rule| rule.id == id) {
        return Err(Refusal::UnknownTarget);
    }
    Ok(vec![meta_leaves::remove_compatibility_rule::remove_compatibility_rule(id.to_string())])
}

/// 🧩️ Adds, removes, renames or revalues one attribute; a rewrite keeps the row's place.
pub fn patch_attribute(snapshot: &Block2dSnapshot, key: &str, field: &str, value: &str) -> Edits {
    if field == "add" {
        let key = next_id(snapshot.attributes.iter().map(|attribute| attribute.key.as_str()), "attribute-");
        return Ok(vec![meta_leaves::add_attribute::add_attribute(BlockAttribute { key, value: value.into(), definition: None })]);
    }
    let index = snapshot.attributes.iter().position(|attribute| attribute.key == key).ok_or(Refusal::UnknownTarget)?;
    let remove: Block2dMutation = meta_leaves::remove_attribute::remove_attribute(key.to_string());
    let mut next = snapshot.attributes[index].clone();
    match field {
        "remove" => return Ok(vec![remove]),
        "value" => next.value = value.into(),
        "key" => {
            if value.trim().is_empty() {
                return Err(Refusal::EmptyValue);
            }
            if snapshot.attributes.iter().any(|attribute| attribute.key == value) {
                return Err(Refusal::DuplicateAttribute);
            }
            next.key = value.into();
        }
        _ => return Err(Refusal::UnknownField),
    }
    Ok(vec![remove, meta_leaves::add_attribute::add_attribute_at(next, index as u32)])
}

/// 👤️ Adds, removes or rewrites one author; a rewrite keeps the row's place.
pub fn patch_author(snapshot: &Block2dSnapshot, id: &str, field: &str, value: &str) -> Edits {
    if field == "add" {
        let id = next_id(snapshot.authors.iter().map(|author| author.id.as_str()), "author-");
        return Ok(vec![meta_leaves::add_author::add_author(BlockAuthor { id, name: value.into(), email: None })]);
    }
    let index = snapshot.authors.iter().position(|author| author.id == id).ok_or(Refusal::UnknownTarget)?;
    let remove: Block2dMutation = meta_leaves::remove_author::remove_author(id.to_string());
    let mut next = snapshot.authors[index].clone();
    match field {
        "remove" => return Ok(vec![remove]),
        "name" => next.name = value.into(),
        "email" => next.email = Some(value.to_string()).filter(|email| !email.is_empty()),
        _ => return Err(Refusal::UnknownField),
    }
    Ok(vec![remove, meta_leaves::add_author::add_author_at(next, index as u32)])
}

/// 📋️ The selected handles (and the handles of selected kinds) with the kinds they use, as a document fragment.
pub fn copied(snapshot: &Block2dSnapshot, selection: &Selection) -> Result<Block2dSnapshot, Refusal> {
    let handles: Vec<Block2dHandleTemplate> = snapshot.handles.iter().filter(|handle| selection.handles.contains(&handle.id) || selection.kinds.contains(&handle.handle_kind)).cloned().collect();
    let handle_kinds: Vec<Block2dHandleKind> = snapshot.handle_kinds.iter().filter(|kind| selection.kinds.contains(&kind.id) || handles.iter().any(|handle| handle.handle_kind == kind.id)).cloned().collect();
    if handles.is_empty() && handle_kinds.is_empty() {
        return Err(Refusal::NothingSelected);
    }
    Ok(Block2dSnapshot { handles, handle_kinds, ..Block2dSnapshot::default() })
}

/// 📌️ Pastes a fragment: unknown kinds come along, handles get new ids and leave an occupied angle for a free one.
pub fn pasted(snapshot: &Block2dSnapshot, fragment: &Block2dSnapshot) -> Edits {
    let mut edits: Vec<Block2dMutation> = fragment.handle_kinds.iter().filter(|kind| !snapshot.handle_kinds.iter().any(|own| own.id == kind.id)).map(|kind| handle_leaves::create_handle_kind::create_handle_kind(kind.clone())).collect();
    let mut angles: Vec<f64> = snapshot.handles.iter().map(|handle| handle.angle).collect();
    let mut ids: Vec<String> = snapshot.handles.iter().map(|handle| handle.id.clone()).collect();
    for handle in &fragment.handles {
        let id = next_id(ids.iter().map(String::as_str), "handle-");
        let occupied = angles.iter().any(|angle| (angle - handle.angle).sin().abs() < 0.01 && (angle - handle.angle).cos() > 0.0);
        let (angle, radius) = if occupied {
            let angle = free_angle(&angles);
            (angle, tidy(block2d_rim(snapshot, angle)))
        } else {
            (handle.angle, handle.radius)
        };
        ids.push(id.clone());
        angles.push(angle);
        edits.push(handle_leaves::create_handle::create_handle(Block2dHandleTemplate { id, handle_kind: handle.handle_kind.clone(), angle, radius }));
    }
    if edits.is_empty() { Err(Refusal::NothingSelected) } else { Ok(edits) }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

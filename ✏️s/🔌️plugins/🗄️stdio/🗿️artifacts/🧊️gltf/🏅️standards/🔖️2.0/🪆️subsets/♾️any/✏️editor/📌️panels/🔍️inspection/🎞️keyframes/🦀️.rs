//! 🎞️ Windowed animation keyframes, indexed once per visited sampler.
use super::*;
use std::cell::RefCell;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfAnimationPath;
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations::composite::{animation_track_layout, view_animation_keyframes, GltfAnimationKeyframeField as Field, GltfAnimationKeyframeView};

#[derive(Clone, Copy)]
struct Layout { keys: usize, components: usize, cubic: bool }
enum KeyRow {
    Field(Option<usize>, Field),
    Duplicate,
    Remove,
}

impl Layout {
    fn can_remove(self) -> bool { self.keys > if self.cubic { 2 } else { 1 } }
    fn width(self) -> Option<usize> { self.components.checked_mul(if self.cubic { 3 } else { 1 })?.checked_add(if self.can_remove() { 3 } else { 2 }) }
    fn len(self) -> Option<usize> { self.keys.checked_mul(self.width()?) }
    fn locate(self, index: usize) -> Option<(usize, KeyRow)> {
        let width = self.width()?;
        if index >= self.len()? { return None; }
        let key = index / width;
        let slot = index % width;
        if slot == 0 { return Some((key, KeyRow::Field(None, Field::Time))); }
        if slot == width - 1 { return Some((key, if self.can_remove() { KeyRow::Remove } else { KeyRow::Duplicate })); }
        if self.can_remove() && slot == width - 2 { return Some((key, KeyRow::Duplicate)); }
        let part = (slot - 1) / self.components;
        let field = match part { 0 => Field::Value, 1 if self.cubic => Field::IncomingTangent, 2 if self.cubic => Field::OutgoingTangent, _ => return None };
        Some((key, KeyRow::Field(Some((slot - 1) % self.components), field)))
    }
}

/// 🪟️ Adds one indexed section without allocating a row per keyframe.
pub(super) fn append(builder: PanelTreeBuilder, windows: &TreeWindows<'_>, snapshot: &GltfSnapshot, id: &str, animation: usize, locale: Locale, render: &impl Fn(&(usize, Row)) -> UiAssemblyResult<BuiltNode>) -> UiAssemblyResult<PanelTreeBuilder> {
    let Some(record) = snapshot.document.animations.get(animation) else { return Ok(builder) };
    let mut total = 0usize;
    let mut layouts = Vec::with_capacity(record.samplers.len());
    for sampler in 0..record.samplers.len() {
        let layout = animation_track_layout(&snapshot.document, animation, sampler).ok().map(|value| Layout { keys: value.key_count, components: value.components, cubic: value.cubic }).filter(|value| value.components > 0);
        let length = layout.and_then(Layout::len).filter(|length| *length > 0).unwrap_or(1);
        let Some(next) = total.checked_add(length) else { return Ok(builder) };
        layouts.push((total, next, layout.filter(|value| value.len().is_some_and(|length| length > 0))));
        total = next;
    }
    if total == 0 { return Ok(builder); }
    let cache: RefCell<Vec<Option<Option<GltfAnimationKeyframeView<'_>>>>> = RefCell::new((0..layouts.len()).map(|_| None).collect());
    builder.window_indexed_section(windows, "gltf-inspector.keyframes", Some(label(text(locale, "Keyframes", "Schlüsselbilder"))?), false, total, |position| {
        let sampler = layouts.partition_point(|(_, end, _)| *end <= position);
        let (start, _, layout) = layouts[sampler];
        let unavailable = || Row::Fact(format!("{} {sampler}", text(locale, "Sampler", "Sampler")), text(locale, "Keyframes cannot be read.", "Schlüsselbilder können nicht gelesen werden.").into());
        let Some((key, row)) = layout.and_then(|layout| layout.locate(position - start)) else { return render(&(position, unavailable())); };
        let mut cache = cache.borrow_mut();
        let track = cache[sampler].get_or_insert_with(|| view_animation_keyframes(snapshot, animation, sampler).ok());
        let Some(track) = track else { return render(&(position, unavailable())); };
        let weights = record.channels.iter().any(|channel| channel.sampler == sampler && channel.target.path == GltfAnimationPath::Weights);
        let row = match row {
            KeyRow::Field(component, field) => {
                let value = component.map_or_else(|| track.time(key), |component| track.value(key, component, field));
                let Some(value) = value else { return render(&(position, unavailable())); };
                keyframe_row(id, sampler, key, component, field, value, weights, locale)
            }
            KeyRow::Duplicate => keyframe_action(id, sampler, key, true, locale),
            KeyRow::Remove => keyframe_action(id, sampler, key, false, locale),
        };
        render(&(position, row))
    })
}

fn keyframe_action(id: &str, sampler: usize, key: usize, duplicate: bool, locale: Locale) -> Row {
    let (field, en, de) = if duplicate { ("keyDuplicate", "Duplicate key", "Schlüsselbild duplizieren") } else { ("keyRemove", "Remove key", "Schlüsselbild entfernen") };
    Row::Button {
        key: format!("keyframe.{sampler}.{key}.{field}"),
        caption: format!("{} {sampler} · {} {key}", text(locale, "Sampler", "Sampler"), text(locale, en, de)),
        action: "gltfSetProperty",
        args: vec![("id", id.to_string()), ("row", sampler.to_string()), ("key", key.to_string()), ("field", field.to_string())],
    }
}

/// 🧭️ The name of one component of a key: the axis of a vector or quaternion, the morph target of a weight.
fn component_name(component: usize, weights: bool) -> String {
    ["X", "Y", "Z", "W"].get(component).filter(|_| !weights).map_or_else(|| component.to_string(), |axis| axis.to_string())
}

#[expect(clippy::too_many_arguments, reason = "one key component and the command it dispatches")]
fn keyframe_row(id: &str, sampler: usize, key: usize, component: Option<usize>, field: Field, value: f64, weights: bool, locale: Locale) -> Row {
    let (field_id, en, de) = match field { Field::Time => ("keyTime", "Time", "Zeit"), Field::Value => ("keyValue", "Value", "Wert"), Field::IncomingTangent => ("keyIncomingTangent", "Incoming tangent", "Eingangstangente"), Field::OutgoingTangent => ("keyOutgoingTangent", "Outgoing tangent", "Ausgangstangente") };
    let caption = format!("{} {sampler} · {} {key} · {}{}", text(locale, "Sampler", "Sampler"), text(locale, "Key", "Schlüsselbild"), text(locale, en, de), component.map_or_else(String::new, |component| format!(" {}", component_name(component, weights))));
    let mut args = vec![("id", id.to_string()), ("row", sampler.to_string()), ("key", key.to_string()), ("field", field_id.to_string())];
    if let Some(component) = component { args.push(("component", component.to_string())); }
    input(format!("keyframe.{sampler}.{key}.{field_id}.{}", component.unwrap_or(0)), caption, InputKind::Number, (value as f32).to_string(), "gltfSetProperty", args)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn indexed_layout_maps_only_requested_rows() {
        let linear = Layout { keys: 1_000_000, components: 3, cubic: false };
        assert_eq!(linear.len(), Some(6_000_000));
        assert!(matches!(linear.locate(0), Some((0, KeyRow::Field(None, Field::Time)))));
        assert!(matches!(linear.locate(5_999_997), Some((999_999, KeyRow::Field(Some(2), Field::Value)))));
        assert!(matches!(linear.locate(5_999_998), Some((999_999, KeyRow::Duplicate))));
        assert!(matches!(linear.locate(5_999_999), Some((999_999, KeyRow::Remove))));
        let cubic = Layout { keys: 2, components: 3, cubic: true };
        assert_eq!(cubic.len(), Some(22));
        assert!(matches!(cubic.locate(4), Some((0, KeyRow::Field(Some(0), Field::IncomingTangent)))));
        assert!(matches!(cubic.locate(7), Some((0, KeyRow::Field(Some(0), Field::OutgoingTangent)))));
        assert!(matches!(cubic.locate(10), Some((0, KeyRow::Duplicate))));
        assert!(linear.locate(6_000_000).is_none());
        let Row::Input { caption, action, args, value, .. } = keyframe_row("animation-2", 3, 5, Some(1), Field::IncomingTangent, 0.123456789, false, Locale::De) else { panic!("expected input") };
        assert_eq!(action, "gltfSetProperty");
        assert!(caption.contains("Eingangstangente Y"), "{caption}");
        assert_eq!([component_name(3, false), component_name(3, true)], ["W", "3"]);
        assert_eq!(value, "0.12345679");
        assert_eq!(args, vec![("id", "animation-2".into()), ("row", "3".into()), ("key", "5".into()), ("field", "keyIncomingTangent".into()), ("component", "1".into())]);
    }
}

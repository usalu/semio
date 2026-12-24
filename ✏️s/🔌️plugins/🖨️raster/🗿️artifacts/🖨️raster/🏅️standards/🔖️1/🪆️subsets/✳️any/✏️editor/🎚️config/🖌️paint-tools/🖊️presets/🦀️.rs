//! 🖊️ Brush presets: named brush settings a user saves, chooses and deletes. The user's own ones persist as one text
//! value of the paint tool options (local, event-sourced with the config), one `size:hardness:opacity:flags:name` line
//! each in hundredths of a pixel and thousandths; the built-in ones are always there. Twin: `🟦️.ts`.

/// 📚️ The most presets a user saves.
pub const RASTER_BRUSH_PRESET_MAXIMUM: usize = 24;

/// 📏️ The most characters a preset name has.
pub const RASTER_BRUSH_PRESET_NAME_MAXIMUM: usize = 40;

/// 🖌️ One preset: its name (a built-in's id) and the brush it sets.
#[derive(Clone, Debug, PartialEq)]
pub struct BrushPreset {
    pub name: String,
    pub size: f64,
    pub hardness: f64,
    pub opacity: f64,
    pub pressure_size: bool,
    pub pressure_opacity: bool,
}

impl BrushPreset {
    /// 🎯️ The preset with every number on the grid its text form keeps.
    pub fn new(name: &str, size: f64, hardness: f64, opacity: f64, pressure_size: bool, pressure_opacity: bool) -> Self {
        let unit = |value: f64| (value.clamp(0.0, 1.0) * 1000.0).round() / 1000.0;
        Self { name: name.to_string(), size: (size.clamp(0.1, 4096.0) * 100.0).round() / 100.0, hardness: unit(hardness), opacity: unit(opacity), pressure_size, pressure_opacity }
    }

    /// ⚖️ Whether both set the same brush, whatever their names.
    pub fn sets_the_same(&self, other: &Self) -> bool {
        self.size == other.size && self.hardness == other.hardness && self.opacity == other.opacity && self.pressure_size == other.pressure_size && self.pressure_opacity == other.pressure_opacity
    }
}

/// 🧰️ The presets every user has: id, size, hardness, opacity, size pressure, opacity pressure.
pub const RASTER_BUILT_IN_PRESETS: [(&str, f64, f64, f64, bool, bool); 4] = [("fine", 3.0, 1.0, 1.0, true, false), ("soft", 48.0, 0.0, 1.0, true, false), ("hard", 24.0, 1.0, 1.0, true, false), ("airbrush", 96.0, 0.0, 0.2, false, true)];

fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.trim() == name && name.chars().count() <= RASTER_BRUSH_PRESET_NAME_MAXIMUM && !name.chars().any(char::is_control) && !RASTER_BUILT_IN_PRESETS.iter().any(|preset| preset.0 == name)
}

/// 🔎️ The user's presets of the text form, `None` unless every line is well formed and every name is used once.
pub fn parse_brush_presets(text: &str) -> Option<Vec<BrushPreset>> {
    let mut presets: Vec<BrushPreset> = Vec::new();
    for line in text.split('\n').filter(|_| !text.is_empty()) {
        let mut fields = line.splitn(5, ':');
        let mut number = |maximum: u32| fields.next()?.parse::<u32>().ok().filter(|value| *value <= maximum);
        let (size, hardness, opacity, flags) = (number(409_600)?, number(1000)?, number(1000)?, number(3)?);
        let name = fields.next()?;
        if size < 10 || !valid_name(name) || presets.len() == RASTER_BRUSH_PRESET_MAXIMUM || presets.iter().any(|preset| preset.name == name) { return None; }
        presets.push(BrushPreset::new(name, f64::from(size) / 100.0, f64::from(hardness) / 1000.0, f64::from(opacity) / 1000.0, flags & 1 != 0, flags & 2 != 0));
    }
    Some(presets)
}

/// ✍️ The text form of `presets`.
pub fn brush_presets_text(presets: &[BrushPreset]) -> String {
    presets.iter().map(|preset| format!("{}:{}:{}:{}:{}", (preset.size * 100.0).round() as u32, (preset.hardness * 1000.0).round() as u32, (preset.opacity * 1000.0).round() as u32, u32::from(preset.pressure_size) | u32::from(preset.pressure_opacity) << 1, preset.name)).collect::<Vec<_>>().join("\n")
}

/// 📚️ The built-in presets, then the user's in the order they were saved.
pub fn all_brush_presets(text: &str) -> Vec<BrushPreset> {
    RASTER_BUILT_IN_PRESETS.iter().map(|&(name, size, hardness, opacity, pressure_size, pressure_opacity)| BrushPreset::new(name, size, hardness, opacity, pressure_size, pressure_opacity)).chain(parse_brush_presets(text).unwrap_or_default()).collect()
}

/// 🏷️ The name of a preset saved without one: its size, hardness and opacity.
pub fn automatic_preset_name(brush: &BrushPreset) -> String {
    format!("{} px {}/{}", brush.size, (brush.hardness * 100.0).round(), (brush.opacity * 100.0).round())
}

/// 💾️ The text after saving `brush`: a preset of its name is replaced in place. `None` for a name that cannot be taken
/// and for one preset too many.
pub fn save_brush_preset(text: &str, brush: &BrushPreset) -> Option<String> {
    let mut presets = parse_brush_presets(text)?;
    if !valid_name(&brush.name) { return None; }
    match presets.iter().position(|preset| preset.name == brush.name) {
        Some(at) => presets[at] = brush.clone(),
        None if presets.len() < RASTER_BRUSH_PRESET_MAXIMUM => presets.push(brush.clone()),
        None => return None,
    }
    Some(brush_presets_text(&presets))
}

/// 🗑️ The text after deleting the user's preset `name`; `None` when the user has none of that name.
pub fn delete_brush_preset(text: &str, name: &str) -> Option<String> {
    let mut presets = parse_brush_presets(text)?;
    let at = presets.iter().position(|preset| preset.name == name)?;
    presets.remove(at);
    Some(brush_presets_text(&presets))
}

/// ⏭️ The preset after (or before) the first one that sets `current`; from a brush no preset sets, the first (or last).
pub fn stepped_brush_preset<'a>(presets: &'a [BrushPreset], current: &BrushPreset, forward: bool) -> Option<&'a BrushPreset> {
    let count = presets.len();
    let next = match presets.iter().position(|preset| preset.sets_the_same(current)) {
        Some(at) => (at + if forward { 1 } else { count - 1 }) % count,
        None if forward => 0,
        None => count.checked_sub(1)?,
    };
    presets.get(next)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

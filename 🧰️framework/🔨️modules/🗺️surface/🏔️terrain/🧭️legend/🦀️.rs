//! 🧭️ The legend of the terrain colouring in words and numbers, plus the locale and number rules every terrain overlay text shares.
//!
//! The React twin is `🗺️WorldTerrainLayer/🧭️legend/🟦️.tsx`; both answer the same JSON fixtures.

use crate::display::{catalog, colour, TerrainDisplayLabel, TerrainDisplayMode, TerrainSun};

/// 🗣️ The languages a locale reads; an unknown locale reads every language, since none is the default.
pub fn terrain_languages(locale: &str) -> &'static [&'static str] {
    match locale.split(['-', '_']).next().unwrap_or_default().to_ascii_lowercase().as_str() {
        "en" => &["en"],
        "de" => &["de"],
        _ => &["en", "de"],
    }
}

/// 🔢️ A number with the grouping and decimal mark of `language` and between `minimum` and `maximum` fraction digits.
pub fn terrain_number(value: f64, minimum: usize, maximum: usize, language: &str) -> String {
    let (group, decimal) = if language == "de" { ('.', ',') } else { (',', '.') };
    let scale = 10_f64.powi(maximum as i32);
    let rounded = (value.abs() * scale).round() / scale;
    let text = format!("{rounded:.maximum$}");
    let (integer, fraction) = text.split_once('.').unwrap_or((text.as_str(), ""));
    let mut fraction = fraction.to_owned();
    while fraction.len() > minimum && fraction.ends_with('0') {
        fraction.pop();
    }
    let mut result = String::new();
    if value < 0.0 && rounded != 0.0 {
        result.push('-');
    }
    for (index, digit) in integer.chars().enumerate() {
        if index > 0 && (integer.len() - index) % 3 == 0 {
            result.push(group);
        }
        result.push(digit);
    }
    if !fraction.is_empty() {
        result.push(decimal);
        result.push_str(&fraction);
    }
    result
}

/// 🟥️ One swatch and what it stands for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerrainLegendEntry {
    pub colour: [u8; 3],
    pub text: String,
}

/// 🗺️ The legend of one display mode and ramp; entries run from the bottom of the ramp upwards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerrainLegend {
    pub title: String,
    pub note: Option<String>,
    pub entries: Vec<TerrainLegendEntry>,
}

fn label<'a>(label: &'a TerrainDisplayLabel, language: &str) -> &'a str {
    if language == "de" { &label.de } else { &label.en }
}

fn legend_in(mode: TerrainDisplayMode, ramp_id: &str, range: Option<[f64; 2]>, sun: TerrainSun, language: &str) -> TerrainLegend {
    let german = language == "de";
    let catalog = catalog();
    let ramp = catalog.ramp(ramp_id).unwrap_or(&catalog.ramps[0]);
    let entry = |u: f64, v: f64, text: String| TerrainLegendEntry { colour: colour(mode, ramp, [u as f32, v as f32]), text };
    let number = |value: f64| terrain_number(value, 0, 1, language);
    let mode_label = catalog.modes.iter().find(|option| option.id == mode.id()).map_or(mode.id(), |option| label(&option.label, language));
    let title = if mode == TerrainDisplayMode::Hillshade { mode_label.to_owned() } else { format!("{mode_label} · {}", label(&ramp.label, language)) };
    let mut note = None;
    let entries: Vec<TerrainLegendEntry> = match mode {
        TerrainDisplayMode::Slope => {
            let words = if german { ["eben", "sanft", "mäßig", "steil", "sehr steil", "senkrecht"] } else { ["flat", "gentle", "moderate", "steep", "very steep", "vertical"] };
            [0.0, 15.0, 30.0, 45.0, 60.0, 90.0].into_iter().zip(words).map(|(degrees, word)| entry(0.5, degrees / catalog.slope_maximum_degrees, format!("{}° {word}", number(degrees)))).collect()
        }
        TerrainDisplayMode::Aspect => {
            let words = if german { ["nach Norden geneigt", "nach Osten geneigt", "nach Süden geneigt", "nach Westen geneigt"] } else { ["faces north", "faces east", "faces south", "faces west"] };
            let compass = [(0.5, 1.0), (1.0, 0.5), (0.5, 0.0), (0.0, 0.5)];
            let mut entries: Vec<_> = compass.into_iter().zip(words).enumerate().map(|(index, ((u, v), word))| entry(u, v, format!("{}° {word}", number(index as f64 * 90.0)))).collect();
            entries.push(entry(0.5, 0.5, if german { "eben, ohne Richtung" } else { "flat, no direction" }.to_owned()));
            entries
        }
        TerrainDisplayMode::Hillshade => {
            note = Some(if german {
                format!("Sonnenazimut {}°, Sonnenhöhe {}°", number(f64::from(sun.azimuth_degrees)), number(f64::from(sun.altitude_degrees)))
            } else {
                format!("Sun azimuth {}°, sun altitude {}°", number(f64::from(sun.azimuth_degrees)), number(f64::from(sun.altitude_degrees)))
            });
            let words = if german { ["im Schatten", "halb beleuchtet", "voll beleuchtet"] } else { ["in shadow", "half lit", "fully lit"] };
            [0.0, 0.5, 1.0].into_iter().zip(words).map(|(shade, word)| entry(0.5, shade, format!("{} % {word}", number(shade * 100.0)))).collect()
        }
        TerrainDisplayMode::Elevation => range.map_or_else(Vec::new, |[low, high]| {
            let steps: &[f64] = if high > low { &[0.0, 0.25, 0.5, 0.75, 1.0] } else { &[0.0] };
            steps.iter().map(|&step| {
                let end = if step == 0.0 { if german { " tiefster Punkt" } else { " lowest point" } } else if step == 1.0 { if german { " höchster Punkt" } else { " highest point" } } else { "" };
                entry(0.5, step, format!("{} m{end}", number(low + (high - low) * step)))
            }).collect()
        }),
    };
    TerrainLegend { title, note, entries }
}

/// 📚️ The legend of persisted mode and ramp identifiers in `locale`; `range` is the elevation span in metres and `sun` lights the hillshade.
pub fn terrain_legend(mode: &str, ramp: &str, range: Option<[f64; 2]>, sun: TerrainSun, locale: &str) -> TerrainLegend {
    let mode = TerrainDisplayMode::from_id(mode).unwrap_or_default();
    let range = range.filter(|range| range.iter().all(|value| value.is_finite()));
    let mut models = terrain_languages(locale).iter().map(|language| legend_in(mode, ramp, range, sun, language));
    let mut legend = models.next().expect("every locale reads at least one language");
    for model in models {
        legend.title = format!("{} / {}", legend.title, model.title);
        legend.note = legend.note.zip(model.note).map(|(first, second)| format!("{first} / {second}"));
        for (entry, other) in legend.entries.iter_mut().zip(model.entries) {
            entry.text = format!("{} / {}", entry.text, other.text);
        }
    }
    legend
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

//! 🚦️ What the terrain is doing or why it failed, in English and German.
//!
//! The React twin is `🗺️WorldTerrainLayer/🚦️load-status/🟦️.ts`; both answer the same JSON fixtures.

use crate::legend::{terrain_languages, terrain_number};

/// 💥️ Why no terrain can be shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerrainLoadFailure {
    Data,
    Engine,
    Grid,
    Source,
}

/// 🧮️ The state of the visible tiles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TerrainTileCounts {
    pub total: usize,
    pub loaded: usize,
    pub failed: usize,
    pub retrying: usize,
    pub stopped: bool,
    pub pick: bool,
    pub stroke_limited: bool,
}

/// 🚥️ The terrain layer's current condition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerrainLoadStatus {
    Engine,
    Failed(TerrainLoadFailure),
    Tiles(TerrainTileCounts),
}

/// 🪧️ The status in words and the actions it offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerrainLoadNotice {
    pub progress: String,
    pub alert: String,
    pub retry: bool,
    pub cancel: bool,
}

fn localized(locale: &str, text: impl Fn(&str) -> String) -> String {
    let mut spoken = terrain_languages(locale).iter().map(|language| text(language));
    let first = spoken.next().unwrap_or_default();
    match spoken.next() {
        Some(second) if !first.is_empty() => format!("{first} | {second}"),
        _ => first,
    }
}

/// 🔘️ The label of the retry (`true`) or cancel action.
pub fn terrain_load_action_label(retry: bool, locale: &str) -> String {
    localized(locale, |language| match (retry, language == "de") {
        (true, false) => "Retry",
        (true, true) => "Erneut versuchen",
        (false, false) => "Stop loading",
        (false, true) => "Laden abbrechen",
    }.to_owned())
}

fn progress(status: TerrainLoadStatus, language: &str) -> String {
    let german = language == "de";
    let number = |value: usize| terrain_number(value as f64, 0, 0, language);
    match status {
        TerrainLoadStatus::Engine => if german { "Geländeansicht wird geladen…" } else { "Loading terrain view…" }.to_owned(),
        TerrainLoadStatus::Failed(_) => String::new(),
        TerrainLoadStatus::Tiles(TerrainTileCounts { total, loaded, failed, retrying, stopped, .. }) => {
            if loaded + failed >= total {
                return String::new();
            }
            let (loaded, total) = (number(loaded), number(total));
            if stopped {
                return if german { format!("Laden des Geländes abgebrochen: {loaded} von {total} Kacheln.") } else { format!("Terrain loading stopped: {loaded} of {total} tiles.") };
            }
            let mut text = if german { format!("Gelände wird geladen: {loaded} von {total} Kacheln.") } else { format!("Loading terrain: {loaded} of {total} tiles.") };
            if retrying > 0 {
                let count = number(retrying);
                text.push(' ');
                text.push_str(&match (german, retrying == 1) {
                    (true, true) => format!("{count} Kachel wird erneut geladen."),
                    (true, false) => format!("{count} Kacheln werden erneut geladen."),
                    (false, true) => format!("Retrying {count} tile."),
                    (false, false) => format!("Retrying {count} tiles."),
                });
            }
            text
        }
    }
}

fn alert(status: TerrainLoadStatus, language: &str) -> String {
    let german = language == "de";
    let number = |value: usize| terrain_number(value as f64, 0, 0, language);
    match status {
        TerrainLoadStatus::Engine => String::new(),
        TerrainLoadStatus::Failed(failure) => {
            let (english, deutsch) = match failure {
                TerrainLoadFailure::Data => ("The terrain description could not be read. Reopen the terrain.", "Die Geländebeschreibung konnte nicht gelesen werden. Das Gelände erneut öffnen."),
                TerrainLoadFailure::Engine => ("The terrain view could not be started. Try again.", "Die Geländeansicht konnte nicht gestartet werden. Erneut versuchen."),
                TerrainLoadFailure::Grid => ("The elevation grid was rejected. Check its size and values.", "Das Höhenraster wurde abgelehnt. Größe und Werte prüfen."),
                TerrainLoadFailure::Source => ("No elevation source is configured. Create or import an elevation grid.", "Keine Höhenquelle ist konfiguriert. Ein Höhenraster erstellen oder importieren."),
            };
            if german { deutsch } else { english }.to_owned()
        }
        TerrainLoadStatus::Tiles(TerrainTileCounts { total, failed, pick, stroke_limited, .. }) => {
            let mut parts = Vec::new();
            if failed > 0 {
                let (count, total) = (number(failed), number(total));
                parts.push(if german {
                    format!("{count} von {total} Geländekacheln {} nicht geladen werden. Zum Nachladen erneut versuchen.", if failed == 1 { "konnte" } else { "konnten" })
                } else {
                    format!("{count} of {total} terrain tiles could not be loaded. Retry to load them.")
                });
            }
            if pick {
                parts.push(if german { "Der Punkt unter dem Zeiger konnte nicht gelesen werden. Den Zeiger bewegen und erneut versuchen." } else { "The point under the pointer could not be read. Move the pointer and try again." }.to_owned());
            }
            if stroke_limited {
                parts.push(if german { "Der Pinselstrich ist zu groß. Verwende einen kleineren Radius oder einen kürzeren Strich." } else { "The brush stroke is too large. Use a smaller radius or a shorter stroke." }.to_owned());
            }
            parts.join(" ")
        }
    }
}

/// 🗣️ The words and actions of a status in `locale`.
pub fn terrain_load_notice(status: TerrainLoadStatus, locale: &str) -> TerrainLoadNotice {
    let tiles = match status {
        TerrainLoadStatus::Tiles(tiles) => Some(tiles),
        _ => None,
    };
    let pending = tiles.map_or(0, |tiles| tiles.total.saturating_sub(tiles.loaded + tiles.failed));
    TerrainLoadNotice {
        progress: localized(locale, |language| progress(status, language)),
        alert: localized(locale, |language| alert(status, language)),
        retry: tiles.map_or(status == TerrainLoadStatus::Failed(TerrainLoadFailure::Engine), |tiles| tiles.failed > 0 || tiles.retrying > 0 || (tiles.stopped && pending > 0)),
        cancel: pending > 0 && tiles.is_some_and(|tiles| !tiles.stopped),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

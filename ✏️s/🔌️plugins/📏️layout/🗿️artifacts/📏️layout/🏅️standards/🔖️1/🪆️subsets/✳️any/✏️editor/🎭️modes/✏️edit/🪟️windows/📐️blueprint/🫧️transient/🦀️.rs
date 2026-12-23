//! 🫧️ Ephemeral Layout interaction state bound to one exact Blueprint or Preview window.

use crate::modes::edit::tools::transform::LayoutTransformToolState;
use semio_s_artifact_layout_layout_model::LayoutDropPreviewState;
use semio_framework_value_derive::{FromValue, ToValue};

/// 📦️ The most kinds of loss one export report keeps.
pub const LAYOUT_EXPORT_LOSS_ROWS: usize = 8;

/// ⚠️ One kind of content an export changed or lost: its diagnostic code, the first link or frame concerned and how many.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct LayoutExportLoss {
    pub code: String,
    pub subject: String,
    pub count: u32,
}

/// 📋️ What the last export changed or lost: at most [`LAYOUT_EXPORT_LOSS_ROWS`] kinds and the number of kinds left out.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct LayoutExportReport {
    pub losses: Vec<LayoutExportLoss>,
    pub more: u32,
}

impl LayoutExportReport {
    /// 🧮️ Groups `(code, subject)` losses by code in first-seen order; `None` for a clean export.
    pub fn of(losses: impl IntoIterator<Item = (String, String)>) -> Option<Self> {
        let mut rows: Vec<LayoutExportLoss> = Vec::new();
        for (code, subject) in losses {
            match rows.iter_mut().find(|row| row.code == code) {
                Some(row) => row.count = row.count.saturating_add(1),
                None => rows.push(LayoutExportLoss { code, subject, count: 1 }),
            }
        }
        let more = rows.len().saturating_sub(LAYOUT_EXPORT_LOSS_ROWS) as u32;
        rows.truncate(LAYOUT_EXPORT_LOSS_ROWS);
        (!rows.is_empty()).then_some(Self { losses: rows, more })
    }

    /// 🗣️ The report as display lines in the window's language.
    pub fn lines(&self, locale: semio_plugin::Locale) -> Vec<String> {
        let pick = |en: &'static str, de: &'static str| if matches!(locale, semio_plugin::Locale::De) { de } else { en };
        let mut lines = vec![pick("⚠ The last export changed or lost content", "⚠ Der letzte Export hat Inhalte verändert oder verloren").to_owned()];
        for row in &self.losses {
            let label = match row.code.as_str() {
                "layout.export.image-placeholder" => pick("Image without preview, shown as a placeholder", "Bild ohne Vorschau, als Platzhalter dargestellt"),
                "layout.export.image-dropped" => pick("Image not carried by this format", "Bild wird von diesem Format nicht übernommen"),
                "layout.export.card-geometry-only" => pick("Card exported as geometry only", "Karte nur als Geometrie exportiert"),
                "layout.export.card-outlines" => pick("Card exported as outlines", "Karte als Umrisse exportiert"),
                "layout.export.card-picture" => pick("Card exported as a picture", "Karte als Bild exportiert"),
                "layout.export.original-unavailable" => pick("Original unavailable, exported from the preview", "Original nicht verfügbar, aus der Vorschau exportiert"),
                other => other,
            };
            let others = if row.count > 1 { format!(" (+{})", row.count - 1) } else { String::new() };
            lines.push(format!("{label}: {}{others}", row.subject));
        }
        if self.more > 0 {
            lines.push(format!("+{} {}", self.more, pick("further kinds", "weitere Arten")));
        }
        lines
    }
}

semio_framework_value::artifact_retire_struct!(LayoutExportLoss { code, subject, count });
semio_framework_value::artifact_retire_struct!(LayoutExportReport { losses, more });

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct LayoutWindowTransient {
    pub drop_preview: LayoutDropPreviewState,
    /// 🛠️ The Blueprint window's in-flight transform-tool gesture: statechart configuration and open transaction,
    /// persisted between dispatches so one streamed gumball gesture stays ONE transaction; `None` at rest. Boxed: the
    /// window transient publishes through the ephemeral ownership transfer, whose inline bound an inline state exceeds.
    #[value(default)]
    pub transform_tool: Option<Box<LayoutTransformToolState>>,
    /// 📋️ What the last export changed or lost; shown in the Blueprint window until the next export.
    #[value(default)]
    pub export_report: Option<Box<LayoutExportReport>>,
}

semio_framework_value::artifact_retire_struct!(LayoutWindowTransient { drop_preview, transform_tool, export_report });

semio_plugin::transient_root! {
    state: LayoutWindowTransient,
    mutation: LayoutWindowTransientMutation,
    diff: LayoutWindowTransientDiff,
    owner: "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📐️blueprint/🫧️transient",
    kind: "set-window-transient",
    display_name: "Set Layout Window Transient",
    payload_schema: "layout.windowtransient",
    envelope: "s.layout.layout.windowtransient",
    extension: "layoutwindowtransient",
    fields: { drop_preview: LayoutDropPreviewState, transform_tool: Option<Box<LayoutTransformToolState>>, export_report: Option<Box<LayoutExportReport>> },
}

semio_plugin::window_transient_owners! {
    state: LayoutWindowTransient,
    mutation: LayoutWindowTransientMutation,
    windows: {
        LayoutBlueprintWindowTransientOwner => super::LAYOUT_PLAY_WINDOW_BLUEPRINT,
        LayoutPreviewWindowTransientOwner => crate::modes::edit::windows::preview::LAYOUT_PLAY_WINDOW_PREVIEW,
    },
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

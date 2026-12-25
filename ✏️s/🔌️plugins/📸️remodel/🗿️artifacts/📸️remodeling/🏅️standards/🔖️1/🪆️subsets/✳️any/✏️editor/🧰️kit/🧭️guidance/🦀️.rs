//! 🧭️ What to do next, in plain words: the state of a document read as advice, including which pictures to take again.

use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{MeshSource, RemodelingSnapshot};

/// 🖼️ Fewest pictures an object should be photographed with.
const MINIMUM_PICTURES: u32 = 8;
/// 🔢️ Most picture numbers one sentence names.
const NAMED_PICTURES: usize = 12;

/// 📸️ One stream: its name, its picture count and the pictures the last run could not place.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StreamFacts {
    pub name: String,
    pub pictures: u32,
    pub unplaced: Vec<u32>,
}

/// 📊️ The measures of the last run.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RunFacts {
    pub reprojection_rms_px: f64,
    pub mean_track_length: f64,
    pub dense_coverage_ratio: f64,
    pub filled_area_share: f64,
}

/// 🗃️ Everything the advice is derived from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    pub streams: Vec<StreamFacts>,
    pub has_mesh: bool,
    pub run: Option<RunFacts>,
}

/// 💬️ One piece of advice: a stable code and the sentence in both languages.
#[derive(Clone, Debug, PartialEq)]
pub struct Advice {
    pub code: &'static str,
    pub en: String,
    pub de: String,
}

fn advice_of(code: &'static str, en: impl Into<String>, de: impl Into<String>) -> Advice {
    Advice { code, en: en.into(), de: de.into() }
}

fn numbers(indices: &[u32]) -> String {
    let named = indices.iter().take(NAMED_PICTURES).map(u32::to_string).collect::<Vec<_>>().join(", ");
    if indices.len() > NAMED_PICTURES { format!("{named}, …") } else { named }
}

/// 🧭️ The advice for `facts`, most pressing first.
pub fn advise(facts: &Facts) -> Vec<Advice> {
    let pictures: u32 = facts.streams.iter().map(|stream| stream.pictures).sum();
    if pictures == 0 {
        return if facts.has_mesh {
            vec![advice_of("imported-mesh", "This mesh was imported. You can look at it, edit it and export it.", "Dieses Netz wurde importiert. Es kann angesehen, bearbeitet und exportiert werden.")]
        } else {
            vec![advice_of("add-pictures", "Add photos or a video in the Capture mode to begin.", "Zum Beginnen im Modus Aufnahme Fotos oder ein Video hinzufügen.")]
        };
    }
    let mut advice = Vec::new();
    if pictures < MINIMUM_PICTURES {
        advice.push(advice_of("more-pictures", format!("Only {pictures} pictures. Take at least {MINIMUM_PICTURES}, better 30, each overlapping the next by about two thirds."), format!("Nur {pictures} Bilder. Mindestens {MINIMUM_PICTURES}, besser 30 aufnehmen, jedes zu etwa zwei Dritteln mit dem nächsten überlappend.")));
    }
    let Some(run) = facts.run else {
        advice.push(advice_of("start-run", "Start the reconstruction with the Reconstruction tool.", "Die Rekonstruktion mit dem Werkzeug Rekonstruktion starten."));
        return advice;
    };
    for stream in facts.streams.iter().filter(|stream| !stream.unplaced.is_empty()) {
        let (name, count, list) = (&stream.name, stream.unplaced.len(), numbers(&stream.unplaced));
        advice.push(advice_of("retake-pictures", format!("{count} pictures of “{name}” could not be placed (numbers {list}). Photograph those views again with more overlap."), format!("{count} Bilder von „{name}“ konnten nicht eingeordnet werden (Nummern {list}). Diese Ansichten mit mehr Überlappung erneut aufnehmen.")));
    }
    if run.reprojection_rms_px > 1.5 {
        advice.push(advice_of("rough-cameras", "The camera positions fit only roughly. Keep the zoom fixed and hold still, so pictures stay sharp.", "Die Kamerapositionen passen nur grob. Den Zoom nicht verändern und ruhig halten, damit die Bilder scharf bleiben."));
    }
    if run.mean_track_length > 0.0 && run.mean_track_length < 3.0 {
        advice.push(advice_of("little-overlap", "Most points are seen in very few pictures. Take smaller steps between pictures.", "Die meisten Punkte sind nur in sehr wenigen Bildern zu sehen. Kleinere Schritte zwischen den Aufnahmen machen."));
    }
    if run.dense_coverage_ratio > 0.0 && run.dense_coverage_ratio < 0.5 {
        advice.push(advice_of("weak-depth", "Large areas have no depth. Plain or shiny surfaces need soft, even light and some visible texture.", "Große Flächen haben keine Tiefe. Glatte oder glänzende Oberflächen brauchen weiches, gleichmäßiges Licht und sichtbare Struktur."));
    }
    if run.filled_area_share >= 0.1 {
        let share = (run.filled_area_share * 100.0).floor();
        advice.push(advice_of("unseen-sides", format!("{share} % of the surface was closed without being seen. Photograph the missing sides, the top and, if possible, the underside."), format!("{share} % der Oberfläche wurden geschlossen, ohne gesehen worden zu sein. Die fehlenden Seiten, die Oberseite und möglichst die Unterseite aufnehmen.")));
    }
    if !facts.has_mesh {
        advice.push(advice_of("no-mesh", "No surface was made. Check the pictures named above, then run again.", "Es entstand keine Oberfläche. Die oben genannten Bilder prüfen und erneut rechnen."));
    }
    if advice.is_empty() {
        advice.push(advice_of("all-good", "The capture looks complete. Nothing has to be photographed again.", "Die Aufnahme wirkt vollständig. Nichts muss erneut aufgenommen werden."));
    }
    advice
}

/// 🗃️ Reads the facts of a document; a camera of picture `index` in stream number `n` is named `cam-{n << 32 | index}`.
pub fn facts_of(scene: &RemodelingSnapshot) -> Facts {
    let placed: std::collections::BTreeSet<&str> = scene.results.trajectory.iter().flat_map(|trajectory| trajectory.poses.iter().map(|pose| pose.camera_id.as_str())).collect();
    let streams = scene.streams.iter().enumerate().map(|(ordinal, stream)| StreamFacts {
        name: stream.name.clone(),
        pictures: u32::try_from(stream.frames.len()).unwrap_or(u32::MAX),
        unplaced: if placed.is_empty() { Vec::new() } else { stream.frames.iter().map(|frame| frame.index).filter(|index| !placed.contains(format!("cam-{}", ((ordinal as u64) << 32) | u64::from(*index)).as_str())).collect() },
    });
    let run = scene.results.qc.as_ref().map(|qc| RunFacts {
        reprojection_rms_px: f64::from(qc.reprojection_rms_px),
        mean_track_length: f64::from(qc.mean_track_length),
        dense_coverage_ratio: f64::from(qc.dense_coverage_ratio),
        filled_area_share: qc.watertight.as_ref().and_then(|report| report.filled_area_share).map_or(0.0, f64::from),
    });
    Facts { streams: streams.collect(), has_mesh: scene.results.mesh.source != MeshSource::Placeholder, run }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

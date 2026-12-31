//! 🧭️ What to do next, in plain words: the state of a document read as advice, including which pictures to take again.

use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{MediaStream, MeshSource, RemodelingSnapshot};

/// 🖼️ Fewest pictures an object should be photographed with.
const MINIMUM_PICTURES: u32 = 8;
/// 🔢️ Most picture numbers one sentence names.
const NAMED_PICTURES: usize = 12;

/// 📐️ Degrees of the circle around the object one camera stands for when its neighbours are far.
const VIEW_REACH_DEGREES: f64 = 30.0;
/// 🩹️ Shares of the surface closed unseen, and of its edges left open, from which a result is fair or poor.
const FILLED_SHARE_FAIR: f64 = 0.1;
const FILLED_SHARE_POOR: f64 = 0.4;
const OPEN_SHARE_FAIR: f64 = 0.02;
const OPEN_SHARE_POOR: f64 = 0.1;
/// 🏷️ Report warnings a run records about its pictures, each followed by `:stream:index`.
pub const FRAME_BLURRED: &str = "frame-blurred";
pub const FRAME_UNREADABLE: &str = "frame-unreadable";
pub const FRAME_UNPLACED: &str = "frame-unplaced";
/// 🧾️ Report warning of a run that recorded its pictures, so none of them is inferred.
pub const FRAMES_RECORDED: &str = "frames-recorded";

/// 📸️ One stream: its name, its picture count and the pictures the last run rejected or could not place.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StreamFacts {
    pub name: String,
    pub pictures: u32,
    pub unplaced: Vec<u32>,
    pub blurred: Vec<u32>,
    pub unreadable: Vec<u32>,
}

/// 📊️ The measures of the last run.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RunFacts {
    pub reprojection_rms_px: f64,
    pub mean_track_length: f64,
    pub dense_coverage_ratio: f64,
    pub filled_area_share: f64,
    pub open_edge_share: f64,
    pub used_pictures: u32,
    pub orbit_share: Option<f64>,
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

/// 🕳️ The share of a surface's edges that border a hole or a ragged rim; every other edge is shared by two triangles.
fn open_edge_share(boundary: u32, triangles: u32) -> f64 {
    if boundary == 0 {
        return 0.0;
    }
    2.0 * f64::from(boundary) / (3.0 * f64::from(triangles) + f64::from(boundary))
}

/// 🩹️ Whether the surface has holes or large patches nobody photographed.
fn surface_broken(run: &RunFacts) -> bool {
    run.filled_area_share >= FILLED_SHARE_FAIR || run.open_edge_share >= OPEN_SHARE_FAIR
}

/// 🛑️ Why a run made no model, as the person who took the pictures can act on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    SameSpot,
    NoSharedDetail,
    NoTexture,
    TooDark,
    RepeatedPattern,
    Blurred { sharp: u64, pictures: u64 },
    TooFewPictures { usable: u64 },
    NoSurface,
    FixedCameraConstraints,
    /// 🧱️ A limit or a stopped run; the pictures are not at fault.
    Internal,
}

impl Refusal {
    /// 💬️ The reason and then at most two tips that fit it, each in English and German.
    pub fn sentences(self) -> Vec<(String, String)> {
        let say = |en: &str, de: &str| (en.to_string(), de.to_string());
        let around = || say("Walk around the object between pictures.", "Zwischen den Aufnahmen um das Objekt herumgehen.");
        let overlap = || say("Take them closer together so that neighbours overlap.", "Die Bilder dichter aufnehmen, sodass sich benachbarte überlappen.");
        let textured = || say("Matt, textured surfaces work; shiny, clear or plain ones do not.", "Matte, strukturierte Flächen gelingen; glänzende, durchsichtige oder einfarbige nicht.");
        let light = || say("Use soft, even light.", "Für weiches, gleichmäßiges Licht sorgen.");
        let still = || say("Hold still while taking them, in good light.", "Beim Aufnehmen ruhig halten und für gutes Licht sorgen.");
        match self {
            Self::SameSpot => vec![say("The pictures were taken from the same spot.", "Die Bilder wurden vom selben Standpunkt aus aufgenommen."), around()],
            Self::NoSharedDetail => vec![say("The pictures share too few details.", "Die Bilder haben zu wenige gemeinsame Details."), overlap(), textured()],
            Self::NoTexture => vec![say("The pictures show too little detail.", "Die Bilder zeigen zu wenige Details."), textured(), light()],
            Self::TooDark => vec![say("The pictures are too dark.", "Die Bilder sind zu dunkel."), light()],
            Self::RepeatedPattern => vec![say("Parts of the object look alike and are mistaken for each other.", "Teile des Objekts sehen gleich aus und werden verwechselt."), say("Put something that sets the sides apart under the object, such as a newspaper.", "Etwas unter das Objekt legen, das die Seiten unterscheidbar macht, etwa eine Zeitung.")],
            Self::Blurred { sharp, pictures } => vec![(format!("Only {sharp} of {pictures} pictures are sharp enough."), format!("Nur {sharp} von {pictures} Bildern sind scharf genug.")), still()],
            Self::TooFewPictures { usable } => vec![(format!("Too few usable pictures: {usable}. At least {MINIMUM_PICTURES} are needed, better 30."), format!("Zu wenige brauchbare Bilder: {usable}. Mindestens {MINIMUM_PICTURES} werden benötigt, besser 30.")), overlap()],
            Self::NoSurface => vec![say("No surface could be formed from the pictures.", "Aus den Bildern ließ sich keine Oberfläche bilden."), overlap(), textured()],
            Self::FixedCameraConstraints => vec![
                say("Fixed camera constraints could not be satisfied.", "Die festen Kamerabedingungen konnten nicht erfüllt werden."),
                say("Check that each fixed camera can be placed and that its position agrees with the other fixed cameras.", "Prüfen Sie, ob jede feste Kamera platziert werden kann und ihre Position mit den anderen festen Kameras übereinstimmt."),
            ],
            Self::Internal => vec![say("The reconstruction stopped because of an internal limit. Your photos are still here; try the Fast preset or fewer photos.", "Die Rekonstruktion wurde wegen einer internen Grenze angehalten. Die Fotos sind noch da; die schnelle Vorschau oder weniger Fotos versuchen.")],
        }
    }
}

/// 🚦️ How far the result of a run can be trusted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Good,
    Fair,
    Poor,
}

/// ⚖️ The judgement of the last run: its level and the measures it rests on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Verdict {
    pub level: Level,
    pub used: u32,
    pub pictures: u32,
    pub orbit_share: Option<f64>,
    pub error_px: f64,
}

/// ⚖️ Judges the last run; `None` without one. Poor: no surface, under 8 or under 60 % of the pictures used, over 2 px
/// average error, 40 % of the surface unseen or a tenth of its edges open. Fair: under 85 % used, over 1 px, under 60 % of
/// the circle seen, a tenth of the surface unseen or 2 % of its edges open.
pub fn verdict(facts: &Facts) -> Option<Verdict> {
    let run = facts.run?;
    let lost: usize = facts.streams.iter().map(|stream| stream.unplaced.len() + stream.blurred.len() + stream.unreadable.len()).sum();
    let used = run.used_pictures;
    let pictures = used.saturating_add(u32::try_from(lost).unwrap_or(u32::MAX));
    let used_below = |percent: u64| u64::from(used) * 100 < u64::from(pictures) * percent;
    let level = if !facts.has_mesh || used < MINIMUM_PICTURES || used_below(60) || run.reprojection_rms_px > 2.0 || run.filled_area_share >= FILLED_SHARE_POOR || run.open_edge_share >= OPEN_SHARE_POOR {
        Level::Poor
    } else if used_below(85) || run.reprojection_rms_px > 1.0 || run.orbit_share.is_some_and(|share| share < 0.6) || surface_broken(&run) {
        Level::Fair
    } else {
        Level::Good
    };
    Some(Verdict { level, used, pictures, orbit_share: run.orbit_share, error_px: run.reprojection_rms_px })
}

/// 🔄️ The share of the circle around `center` the `cameras` look from, seen from above (Z up).
pub fn orbit_share(center: [f64; 3], cameras: &[[f64; 3]]) -> Option<f64> {
    let mut angles: Vec<f64> = cameras.iter().map(|camera| (camera[1] - center[1]).atan2(camera[0] - center[0]).to_degrees()).collect();
    angles.sort_by(f64::total_cmp);
    let (first, last) = (*angles.first()?, *angles.last()?);
    let covered: f64 = angles.windows(2).map(|pair| (pair[1] - pair[0]).min(VIEW_REACH_DEGREES)).sum::<f64>() + (first + 360.0 - last).min(VIEW_REACH_DEGREES);
    Some((covered / 360.0).min(1.0))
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
    for stream in facts.streams.iter().filter(|stream| !stream.blurred.is_empty()) {
        let (name, count, list) = (&stream.name, stream.blurred.len(), numbers(&stream.blurred));
        advice.push(advice_of("blurred-pictures", format!("{count} pictures of “{name}” were too blurred (numbers {list}). Hold still while taking them, in good light."), format!("{count} Bilder von „{name}“ waren zu unscharf (Nummern {list}). Beim Aufnehmen ruhig halten und für gutes Licht sorgen.")));
    }
    for stream in facts.streams.iter().filter(|stream| !stream.unreadable.is_empty()) {
        let (name, count, list) = (&stream.name, stream.unreadable.len(), numbers(&stream.unreadable));
        advice.push(advice_of("unreadable-pictures", format!("{count} pictures of “{name}” could not be read (numbers {list}). Import them again as JPEG or PNG."), format!("{count} Bilder von „{name}“ konnten nicht gelesen werden (Nummern {list}). Erneut als JPEG oder PNG importieren.")));
    }
    for stream in facts.streams.iter().filter(|stream| !stream.unplaced.is_empty()) {
        let (name, count, list) = (&stream.name, stream.unplaced.len(), numbers(&stream.unplaced));
        advice.push(advice_of("retake-pictures", format!("{count} pictures of “{name}” could not be placed: too little overlap (numbers {list}). Photograph those views again with more overlap."), format!("{count} Bilder von „{name}“ konnten nicht eingeordnet werden: zu wenig Überlappung (Nummern {list}). Diese Ansichten mit mehr Überlappung erneut aufnehmen.")));
    }
    if run.reprojection_rms_px > 1.5 {
        advice.push(advice_of("rough-cameras", "The camera positions fit only roughly. Keep the zoom fixed and hold still, so pictures stay sharp.", "Die Kamerapositionen passen nur grob. Den Zoom nicht verändern und ruhig halten, damit die Bilder scharf bleiben."));
    }
    if run.mean_track_length > 0.0 && run.mean_track_length < 3.0 {
        advice.push(advice_of("little-overlap", "Most points are seen in very few pictures. Take smaller steps between pictures.", "Die meisten Punkte sind nur in sehr wenigen Bildern zu sehen. Kleinere Schritte zwischen den Aufnahmen machen."));
    }
    if let Some(share) = run.orbit_share.filter(|share| *share < 0.6) {
        let percent = (share * 100.0).round();
        advice.push(advice_of("one-side", format!("The pictures cover only about {percent} % of the circle around the object. Walk all the way around it."), format!("Die Bilder decken nur etwa {percent} % des Kreises um das Objekt ab. Ganz herumgehen.")));
    }
    if run.dense_coverage_ratio > 0.0 && run.dense_coverage_ratio < 0.5 {
        advice.push(advice_of("weak-depth", "Large areas have no depth. Plain or shiny surfaces need soft, even light and some visible texture.", "Große Flächen haben keine Tiefe. Glatte oder glänzende Oberflächen brauchen weiches, gleichmäßiges Licht und sichtbare Struktur."));
    }
    if run.filled_area_share >= FILLED_SHARE_FAIR {
        let share = (run.filled_area_share * 100.0).floor();
        advice.push(advice_of("unseen-sides", format!("{share} % of the surface was closed without being seen. Photograph the missing sides, the top and, if possible, the underside."), format!("{share} % der Oberfläche wurden geschlossen, ohne gesehen worden zu sein. Die fehlenden Seiten, die Oberseite und möglichst die Unterseite aufnehmen.")));
    }
    if facts.has_mesh && surface_broken(&run) {
        advice.push(advice_of("more-detail", "The surface has holes or large filled patches. Choose more detail (Balanced or Detailed) and run again.", "Die Oberfläche hat Löcher oder große ergänzte Stellen. Mehr Detail wählen (Ausgewogen oder Detailliert) und erneut rechnen."));
    }
    if !facts.has_mesh {
        advice.push(advice_of("no-mesh", "No surface was made. Check the pictures named above, then run again.", "Es entstand keine Oberfläche. Die oben genannten Bilder prüfen und erneut rechnen."));
    }
    if advice.is_empty() {
        advice.push(advice_of("all-good", "The capture looks complete. Nothing has to be photographed again.", "Die Aufnahme wirkt vollständig. Nichts muss erneut aufgenommen werden."));
    }
    advice
}

/// 🏷️ Parses a quality warning carrying the stable stream ID and frame index.
pub fn frame_warning(warning: &str) -> Option<(&str, &str, u32, &str)> {
    let (kind, payload) = warning.split_once(':')?;
    let (length, payload) = payload.split_once(':')?;
    let (stream, payload) = payload.split_at_checked(length.parse().ok()?)?;
    let (index, asset) = payload.strip_prefix(':')?.split_once(':')?;
    Some((kind, stream, index.parse().ok()?, asset))
}

/// 🗃️ Reads reconstruction and capture quality for a document.
pub fn facts_of(scene: &RemodelingSnapshot) -> Facts {
    let poses = scene.results.trajectory.as_ref().map_or(&[][..], |trajectory| trajectory.poses.as_slice());
    let placed: std::collections::BTreeSet<_> = poses.iter().filter_map(|pose| pose.capture.as_ref()).map(|capture| (capture.stream_id.as_str(), capture.frame_index, capture.asset_id.as_str())).collect();
    let warnings = scene.results.qc.as_ref().map_or(&[][..], |qc| &qc.warnings);
    let recorded = warnings.iter().any(|warning| warning == FRAMES_RECORDED);
    let noted = |code: &str, stream: &MediaStream| warnings.iter().filter_map(|warning| frame_warning(warning)).filter_map(|(kind, id, index, asset)| {
        (kind == code && id == stream.id && stream.frames.iter().any(|frame| frame.index == index && frame.asset_id == asset)).then_some(index)
    }).collect::<Vec<u32>>();
    let streams = scene.streams.iter().map(|stream| StreamFacts {
        name: stream.name.clone(),
        pictures: u32::try_from(stream.frames.len()).unwrap_or(u32::MAX),
        unplaced: if recorded {
            noted(FRAME_UNPLACED, stream)
        } else if placed.is_empty() {
            Vec::new()
        } else {
            stream.frames.iter().filter(|frame| !placed.contains(&(stream.id.as_str(), frame.index, frame.asset_id.as_str()))).map(|frame| frame.index).collect()
        },
        blurred: noted(FRAME_BLURRED, stream),
        unreadable: noted(FRAME_UNREADABLE, stream),
    });
    let run = scene.results.qc.as_ref().map(|qc| RunFacts {
        reprojection_rms_px: f64::from(qc.reprojection_rms_px),
        mean_track_length: f64::from(qc.mean_track_length),
        dense_coverage_ratio: f64::from(qc.dense_coverage_ratio),
        filled_area_share: qc.watertight.as_ref().and_then(|report| report.filled_area_share).map_or(0.0, f64::from),
        open_edge_share: qc.watertight.as_ref().map_or(0.0, |report| open_edge_share(report.boundary_edge_count, report.triangle_count)),
        used_pictures: u32::try_from(placed.len()).unwrap_or(u32::MAX),
        orbit_share: orbit_of(scene),
    });
    Facts { streams: streams.collect(), has_mesh: scene.results.mesh.source != MeshSource::Placeholder, run }
}

/// 🔄️ [`orbit_share`] around the middle of the sparse points, both as the document places them.
fn orbit_of(scene: &RemodelingSnapshot) -> Option<f64> {
    let points = scene.results.sparse.as_ref()?.points.to_f32_vec_from(&scene.durable_artifacts);
    let placed = |point: [f32; 3]| scene.placement.world(point.map(f64::from));
    let points: Vec<[f64; 3]> = points.as_chunks::<3>().0.iter().map(|point| placed(*point)).collect();
    let middle = |axis: usize| {
        let mut values: Vec<f64> = points.iter().map(|point| point[axis]).collect();
        values.sort_by(f64::total_cmp);
        values.get(values.len() / 2).copied()
    };
    let cameras: Vec<[f64; 3]> = scene.results.trajectory.iter().flat_map(|trajectory| &trajectory.poses).map(|pose| placed(pose.translation)).collect();
    orbit_share([middle(0)?, middle(1)?, middle(2)?], &cameras)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

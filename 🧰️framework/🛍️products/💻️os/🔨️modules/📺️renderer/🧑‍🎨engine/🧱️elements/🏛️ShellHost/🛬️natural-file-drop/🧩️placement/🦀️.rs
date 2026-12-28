//! 🧩️ The Rust twin of `🟦️.ts`: everything that fits one paste becomes one undo step laid out side by side, the rest is
//! imported file by file. `../../🧪️tests/🛬️natural-file-drop-placement/🧫️fixtures/🔣️.json` binds both.

pub const DROPPED_MARKUP_BYTES: usize = 1_048_576;
pub const DROPPED_GAP: f64 = 16.0;
const SVG_MEDIA_TYPE: &str = "image/svg+xml";
const WRAPPABLE_MEDIA_TYPE: &str = "image/png";

/// 🗂️ One routed file: its content's media type, its bytes and its pixel size (zero when it has none).
pub struct DroppedSource {
    pub name: String,
    pub mime_type: String,
    pub bytes: Vec<u8>,
    pub size: [f64; 2],
}

/// 👣️ One placement step; `source` indexes the files the plan was made from.
#[derive(Debug, PartialEq)]
pub enum DroppedStep {
    Paste { texts: Vec<String>, placement: Option<([f64; 2], &'static str)> },
    Import { source: usize, at: Option<[f64; 2]> },
}

fn escaped(value: &str) -> String {
    value.chars().map(|character| if "&<>\"'".contains(character) { format!("&#{};", u32::from(character)) } else { character.to_string() }).collect()
}

fn wrapped_raster(file: &DroppedSource) -> String {
    let [width, height] = file.size;
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}"><image id="{}" width="{width}" height="{height}" href="data:{};base64,{}"/></svg>"#, escaped(&file.name), file.mime_type, semio_framework_io_base64::base64_standard_encode(&file.bytes))
}

/// 🗺️ A lone raster keeps its own import; several files share one paste when their markup fits; whatever does not fit is placed beside it, one step each.
pub fn plan_dropped_files(files: &[DroppedSource], point: Option<[f64; 2]>, markup: bool) -> Vec<DroppedStep> {
    let (mut shared, mut single, mut bytes) = (Vec::new(), Vec::new(), 0);
    for (index, file) in files.iter().enumerate() {
        let svg = markup && file.mime_type == SVG_MEDIA_TYPE;
        let text = if svg {
            Some(String::from_utf8_lossy(&file.bytes).into_owned())
        } else {
            (markup && files.len() > 1 && file.mime_type == WRAPPABLE_MEDIA_TYPE && file.bytes.len() <= DROPPED_MARKUP_BYTES).then(|| wrapped_raster(file))
        };
        match text.filter(|text| svg || bytes + text.len() <= DROPPED_MARKUP_BYTES) {
            Some(text) => {
                bytes += text.len();
                shared.push(text);
            }
            None => single.push(index),
        }
    }
    let beside = !shared.is_empty();
    let mut steps = Vec::new();
    if beside {
        let placement = point.map(|[x, y]| if single.is_empty() { ([x, y], "middle") } else { ([x - DROPPED_GAP, y], "topRight") });
        steps.push(DroppedStep::Paste { texts: shared, placement });
    }
    let mut left = None;
    for source in single {
        let at = point.map(|[x, y]| {
            let [width, height] = files[source].size;
            let edge = *left.get_or_insert(if beside { x } else { x - width / 2.0 });
            left = Some(edge + width + DROPPED_GAP);
            [edge + width / 2.0, if beside { y + height / 2.0 } else { y }]
        });
        steps.push(DroppedStep::Import { source, at });
    }
    steps
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

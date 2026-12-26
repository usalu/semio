//! 🔤️ Text as vector glyph outlines from the framework font engine over every bundled face, so exports carry any character one of
//! them covers. [OpenType](https://learn.microsoft.com/en-us/typography/opentype/spec/)

use semio_framework_2d_engine::PathSegment;
use semio_framework_2d_text_font::{work::RetainedWorkLedger, AdmittedFont, FontFaceAdmissionJob, FontOutlineLimits, FontProgress, StaticFontBytes};
use semio_framework_2d_text_font_catalog::FONT_SOURCES;
use semio_framework_2d_text_font_run::{FontOutlineRunCursor, FontRunStyle};
use semio_framework_2d_text_font_shape_unicode::{bidi::UnicodeBidiDirection, AdmittedUnicode, UnicodeDataAdmissionJob, UNICODE_BYTES};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant};
use semio_s_artifact_stdio_dwg_scene::DwgSegment;
use std::sync::OnceLock;

const TURN_WORK: u64 = 1 << 20;
const TURN_ITEMS: usize = 256;
const STALLED_TURNS: u32 = 1024;
const TURN_GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: TURN_ITEMS, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 128 };
/// 🔠️ The catalog families in fallback order, the canvas face first.
const FAMILIES: [&str; 4] = ["Share Tech Mono", "Anta", "Libertinus Serif", "Noto Emoji"];
/// ➗️ The repository's mathematical and monospace faces that the catalog does not list.
const EXTRA_FACES: [&[u8]; 2] = [
    include_bytes!("../../../../../../../../../../../../🧰️framework/🔨️modules/📚️compiler/🌍️world/🔤️fonts/🧮️LibertinusMath-Regular.otf"),
    include_bytes!("../../../../../../../../../../../../🧰️framework/🔨️modules/📚️compiler/🌍️world/🔤️fonts/⌨️LibertinusMono-Regular.otf"),
];

/// ✒️ One shaped line in ems: baseline at `y = 0`, `y` up.
#[derive(Clone, Debug, Default)]
pub struct Line {
    pub segments: Vec<DwgSegment>,
    pub advance: f64,
    /// 🕳️ A character no bundled face covers was drawn as the missing-glyph box.
    pub missing: bool,
}

fn turn<R>(operation: impl FnOnce(&mut RetainedWorkLedger, &mut RetainedAllocationEffect<'_>) -> R) -> Result<R, String> {
    let mut pumped = semio_framework_job::OriginalRetirementPump::new().turn(TURN_WORK, u64::MAX, || Some(0), TURN_GRANT).map_err(|_| "font turn refused".to_string())?;
    let done = pumped.with_effect(|effect| operation(&mut RetainedWorkLedger::new(TURN_GRANT), effect)).map_err(|_| "font effect refused".to_string())?;
    done.map(|(output, _)| output).ok_or_else(|| "font work was not quoted".to_string())
}

fn drive(mut advance: impl FnMut(&mut RetainedWorkLedger, &mut RetainedAllocationEffect<'_>) -> Result<FontProgress, &'static str>) -> Result<(), String> {
    let mut last = 0;
    let mut stalled = 0;
    loop {
        let progress = turn(&mut advance)?.map_err(str::to_string)?;
        if progress.done {
            return Ok(());
        }
        stalled = if progress.work == last { stalled + 1 } else { 0 };
        last = progress.work;
        if stalled == STALLED_TURNS {
            return Err(progress.phase.to_string());
        }
    }
}

fn unicode() -> Result<&'static AdmittedUnicode<StaticFontBytes>, String> {
    static UNICODE: OnceLock<AdmittedUnicode<StaticFontBytes>> = OnceLock::new();
    if let Some(admitted) = UNICODE.get() {
        return Ok(admitted);
    }
    let mut job = UnicodeDataAdmissionJob::new(StaticFontBytes(UNICODE_BYTES), 1_000_000_000);
    drive(|work, effect| job.advance(TURN_ITEMS, work, effect))?;
    let admitted = job.take_result().map_err(str::to_string)?;
    Ok(UNICODE.get_or_init(|| admitted))
}

fn faces() -> Result<&'static [AdmittedFont<StaticFontBytes>], String> {
    static FACES: OnceLock<Vec<AdmittedFont<StaticFontBytes>>> = OnceLock::new();
    if let Some(admitted) = FACES.get() {
        return Ok(admitted);
    }
    let listed = FAMILIES.iter().flat_map(|family| FONT_SOURCES.iter().filter(move |source| source.family == *family).map(|source| source.bytes));
    let mut admitted = Vec::new();
    for bytes in listed.chain(EXTRA_FACES.iter().copied().map(StaticFontBytes)) {
        let mut job = FontFaceAdmissionJob::new(bytes, FontOutlineLimits::default());
        drive(|work, _| job.advance(TURN_ITEMS, work))?;
        admitted.push(job.take_result().map_err(str::to_string)?);
    }
    Ok(FACES.get_or_init(|| admitted))
}

/// 🖋️ Shapes one line of text: face fallback, marks, ligatures and bidirectional order, as outlines.
pub fn shape(value: &str) -> Result<Line, String> {
    let text: String = value.chars().map(|character| if character.is_control() { ' ' } else { character }).collect();
    if text.is_empty() {
        return Ok(Line::default());
    }
    let unicode = unicode()?;
    let faces = faces()?;
    let style = FontRunStyle { size: 1.0, origin: [0.0, -1.0], line_height: 1.2, kerning: true, outlines: true };
    let mut job = FontOutlineRunCursor::new(&text, faces.len(), style, FontOutlineLimits::default(), unicode.layout, unicode.source.0, &[], UnicodeBidiDirection::LeftToRight);
    drive(|work, effect| job.advance(&text, faces, unicode.source.0, &[], TURN_ITEMS, work, effect))?;
    let run = job.take_result().map_err(str::to_string)?;
    let up = |[x, y]: [f64; 2]| [x, -y];
    let mut segments = Vec::new();
    let mut at = [0.0, 0.0];
    let mut start = at;
    for segment in run.segments.iter() {
        match segment {
            PathSegment::Move { to } => {
                at = up(*to);
                start = at;
                segments.push(DwgSegment::Move(at));
            }
            PathSegment::Line { to } => {
                at = up(*to);
                segments.push(DwgSegment::Line(at));
            }
            PathSegment::Quad { ctrl, to } => {
                let (control, end) = (up(*ctrl), up(*to));
                let toward = |from: [f64; 2]| [from[0] + (control[0] - from[0]) * 2.0 / 3.0, from[1] + (control[1] - from[1]) * 2.0 / 3.0];
                segments.push(DwgSegment::Cubic(toward(at), toward(end), end));
                at = end;
            }
            PathSegment::Cubic { ctrl1, ctrl2, to } => {
                at = up(*to);
                segments.push(DwgSegment::Cubic(up(*ctrl1), up(*ctrl2), at));
            }
            PathSegment::Close => {
                at = start;
                segments.push(DwgSegment::Close);
            }
            PathSegment::Arc { .. } => return Err("unexpected glyph geometry".into()),
        }
    }
    Ok(Line { segments, advance: run.advance, missing: run.glyphs.iter().any(|glyph| glyph.glyph == 0) })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

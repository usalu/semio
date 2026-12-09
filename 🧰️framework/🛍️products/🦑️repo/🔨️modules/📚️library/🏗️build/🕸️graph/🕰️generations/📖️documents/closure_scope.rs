//! 🧬️ Selects the physical frames of exactly the named projects, with their fragments and withheld notices, from a generation frame index.

use super::{HeadError, JsonValue};
use std::collections::{BTreeSet, HashSet};
use std::ops::Range;

/// 🧾️ One project frame: the project, its byte span and the digest that authenticates the span.
pub(super) struct Frame<'a> {
    pub span: Range<usize>,
    pub digest: &'a str,
}

/// 🎯️ The named frames in ascending file order, the end row that holds the whole-graph edges, and what each of them depends on.
pub(super) struct Frames<'a> {
    pub frames: Vec<Frame<'a>>,
    pub end: Range<usize>,
    pub end_digest: &'a str,
    pub fragments: BTreeSet<&'a str>,
    pub notices: serde_json::Value,
}

/// 🧭️ Selects only the frames of `names`: the neighbors of a project are not followed, so a caller that needs a dependency asks for it by name.
pub(super) fn select<'a>(manifest: &'a JsonValue, names: &[&str], bytes: usize, cancelled: &dyn Fn() -> bool) -> Result<Frames<'a>, HeadError> {
    let bad = HeadError::Corrupt;
    let owners = manifest["owners"].as_object().ok_or(bad)?;
    let index = manifest["assembly"]["projectFrames"].as_object().ok_or(HeadError::Unsupported)?;
    let mut fragments = BTreeSet::from([manifest["global"].as_str().ok_or(bad)?]);
    let (mut roots, mut seen, mut frames) = (HashSet::new(), HashSet::new(), Vec::new());
    for name in names {
        if cancelled() {
            return Err(HeadError::Cancelled);
        }
        if !seen.insert(*name) {
            continue;
        }
        let owner = owners.get(name).filter(|row| row["kind"] == "project").ok_or(HeadError::Unsupported)?;
        roots.insert(owner["root"].as_str().ok_or(bad)?);
        fragments.insert(owner["fragment"].as_str().ok_or(bad)?);
        let frame = index.get(name).ok_or(bad)?;
        let extent = |field: &str| frame[field].as_u64().and_then(|n| usize::try_from(n).ok()).ok_or(HeadError::Unsupported);
        let offset = extent("offset")?;
        let end = offset.checked_add(extent("length")?).filter(|&end| end > offset && end <= bytes).ok_or(bad)?;
        frames.push(Frame { span: offset..end, digest: frame["sha256"].as_str().ok_or(HeadError::Unsupported)? });
    }
    frames.sort_by_key(|frame| frame.span.start);
    let tail = &manifest["assembly"]["end"];
    let tail_offset = tail["offset"].as_u64().and_then(|n| usize::try_from(n).ok()).ok_or(HeadError::Unsupported)?;
    let tail_length = tail["length"].as_u64().and_then(|n| usize::try_from(n).ok()).ok_or(bad)?;
    let tail_end = tail_offset.checked_add(tail_length).filter(|&stop| tail_length > 0 && stop == bytes).ok_or(bad)?;
    if frames.windows(2).any(|pair| pair[0].span.end > pair[1].span.start) || frames.last().is_some_and(|frame| frame.span.end > tail_offset) {
        return Err(bad);
    }
    let mut notices = Vec::new();
    for row in manifest["catalogueUnavailable"].as_array().ok_or(bad)? {
        if cancelled() {
            return Err(HeadError::Cancelled);
        }
        let root = row["root"].as_str().ok_or(bad)?;
        if roots.contains(root) || root.match_indices('/').any(|(i, _)| roots.contains(&root[..i])) {
            notices.push(serde_json::from_str::<serde_json::Value>(&row.to_string()).map_err(|_| bad)?);
        }
    }
    Ok(Frames { frames, end: tail_offset..tail_end, end_digest: tail["sha256"].as_str().ok_or(bad)?, fragments, notices: serde_json::Value::Array(notices) })
}

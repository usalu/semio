//! 🧱️ Incremental canvas-2d picture: the layer records of a [`super::Canvas2dScene`] cut into keyed chunks, so a repaint patches only the chunks whose records changed, and the per-id replacement an overlay record applies to the picture.

use std::collections::BTreeMap;
use std::ops::Range;

/// 🎯️ Chunks a picture aims to stay within, well inside the node budget of one surface document.
pub const CANVAS2D_CHUNK_BUDGET: usize = 64;
/// 📉️ Smallest size at which a chunk may end.
pub const CANVAS2D_CHUNK_FLOOR: usize = 1024;

/// 🧾️ One top-level element of a layer array: its own text, its raw `id` and whether it replaces.
struct Element<'a> {
    body: Range<usize>,
    id: &'a str,
    replaces: bool,
}

/// 🔎️ The top-level elements of a JSON array text, `None` when the text is not one well-nested array.
fn elements(text: &str) -> Option<Vec<Element<'_>>> {
    let bytes = text.as_bytes();
    if bytes.first() != Some(&b'[') || bytes.last() != Some(&b']') { return None; }
    let mut found = Vec::new();
    let (mut depth, mut start, mut id, mut replaces) = (0usize, 1usize, "", false);
    let (mut string, mut escaped, mut string_start) = (false, false, 0usize);
    let (mut candidate, mut key): (&str, Option<&str>) = ("", None);
    for (at, &byte) in bytes.iter().enumerate() {
        if string {
            if escaped { escaped = false; }
            else if byte == b'\\' { escaped = true; }
            else if byte == b'"' {
                string = false;
                if depth == 2 {
                    let value = &text[string_start..at];
                    match key { None => candidate = value, Some("id") => id = value, _ => {} }
                }
            }
            continue;
        }
        match byte {
            b'"' => { string = true; string_start = at + 1; }
            b'{' | b'[' => depth += 1,
            b'}' | b']' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    if at + 1 != bytes.len() { return None; }
                    if !text[start..at].trim().is_empty() { found.push(Element { body: start..at, id, replaces }); }
                }
            }
            b':' if depth == 2 => key = Some(candidate),
            b',' if depth == 2 => key = None,
            b',' if depth == 1 => {
                found.push(Element { body: start..at, id, replaces });
                (start, id, replaces, key) = (at + 1, "", false, None);
            }
            b't' if depth == 2 && key == Some("replaces") => replaces = true,
            _ => {}
        }
    }
    (depth == 0 && !string).then_some(found)
}

fn hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3))
}

/// ✂️ Cuts `payload` into `(key, text)` chunks of at most `capacity` bytes whose concatenation is `payload`. A chunk ends
/// after a record picked by its id alone, so an edit leaves the other chunks and their keys untouched.
pub fn canvas2d_layer_chunks(payload: &str, capacity: usize) -> Vec<(String, &str)> {
    let capacity = capacity.max(4);
    let minimum = (payload.len().saturating_mul(2) / CANVAS2D_CHUNK_BUDGET).max(CANVAS2D_CHUNK_FLOOR).next_power_of_two().min(capacity * 3 / 4);
    let found = elements(payload).unwrap_or_default();
    let mut cuts: Vec<(usize, &str)> = Vec::new();
    let (mut start, mut first) = (0usize, found.first().map_or("", |element| element.id));
    for (index, element) in found.iter().enumerate() {
        let from = if index == 0 { 0 } else { element.body.start };
        let end = found.get(index + 1).map_or(payload.len(), |next| next.body.start);
        if from > start && end - start > capacity {
            cuts.push((from, first));
            (start, first) = (from, element.id);
        }
        let boundary = hash(element.id).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 62 == 0;
        if end - start >= minimum && boundary && end < payload.len() {
            cuts.push((end, first));
            (start, first) = (end, found[index + 1].id);
        }
    }
    cuts.push((payload.len(), first));
    let mut seen = BTreeMap::<String, usize>::new();
    let mut chunks = Vec::with_capacity(cuts.len());
    let mut from = 0;
    for (to, id) in cuts {
        loop {
            let mut end = to.min(from + capacity);
            while !payload.is_char_boundary(end) { end -= 1; }
            let base = format!("r{:016x}", hash(id));
            let repeat = seen.entry(base.clone()).or_insert(0);
            chunks.push((if *repeat == 0 { base } else { format!("{base}.{repeat}") }, &payload[from..end]));
            *repeat += 1;
            from = end;
            if from >= to { break; }
        }
    }
    chunks
}

/// 🔁️ `base` with every overlay record that says `"replaces":true` standing in for all base records of its id, at the
/// place of the first one; every other overlay record follows the base ones. `None` when nothing replaces.
pub(super) fn replace_layers(base: &str, overlay: &str) -> Option<String> {
    if !overlay.contains("\"replaces\"") { return None; }
    let (base_text, overlay_text) = (base.trim(), overlay.trim());
    let over = elements(overlay_text)?;
    if !over.iter().any(|element| element.replaces && !element.id.is_empty()) { return None; }
    let under = elements(base_text)?;
    let mut replacements = BTreeMap::<&str, (bool, Vec<&str>)>::new();
    for element in over.iter().filter(|element| element.replaces && !element.id.is_empty()) {
        replacements.entry(element.id).or_default().1.push(&overlay_text[element.body.clone()]);
    }
    let mut out = String::with_capacity(base_text.len() + overlay_text.len());
    out.push('[');
    let mut push = |record: &str| {
        if out.len() > 1 { out.push(','); }
        out.push_str(record);
    };
    for element in &under {
        match replacements.get_mut(element.id) {
            Some((placed, records)) => {
                if !std::mem::replace(placed, true) { records.iter().for_each(|record| push(record)); }
            }
            None => push(&base_text[element.body.clone()]),
        }
    }
    for element in &over {
        let unplaced = element.replaces && replacements.get(element.id).is_some_and(|(placed, _)| !placed);
        if !element.replaces || element.id.is_empty() || unplaced { push(&overlay_text[element.body.clone()]); }
    }
    out.push(']');
    Some(out)
}

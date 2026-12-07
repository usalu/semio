//! 📥️ Bounded inspection and ownership transfer of a Paste fragment.
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{DslValue, ValueError};
use semio_s_artifact_layout_layout_clipboard_core::admit_scan_turn;

/// 🛑 Paste input refusal before any fragment text is moved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum PasteInputError { Empty, Incompatible, Unreadable, OverLimit }

/// 🔎 Inspects the original fragment one member at a time without cloning its contents.
#[derive(Default, semio_framework_value::RetireOwned)]
pub struct PasteInput {
    at: usize,
    media_at: usize,
    bytes_at: usize,
    seen: u8,
    media_seen: u8,
    text_at: Option<usize>,
    media_index: Option<usize>,
    bytes_index: Option<usize>,
    class_matches: bool,
    form_matches: bool,
    ready: bool,
    taken: bool,
}

impl PasteInput {
    /// 🧭 Advances inspection and returns the original text only after all metadata is validated.
    pub fn step<const MAX: usize>(&mut self, fragment: &mut DslValue, output: &mut Option<Vec<u8>>, cx: &mut StepContext<'_>) -> Result<Result<bool, PasteInputError>, OriginalTurnFailure> {
        if self.taken || output.is_some() { return Err(ValueError::invariant("Clipboard Paste input destination is occupied").into()); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(Ok(false)); }
        let DslValue::Object(fields) = fragment else { return Ok(Err(PasteInputError::Empty)); };
        if !self.ready {
            if self.at < fields.len() {
                if !admit_scan_turn(cx, "clipboard-paste-field", std::mem::size_of::<Self>())? { return Ok(Ok(false)); }
                let index = self.at; self.at += 1;
                let (key, value) = &fields[index];
                let bit = match key.as_str() { "schema" => 1, "mediaType" => 2, "dslText" => 4, "sourceApp" => 8, "label" => 16, "packBytes" => 32, _ => 0 };
                if bit != 0 && self.seen & bit != 0 { return Ok(Err(PasteInputError::Unreadable)); }
                self.seen |= bit;
                match bit {
                    1 if value.as_str() != Some("layout.clipboard.v1") => return Ok(Err(PasteInputError::Unreadable)),
                    2 if !matches!(value, DslValue::Object(_)) => return Ok(Err(PasteInputError::Unreadable)),
                    2 => self.media_index = Some(index),
                    4 => match value { DslValue::String(text) if text.len() <= MAX => self.text_at = Some(index), DslValue::String(_) => return Ok(Err(PasteInputError::OverLimit)), _ => return Ok(Err(PasteInputError::Unreadable)) },
                    8 | 16 if !matches!(value, DslValue::String(_)) => return Ok(Err(PasteInputError::Unreadable)),
                    32 => match value { DslValue::Null | DslValue::Bytes(_) => {}, DslValue::Array(_) => self.bytes_index = Some(index), _ => return Ok(Err(PasteInputError::Unreadable)) },
                    _ => {},
                }
                return Ok(Ok(false));
            }
            if self.seen & 31 != 31 { return Ok(Err(PasteInputError::Unreadable)); }
            let media = match &fields[self.media_index.expect("required Clipboard media")].1 { DslValue::Object(rows) => rows, _ => unreachable!() };
            if self.media_at < media.len() {
                if !admit_scan_turn(cx, "clipboard-paste-media", std::mem::size_of::<Self>())? { return Ok(Ok(false)); }
                let (key, value) = &media[self.media_at]; self.media_at += 1;
                let bit = match key.as_str() { "class" => 1, "form" => 2, _ => return Ok(Err(PasteInputError::Unreadable)) };
                if self.media_seen & bit != 0 { return Ok(Err(PasteInputError::Unreadable)); }
                self.media_seen |= bit;
                let Some(value) = value.as_str() else { return Ok(Err(PasteInputError::Unreadable)); };
                if bit == 1 {
                    if !matches!(value, "twoD" | "threeD" | "text" | "data" | "graph" | "kit" | "computation" | "presentation") { return Ok(Err(PasteInputError::Unreadable)); }
                    self.class_matches = value == "twoD";
                } else {
                    if !matches!(value, "any" | "vector" | "raster" | "brep" | "mesh" | "document" | "value" | "dag" | "trinity" | "type" | "design" | "kit" | "flow" | "sequence" | "procedure" | "deck") { return Ok(Err(PasteInputError::Unreadable)); }
                    self.form_matches = value == "design";
                }
                return Ok(Ok(false));
            }
            if self.media_seen != 3 { return Ok(Err(PasteInputError::Unreadable)); }
            if !self.class_matches || !self.form_matches { return Ok(Err(PasteInputError::Incompatible)); }
            if let Some(index) = self.bytes_index {
                let DslValue::Array(bytes) = &fields[index].1 else { unreachable!() };
                if self.bytes_at < bytes.len() {
                    let count = (bytes.len() - self.bytes_at).min(64).min(usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX));
                    if count == 0 || !admit_scan_turn(cx, "clipboard-paste-pack", std::mem::size_of::<usize>())? { return Ok(Ok(false)); }
                    cx.consume_fuel(u64::try_from(count - 1).map_err(|_| ValueError::invariant("Clipboard Paste work overflow"))?);
                    for byte in &bytes[self.bytes_at..self.bytes_at + count] {
                        if !byte.as_u64().is_some_and(|byte| byte <= 255) { return Ok(Err(PasteInputError::Unreadable)); }
                    }
                    self.bytes_at += count; return Ok(Ok(false));
                }
            }
            if !admit_scan_turn(cx, "clipboard-paste-ready", std::mem::size_of::<bool>())? { return Ok(Ok(false)); }
            self.ready = true; return Ok(Ok(false));
        }
        let bytes = std::mem::size_of::<Option<Vec<u8>>>() + std::mem::size_of::<String>() + std::mem::size_of::<bool>();
        if !admit_scan_turn(cx, "clipboard-paste-text", bytes)? { return Ok(Ok(false)); }
        let DslValue::String(text) = &mut fields[self.text_at.expect("required Clipboard text")].1 else { return Err(ValueError::invariant("Clipboard Paste text changed").into()); };
        *output = Some(std::mem::take(text).into_bytes());
        self.taken = true;
        Ok(Ok(true))
    }
}

/// 🧳 Locates the fragment in the original command arguments without cloning it.
#[derive(Default, semio_framework_value::RetireOwned)]
pub struct PasteArgs {
    at: usize,
    fragment_index: Option<usize>,
    scanned: bool,
    anchor: u8,
    anchor_seen: bool,
    position: Option<[f64; 3]>,
    position_seen: bool,
    input: PasteInput,
}

impl PasteArgs {
    /// 🔎 Scans one argument per turn, then advances the original fragment owner.
    pub fn step<const MAX: usize>(&mut self, args: &mut DslValue, output: &mut Option<Vec<u8>>, cx: &mut StepContext<'_>) -> Result<Result<bool, PasteInputError>, OriginalTurnFailure> {
        if cx.should_yield() || cx.is_cancelled() { return Ok(Ok(false)); }
        let DslValue::Object(fields) = args else { return Ok(Err(PasteInputError::Empty)); };
        if !self.scanned {
            if self.at < fields.len() {
                if !admit_scan_turn(cx, "clipboard-paste-args", std::mem::size_of::<usize>() + std::mem::size_of::<Option<usize>>() + std::mem::size_of::<Option<[f64; 3]>>() + 3 * std::mem::size_of::<bool>())? { return Ok(Ok(false)); }
                let index = self.at; self.at += 1;
                match fields[index].0.as_str() {
                    "fragment" => {
                        if self.fragment_index.is_some() { return Ok(Err(PasteInputError::Unreadable)); }
                        self.fragment_index = Some(index);
                    }
                    "anchor" => {
                        if self.anchor_seen { return Ok(Err(PasteInputError::Unreadable)); }
                        self.anchor_seen = true;
                        self.anchor = match fields[index].1.as_str() {
                            Some("original") => 0, Some("middle") => 1, Some("centroid") => 2,
                            Some("bottomLeft") => 3, Some("bottomRight") => 4, Some("topLeft") => 5, Some("topRight") => 6,
                            _ => return Ok(Err(PasteInputError::Unreadable)),
                        };
                    }
                    "position" => {
                        if self.position_seen { return Ok(Err(PasteInputError::Unreadable)); }
                        self.position_seen = true;
                        if !fields[index].1.is_null() {
                            let Some([x, y, z]) = fields[index].1.as_array() else { return Ok(Err(PasteInputError::Unreadable)); };
                            let (Some(x), Some(y), Some(z)) = (x.as_f64(), y.as_f64(), z.as_f64()) else { return Ok(Err(PasteInputError::Unreadable)); };
                            if ![x, y, z].iter().all(|value| value.is_finite()) { return Ok(Err(PasteInputError::Unreadable)); }
                            self.position = Some([x, y, z]);
                        }
                    }
                    _ => {},
                }
                return Ok(Ok(false));
            }
            if self.fragment_index.is_none() { return Ok(Err(PasteInputError::Empty)); }
            if !admit_scan_turn(cx, "clipboard-paste-args-ready", std::mem::size_of::<bool>())? { return Ok(Ok(false)); }
            self.scanned = true; return Ok(Ok(false));
        }
        let fragment = &mut fields[self.fragment_index.expect("validated Clipboard argument")].1;
        self.input.step::<MAX>(fragment, output, cx)
    }
    /// 📍 Returns the validated placement for the originating window.
    pub fn placement(&self) -> Result<semio_framework::kernel::PastePlacement, ValueError> {
        use semio_framework::kernel::{PasteAnchor, PastePlacement};
        if !self.scanned { return Err(ValueError::invariant("Clipboard Paste arguments are incomplete")); }
        let anchor = match self.anchor { 0 => PasteAnchor::Original, 1 => PasteAnchor::Middle, 2 => PasteAnchor::Centroid, 3 => PasteAnchor::BottomLeft, 4 => PasteAnchor::BottomRight, 5 => PasteAnchor::TopLeft, 6 => PasteAnchor::TopRight, _ => return Err(ValueError::invariant("Clipboard Paste anchor is invalid")) };
        Ok(PastePlacement { anchor, position: self.position })
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{default_now_us, Generation, OperationId, OriginalJobFixtureCaller, close_original_effect_step};
    use semio_framework_value::{RetainedCloneGrant, retirement::controlled::ControlledRetirement};

    const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1024 * 1024, maximum_release_bytes: 1024 * 1024, maximum_depth: 64 };
    const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 };

    fn fragment(schema: &str, class: &str, text: &str) -> DslValue {
        DslValue::object([
            ("schema".into(), DslValue::String(schema.into())),
            ("mediaType".into(), DslValue::object([("class".into(), DslValue::String(class.into())), ("form".into(), DslValue::String("design".into()))])),
            ("dslText".into(), DslValue::String(text.into())),
            ("sourceApp".into(), DslValue::String("layout".into())),
            ("label".into(), DslValue::String("one frame".into())),
        ])
    }

    #[test]
    fn moves_the_original_text_allocation_after_incremental_validation() {
        let mut input = DslValue::object([("fragment".into(), fragment("layout.clipboard.v1", "twoD", "{ \"schema\": \"layout.clipboard.v1\" }")), ("anchor".into(), DslValue::String("topLeft".into())), ("position".into(), DslValue::Array(vec![DslValue::float(12.0), DslValue::float(20.0), DslValue::float(0.0)]))]);
        let expected_placement = semio_framework::kernel::PastePlacement::from_action_args(&input).unwrap();
        let address = input.get("fragment").unwrap().get("dslText").unwrap().as_str().unwrap().as_ptr();
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(737), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
        let mut stage = PasteArgs::default();
        let mut output = None;
        let mut turns = 0;
        for _ in 0..128 {
            turns += 1;
            if caller.turn(GRANT, |cx| stage.step::<4096>(&mut input, &mut output, cx)).unwrap().unwrap() { break; }
        }
        let output = output.expect("validated input must transfer");
        assert!(turns > 3);
        assert_eq!(stage.placement().unwrap(), expected_placement);
        assert_eq!(output.as_ptr(), address);
        assert_eq!(input.get("fragment").unwrap().get("dslText").unwrap().as_str(), Some(""));
        let mut output = ControlledRetirement::retain(output);
        for _ in 0..10000 {
            if output.terminal_is_empty() { break; }
            caller.retirement_turn(GRANT, |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, output.next_demand(body)?, |effect| output.step(body, effect))?; Ok(()) }).unwrap();
        }
        assert!(output.terminal_is_empty());
        caller.retire(STOCK);
    }

    #[test]
    fn rejects_schema_media_and_capacity_before_text_handoff() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
        for row in fixture["pasteInputs"].as_array().unwrap().iter().filter(|row| row["expected"] != "accepted") {
            let schema = row["schema"].as_str().unwrap();
            let class = row["class"].as_str().unwrap();
            let text = row["text"].as_str().unwrap();
            let expected = match row["expected"].as_str().unwrap() {
                "unreadable" => PasteInputError::Unreadable, "incompatible" => PasteInputError::Incompatible,
                "overLimit" => PasteInputError::OverLimit, other => panic!("unknown expected refusal {other}"),
            };
            let mut input = fragment(schema, class, text);
            let mut caller = OriginalJobFixtureCaller::admit(OperationId(738), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
            let mut stage = PasteInput::default();
            let mut output = None;
            let mut refused = None;
            for _ in 0..128 {
                match caller.turn(GRANT, |cx| stage.step::<4>(&mut input, &mut output, cx)).unwrap() {
                    Ok(false) => {}, Ok(true) => panic!("invalid input transferred"), Err(error) => { refused = Some(error); break; }
                }
            }
            assert_eq!(refused, Some(expected));
            assert!(output.is_none());
            assert_eq!(input.get("dslText").unwrap().as_str(), Some(text));
            caller.retire(STOCK);
        }
    }
    #[test]
    fn accepts_the_neutral_fragment_case() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
        let row = fixture["pasteInputs"].as_array().unwrap().iter().find(|row| row["expected"] == "accepted").unwrap();
        let text = row["text"].as_str().unwrap();
        let mut input = fragment(row["schema"].as_str().unwrap(), row["class"].as_str().unwrap(), text);
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(744), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
        let mut stage = PasteInput::default();
        let mut output = None;
        for _ in 0..128 { if caller.turn(GRANT, |cx| stage.step::<4>(&mut input, &mut output, cx)).unwrap().unwrap() { break; } }
        let output = output.expect("neutral fragment must be accepted");
        assert_eq!(output.as_slice(), text.as_bytes());
        let mut output = ControlledRetirement::retain(output);
        for _ in 0..10000 {
            if output.terminal_is_empty() { break; }
            caller.retirement_turn(GRANT, |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, output.next_demand(body)?, |effect| output.step(body, effect))?; Ok(()) }).unwrap();
        }
        assert!(output.terminal_is_empty()); caller.retire(STOCK);
    }

}

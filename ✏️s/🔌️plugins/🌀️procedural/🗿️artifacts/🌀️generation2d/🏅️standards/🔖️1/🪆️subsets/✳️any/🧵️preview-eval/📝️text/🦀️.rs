//! 📝️ Original Draw text preview request and reply binding.

#[cfg(test)]
use semio_framework_pack_json::Value;
use semio_framework_value::{DslValue, RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError};

#[path = "🔎️candidate/🦀️.rs"]
pub mod candidate;

#[path = "📨️invocation/🦀️.rs"]
pub mod invocation;

#[path = "🧳️custody/🦀️.rs"]
pub mod custody;

const BINDING_KEYS: [&str; 6] = ["windowId", "windowKindId", "generation", "revision", "handle", "cancellationId"];

const PREVIEW_TEXT_SCAN_REQUEST: u64 = 104;

/// 📟️ Schedules drawing Text selection for the explicitly addressed settled preview.
pub fn scan_effect(window_id: &str, window_kind_id: &str) -> semio_plugin::Effect {
    semio_plugin::Effect::DispatchAction {
        req: semio_plugin::RequestId(PREVIEW_TEXT_SCAN_REQUEST),
        action: "flowDrawTextScan".into(),
        args: Some(super::window_args(window_id, window_kind_id)),
        delay_ms: 0,
    }
}


/// 🪪️ The original, live preview authority echoed by the Draw actor.
#[derive(Clone, Copy)]
pub struct TextReadBinding<'a> {
    pub window_id: &'a str,
    pub window_kind_id: &'a str,
    pub generation: &'a str,
    pub revision: &'a str,
    pub handle: &'a str,
    pub cancellation_id: &'a str,
}

impl<'a> TextReadBinding<'a> {
    /// 📨️ borrows the exact request fields echoed in the original extension command.
    pub fn echoed_request(request: &'a DslValue) -> Option<Self> {
        let DslValue::Object(rows) = request else { return None; };
        if rows.len() > 9 { return None; }
        let field = |key: &str| {
            let mut matching = rows.iter().filter(|(candidate, _)| candidate.as_str() == key);
            let (_, value) = matching.next()?;
            if matching.next().is_some() { return None; }
            value.as_str().filter(|value| !value.is_empty())
        };
        let [window_id, window_kind_id, generation, revision, handle, cancellation_id] = BINDING_KEYS.map(field);
        Some(Self { window_id: window_id?, window_kind_id: window_kind_id?, generation: generation?, revision: revision?, handle: handle?, cancellation_id: cancellation_id? })
    }

    /// 🪪️ Matches every original correlation field echoed by the host.
    pub fn same_request(self, other: Self) -> bool { self.fields() == other.fields() }

    fn fields(self) -> [&'a str; 6] {
        [self.window_id, self.window_kind_id, self.generation, self.revision, self.handle, self.cancellation_id]
    }

    /// 🔐️ Accepts only the response for this authority and its current cancellation state.
    pub fn classify<'output>(self, output: &'output DslValue, cancelling: bool) -> TextReadReply<'output> {
        let DslValue::Object(rows) = output else { return TextReadReply::Ignore; };
        if rows.len() > 10 { return TextReadReply::Ignore; }
        let text = |key| output.get(key).and_then(DslValue::as_str);
        if BINDING_KEYS.into_iter().zip(self.fields()).any(|(key, expected)| text(key) != Some(expected)) {
            return TextReadReply::Ignore;
        }
        let decimal = |key| {
            let value = text(key)?;
            if value.len() > 20 || (value.len() > 1 && value.starts_with('0')) || !value.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            value.parse::<u64>().ok()
        };
        match (cancelling, text("kind")) {
            (true, Some("readTextCancelled")) => TextReadReply::Cancelled,
            (false, Some("readTextResult")) => match (decimal("owner"), decimal("epoch"), output.get("text")) {
                (Some(owner), Some(epoch), Some(body @ DslValue::Object(_))) => TextReadReply::Publish { owner, epoch, body },
                _ => TextReadReply::Ignore,
            },
            _ => TextReadReply::Ignore,
        }
    }
}

/// 📬️ An original response is usable only while the matching read is live.
pub enum TextReadReply<'a> {
    Publish { owner: u64, epoch: u64, body: &'a DslValue },
    Cancelled,
    Ignore,
}

/// 📥️ Stores the donated actor body without cloning its string or style members.
#[derive(semio_framework_value::RetireOwned)]
pub struct OwnedTextReadReply {
    pub owner: u64,
    pub epoch: u64,
    pub body: DslValue,
}

/// 🎟️ Reports the physical move or the absence of an authorized reply.
pub enum TextReplyIntake {
    Pending,
    Ignored,
    Cancelled,
    Accepted(RetainedCloneProgress),
}

impl OwnedTextReadReply {
    /// 📦️ Quotes the two original headers moved on a successful intake.
    pub fn intake_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<DslValue>() + std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// ⛽️ Bounds a fixed ten-field comparison and the original binding bytes it can read.
    pub fn intake_work(binding: TextReadBinding<'_>) -> Result<u64, ValueError> {
        let keys = BINDING_KEYS.into_iter().chain(["kind", "owner", "epoch", "text", "text"]);
        let field_search = keys.map(|key| 10 * (key.len() as u64 + 1)).sum::<u64>();
        binding.fields().into_iter().try_fold(field_search + 2 * 20 + 1, |work, field| {
            work.checked_add(field.len() as u64).ok_or_else(|| ValueError::invariant("text reply binding work overflow"))
        })
    }

    /// 🫴️ Moves the original body into an empty recipient while the input keeps its other fields.
    pub fn intake(
        binding: TextReadBinding<'_>, cancelling: bool, input: &mut DslValue,
        recipient: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<TextReplyIntake> {
        let before = effect.performed_boundary();
        let result = (|| {
            if recipient.is_some() { return Err(ValueError::invariant("text reply recipient already owns a body")); }
            let demand = Self::intake_demand();
            let work = Self::intake_work(binding)?;
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand)
                || effect.remaining_work_units()? < work
            {
                return Ok(TextReplyIntake::Pending);
            }
            if !effect.performed(work)? { return Ok(TextReplyIntake::Pending); }
            let (owner, epoch) = match binding.classify(input, cancelling) {
                TextReadReply::Publish { owner, epoch, .. } => (owner, epoch),
                TextReadReply::Cancelled => return Ok(TextReplyIntake::Cancelled),
                TextReadReply::Ignore => return Ok(TextReplyIntake::Ignored),
            };
            let DslValue::Object(fields) = input else { return Err(ValueError::invariant("classified text reply lost its fields")); };
            let (_, body) = fields.iter_mut().find(|(key, _)| key == "text").ok_or_else(|| ValueError::invariant("classified text reply lost its original body"))?;
            *recipient = Some(Self { owner, epoch, body: std::mem::replace(body, DslValue::Null) });
            Ok(TextReplyIntake::Accepted(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text reply intake receipt") }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_replies_obey_original_window_authority_and_cancellation() {
        let fixture = semio_framework_pack_json::parse(include_str!("../🧪️tests/📝️text-reply/🔣️reply.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let request = fixture.get("request").unwrap();
        let field = |key| request.get(key).unwrap().as_str().unwrap();
        let binding = TextReadBinding { window_id: field("windowId"), window_kind_id: field("windowKindId"), generation: field("generation"), revision: field("revision"), handle: field("handle"), cancellation_id: field("cancellationId") };
        for case in fixture.get("cases").unwrap().as_array().unwrap() {
            let field = |key| case.get(key).unwrap().as_str().unwrap();
            let state = field("state");
            let changes = case.get("changes").unwrap();
            let kind = if field("event") == "result" { "readTextResult" } else { "readTextCancelled" };
            let mut rows: Vec<_> = BINDING_KEYS.into_iter().zip(binding.fields()).map(|(key, value)| {
                let value = changes.get(key).and_then(Value::as_str).unwrap_or(value);
                (key.into(), DslValue::String(value.into()))
            }).collect();
            rows.extend([
                ("kind".into(), DslValue::String(kind.into())),
                ("owner".into(), DslValue::String("9".into())),
                ("epoch".into(), DslValue::String("17".into())),
                ("text".into(), DslValue::Object(Vec::new())),
            ]);
            let output = DslValue::object(rows);
            let actual = if state == "retired" { TextReadReply::Ignore } else { binding.classify(&output, state == "cancelling") };
            let next = match actual {
                TextReadReply::Publish { owner: 9, epoch: 17, .. } => "published",
                TextReadReply::Cancelled => "retired",
                TextReadReply::Ignore => state,
                TextReadReply::Publish { .. } => panic!("source owner/epoch changed"),
            };
            assert_eq!(next, field("expected"), "{}", field("id"));
        }
    }

    #[test]
    fn original_text_intake_is_paid_and_moves_the_authored_string() {
        use semio_framework_value::RetainedCloneGrant;
        let binding = TextReadBinding { window_id: "edit-preview-1", window_kind_id: "generation2d-preview", generation: "7", revision: "22", handle: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", cancellation_id: "41" };
        let authored = String::from("Grüße 東京 🐈\nA&B");
        let address = authored.as_ptr();
        let body = DslValue::object([("content".into(), DslValue::String(authored))]);
        let mut rows: Vec<_> = BINDING_KEYS.into_iter().zip(binding.fields()).map(|(key, value)| (key.into(), DslValue::String(value.into()))).collect();
        rows.extend([
            ("kind".into(), DslValue::String("readTextResult".into())),
            ("owner".into(), DslValue::String("9".into())),
            ("epoch".into(), DslValue::String("17".into())),
            ("text".into(), body),
        ]);
        let mut input = DslValue::object(rows);
        let mut recipient = None;
        let demand = OwnedTextReadReply::intake_demand();
        let work = OwnedTextReadReply::intake_work(binding).unwrap();
        let turn = |input: &mut DslValue, recipient: &mut Option<OwnedTextReadReply>, bytes| {
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: bytes, maximum_depth: demand.depth, ..Default::default() };
            semio_framework_job::OriginalRetirementPump::new().turn(work, 1 << 16, || Some(0), grant).unwrap()
                .with_effect(|effect| OwnedTextReadReply::intake(binding, false, input, recipient, effect)).unwrap().unwrap().0
        };
        let denied = turn(&mut input, &mut recipient, demand.copy_bytes - 1);
        assert!(matches!(denied.result.unwrap(), TextReplyIntake::Pending));
        assert_eq!(denied.work, 0);
        assert!(recipient.is_none());
        assert_eq!(input.get("text").unwrap().get("content").unwrap().as_str().unwrap().as_ptr(), address);
        let accepted = turn(&mut input, &mut recipient, demand.copy_bytes);
        assert!(matches!(accepted.result.unwrap(), TextReplyIntake::Accepted(progress) if progress.copied_bytes == demand.copy_bytes));
        assert_eq!(accepted.work, u128::from(work));
        assert!(matches!(input.get("text"), Some(DslValue::Null)));
        let reply = recipient.unwrap();
        assert_eq!((reply.owner, reply.epoch), (9, 17));
        assert_eq!(reply.body.get("content").unwrap().as_str().unwrap().as_ptr(), address);
    }
}

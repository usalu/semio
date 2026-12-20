//! 🔎️ Selects an exact text drawing capability from one original evaluation dictionary.

use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_os_flow::neural::{Dictionary, EvalChannels, OriginalDictionaryLookup, Value};

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Phase {
    #[default]
    Schema,
    Kind,
    Handle,
    Copy,
    Ready,
    Taken,
    Absent,
}

/// 🎟️ The borrowed dictionary matched the source schema, Text kind and lowercase content key.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextCandidateTurn {
    Progress,
    Ready([u8; 64]),
    Absent,
}

/// 🧮️ Advances only the selected source's next dictionary comparison or one content-key byte.
pub struct TextCandidate {
    source: Option<(usize, Option<usize>)>,
    lookup: OriginalDictionaryLookup,
    phase: Phase,
    key: [u8; 64],
    offset: usize,
}

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }

impl Default for TextCandidate {
    fn default() -> Self {
        Self { source: None, lookup: OriginalDictionaryLookup::default(), phase: Phase::Schema, key: [0; 64], offset: 0 }
    }
}

impl TextCandidate {
    fn source(value: &Dictionary) -> (usize, Option<usize>) {
        (value as *const Dictionary as usize, value.original_root_identity())
    }

    /// 📏️ Quotes the fixed cursor coordinates and one key-byte comparison or copy.
    pub fn next_demand(&self, value: &Dictionary) -> Result<RetirementDemand, ValueError> {
        if self.source.is_some_and(|source| source != Self::source(value)) {
            return Err(invalid("text candidate changed its original evaluation value"));
        }
        let copy_bytes = match self.phase {
            Phase::Ready => std::mem::size_of::<[u8; 64]>() + std::mem::size_of::<Phase>(),
            Phase::Taken | Phase::Absent => 0,
            Phase::Copy => std::mem::size_of::<usize>() + std::mem::size_of::<Phase>() + 1,
            _ => std::mem::size_of::<Option<(usize, Option<usize>)>>() + std::mem::size_of::<OriginalDictionaryLookup>() + std::mem::size_of::<Phase>() + 1,
        };
        Ok(RetirementDemand { copy_bytes, depth: 1, ..Default::default() })
    }

    /// 🔍 Steps on the exact immutable original and returns the fixed content key when funded.
    pub fn step(&mut self, value: &Dictionary, cx: &mut StepContext<'_>) -> Result<TextCandidateTurn, OriginalTurnFailure> {
        let demand = self.next_demand(value)?;
        if cx.is_cancelled() {
            return Err(ValueError::literal(ValueRefusalKind::Canceled, "text candidate was cancelled").into());
        }
        let metadata_reads = match self.phase {
            Phase::Schema | Phase::Kind | Phase::Handle => 2,
            Phase::Copy => 1,
            _ => 0,
        };
        let work = (1 + metadata_reads * Dictionary::ENTRY_RANK_WORK) as u64;
        if cx.should_yield() || !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < work {
            return Ok(TextCandidateTurn::Progress);
        }
        cx.consume_fuel(work);
        let grant = cx.retained_grant();
        let result = self.advance(value, grant);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))
    }

    fn advance(&mut self, value: &Dictionary, grant: RetainedCloneGrant) -> Result<TextCandidateTurn, ValueError> {
        if self.source.is_none() { self.source = Some(Self::source(value)); }
        let field = match self.phase {
            Phase::Schema => "$schema",
            Phase::Kind => "kind",
            Phase::Handle => "handle",
            Phase::Ready => {
                self.phase = Phase::Taken;
                return Ok(TextCandidateTurn::Ready(self.key));
            }
            Phase::Taken | Phase::Absent => return Ok(TextCandidateTurn::Absent),
            Phase::Copy => {
                let handle = self.lookup.result(value)?.and_then(Value::as_atom).and_then(|atom| atom.as_str()).ok_or_else(|| invalid("text candidate lost its original content key"))?;
                let byte = handle.as_bytes()[self.offset];
                if !(byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) {
                    self.phase = Phase::Absent;
                    return Ok(TextCandidateTurn::Absent);
                }
                self.key[self.offset] = byte;
                self.offset += 1;
                if self.offset == self.key.len() { self.phase = Phase::Ready; }
                return Ok(TextCandidateTurn::Progress);
            }
        };
        if !self.lookup.step(value, field, grant)?.0 { return Ok(TextCandidateTurn::Progress); }
        let member = self.lookup.result(value)?.and_then(Value::as_atom).and_then(|atom| atom.as_str());
        self.phase = match (self.phase, member) {
            (Phase::Schema, Some("draw.drawing")) => Phase::Kind,
            (Phase::Kind, Some("text")) => Phase::Handle,
            (Phase::Handle, Some(key)) if key.len() == self.key.len() => Phase::Copy,
            _ => Phase::Absent,
        };
        if self.phase != Phase::Copy { self.lookup.reset(); }
        Ok(TextCandidateTurn::Progress)
    }
}

/// 🔍 The next paid Text selection from one immutable evaluation publication.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextEvaluationTurn {
    Progress,
    Handle([u8; 64]),
    Complete,
}

/// 📡️ Visits performed evaluation outputs and their direct ports in stable order without cloning them.
#[derive(Default)]
pub struct TextEvaluationScan {
    source: Option<usize>,
    output: usize,
    port: Option<usize>,
    candidate: TextCandidate,
}

impl TextEvaluationScan {
    /// 🪜️ Advances a single source, port or candidate turn against the caller's held channels.
    pub fn step(&mut self, channels: &EvalChannels, cx: &mut StepContext<'_>) -> Result<TextEvaluationTurn, OriginalTurnFailure> {
        let identity = channels as *const EvalChannels as usize;
        if self.source.is_some_and(|source| source != identity) {
            return Err(invalid("text scan changed its captured evaluation publication").into());
        }
        if cx.is_cancelled() {
            return Err(ValueError::literal(ValueRefusalKind::Canceled, "text evaluation scan was cancelled").into());
        }
        if self.source.is_none() {
            if !Self::charge_move(cx, std::mem::size_of::<Option<usize>>())? { return Ok(TextEvaluationTurn::Progress); }
            self.source = Some(identity);
            return Ok(TextEvaluationTurn::Progress);
        }
        if self.output == channels.outputs.len() { return Ok(TextEvaluationTurn::Complete); }
        if matches!(self.candidate.phase, Phase::Taken | Phase::Absent) {
            self.next_port(cx)?;
            return Ok(TextEvaluationTurn::Progress);
        }
        let path = channels.outputs.next_rank_depth_demand(self.output)?;
        let port_work = self.port.map_or(0, |_| Dictionary::ENTRY_RANK_WORK);
        let work = path.saturating_add(port_work) as u64;
        if cx.should_yield() || cx.fuel_remaining() <= work {
            return Ok(TextEvaluationTurn::Progress);
        }
        cx.consume_fuel(work);
        let (_, output) = channels.outputs.ranked(self.output).ok_or_else(|| invalid("text scan lost an original output rank"))?;
        let source = if let Some(port) = self.port {
            match output.entry_at_rank(port) {
                Some((_, Value::Dictionary(source))) => source,
                Some((_, Value::Atom(_))) => {
                    self.next_port(cx)?;
                    return Ok(TextEvaluationTurn::Progress);
                }
                None => {
                    if Self::charge_move(cx, std::mem::size_of::<usize>() + std::mem::size_of::<Option<usize>>())? {
                        self.output += 1;
                        self.port = None;
                    }
                    return Ok(TextEvaluationTurn::Progress);
                }
            }
        } else {
            output
        };
        match self.candidate.step(source, cx)? {
            TextCandidateTurn::Ready(handle) => Ok(TextEvaluationTurn::Handle(handle)),
            _ => Ok(TextEvaluationTurn::Progress),
        }
    }

    fn next_port(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if Self::charge_move(cx, std::mem::size_of::<Option<usize>>() + std::mem::size_of::<TextCandidate>())? {
            self.port = Some(self.port.map_or(0, |port| port + 1));
            self.candidate = TextCandidate::default();
        }
        Ok(())
    }

    fn charge_move(cx: &mut StepContext<'_>, copy_bytes: usize) -> Result<bool, OriginalTurnFailure> {
        let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
        if cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        cx.consume_fuel(1);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() })?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_os_flow::neural::Atom;

    #[test]
    fn drawing_candidate_checks_kind_content_key_and_original_owner() {
        let law = semio_framework_pack_json::parse(include_str!("../../🧪️tests/📝️text-reply/🔣️reply.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let key = law.get("request").unwrap().get("handle").unwrap().as_str().unwrap();
        let dictionary = |kind: &str, handle: &str| Dictionary::with_schema("draw.drawing")
            .insert("kind", Value::Atom(Atom::String(kind.into())))
            .insert("handle", Value::Atom(Atom::String(handle.into())));
        let finished = |source: &Dictionary| {
            let mut candidate = TextCandidate::default();
            let grant = |d: RetirementDemand| RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_depth: d.depth, ..Default::default() };
            for _ in 0..256 {
                let demand = candidate.next_demand(source).unwrap();
                let step = candidate.advance(source, grant(demand)).unwrap();
                if step != TextCandidateTurn::Progress {
                    assert!(candidate.next_demand(&Dictionary::new()).is_err());
                    return step;
                }
            }
            panic!("text candidate never finished its original content-key selection")
        };
        use semio_framework_artifact_flow_flow::neural::ColdRetire;
        let source = dictionary("text", key);
        assert_eq!(finished(&source), TextCandidateTurn::Ready(key.as_bytes().try_into().unwrap()));
        source.retire_cold();
        let source = dictionary("rect", key);
        assert_eq!(finished(&source), TextCandidateTurn::Absent);
        source.retire_cold();
        let source = dictionary("text", &key.to_ascii_uppercase());
        assert_eq!(finished(&source), TextCandidateTurn::Absent);
        source.retire_cold();
    }
}

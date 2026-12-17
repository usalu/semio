//! 📚️ Resolves the actor-issued hourly target and decodes its authenticated original pages.

use semio_framework_hash::Sha256;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_pack_json::{JsonGrammarCursor, JsonMemberPolicy, native_decoding::NativeDecodeControl};
use semio_framework_value::{DslValue, RetainedCloneProgress, ValueError, ValueRefusalKind};
use semio_plugin::original_media::{OriginalMediaLoan, RawMediaInput, RawMediaTarget, ORIGINAL_TEXT_DRAFT_ACTION, text_draft_target, text_source_valid};
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

const PREFIX: &str = "zones[id=";
const SUFFIX: &str = "].hourlyComfort";
const MAX_PATH_BYTES: usize = 1024;

fn refusal(reason: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, reason)
}

const TARGET_CHUNK_BYTES: usize = 256;

struct TargetHash(Sha256);
semio_framework_value::artifact_retire_leaf!(TargetHash);

#[derive(Default, semio_framework_value::RetireOwned)]
struct ZoneTargetWalk {
    next: usize,
    matched: Option<usize>,
    hash: Option<TargetHash>,
    offset: usize,
}

impl ZoneTargetWalk {
    fn cost(&self, zone: &str) -> u64 {
        let bytes = if self.hash.is_none() { PREFIX.len() } else if self.offset < zone.len() {
            (zone.len() - self.offset).min(TARGET_CHUNK_BYTES)
        } else { SUFFIX.len() };
        256 + bytes as u64 * 8
    }

    fn visit(&mut self, zone: &str, target: &RawMediaTarget) -> Result<(), ValueError> {
        if self.hash.is_none() {
            if zone.is_empty() || zone.len() > MAX_PATH_BYTES - PREFIX.len() - SUFFIX.len() {
                self.next += 1;
                return Ok(());
            }
            let mut sha = Sha256::new();
            sha.update(PREFIX.as_bytes());
            self.hash = Some(TargetHash(sha));
            self.offset = 0;
            return Ok(());
        }
        if self.offset < zone.len() {
            let end = (self.offset + TARGET_CHUNK_BYTES).min(zone.len());
            let bytes = &zone.as_bytes()[self.offset..end];
            if bytes.iter().any(|&byte| matches!(byte, b']' | b'.' | b'=')) {
                self.hash = None;
                self.offset = 0;
                self.next += 1;
                return Ok(());
            }
            self.hash.as_mut().expect("target hash").0.update(bytes);
            self.offset = end;
            return Ok(());
        }
        let mut sha = self.hash.take().expect("target hash").0;
        sha.update(SUFFIX.as_bytes());
        if text_draft_target(target[1], &sha.finalize()) == *target {
            if self.matched.is_some() {
                return Err(refusal("hourly source destination is ambiguous"));
            }
            self.matched = Some(self.next);
        }
        self.offset = 0;
        self.next += 1;
        Ok(())
    }
}

/// 🎯️ The exact signed zone coordinate and the original decoded value for typed receiving.
#[derive(semio_framework_value::RetireOwned)]
pub struct ParsedHourlySource {
    pub zone_index: usize,
    pub value: DslValue,
}

/// 📖️ Retains the exact target and its parser across original source turns.
#[derive(semio_framework_value::RetireOwned)]
pub struct HourlySourceReader {
    target: Option<RawMediaTarget>,
    zones: ZoneTargetWalk,
    grammar: JsonGrammarCursor<DslValue>,
    finished: bool,
}

impl Default for HourlySourceReader {
    fn default() -> Self {
        Self {
            target: None,
            zones: ZoneTargetWalk::default(),
            grammar: JsonGrammarCursor::new(JsonMemberPolicy::Reject),
            finished: false,
        }
    }
}

impl HourlySourceReader {
    /// ⏭️ Visits one destination row or consumes one paid grammar step from the same original document.
    pub fn advance(&mut self, input: &mut RawMediaInput, current: OriginalMediaLoan<'_>, snapshot: &Din16798Snapshot, cx: &mut StepContext<'_>) -> Result<Option<ParsedHourlySource>, OriginalTurnFailure> {
        if cx.should_yield() || cx.is_cancelled() { return Ok(None); }
        if self.finished { return Err(refusal("hourly source has already been received").into()); }
        let Some(received) = input.current_input(current, cx)? else { return Ok(None); };
        let target = received.target;
        let revision = u64::from_be_bytes(current.base_revision[..8].try_into().expect("publication revision width"));
        if !text_source_valid(target, ORIGINAL_TEXT_DRAFT_ACTION)? || target[1] != revision {
            return Err(refusal("hourly source publication revision changed").into());
        }
        if self.target.is_some_and(|prior| prior != target) {
            return Err(refusal("hourly source target changed during decoding").into());
        }
        let grant = cx.retained_grant();
        if self.target.is_none() {
            let capture = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<RawMediaTarget>>(), ..Default::default() };
            if !capture.fits(grant) || cx.fuel_remaining() == 0 { return Ok(None); }
            cx.consume_retained(capture)?;
            cx.consume_fuel(1);
            self.target = Some(target);
            return Ok(None);
        }
        if let Some(zone) = snapshot.zones.get(self.zones.next) {
            let cost = self.zones.cost(&zone.id);
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<ZoneTargetWalk>(), ..Default::default() };
            if !progress.fits(grant) || cx.fuel_remaining() < cost { return Ok(None); }
            cx.consume_retained(progress)?;
            cx.consume_fuel(cost);
            self.zones.visit(&zone.id, &target)?;
            return Ok(None);
        }
        let zone_index = self.zones.matched.ok_or_else(|| refusal("hourly source destination is absent"))?;
        let source = received.bytes.original().ok_or_else(|| refusal("hourly source pages are closing"))?;
        let capture = size_of::<ParsedHourlySource>() + size_of::<bool>();
        if grant.maximum_copy_bytes < capture { return Ok(None); }
        self.grammar.bound_copy_bytes(grant.maximum_copy_bytes - capture);
        let Some((result, performed)) = cx.with_original_source_effect(grant, |turn, effect| {
            let mut can_continue = |_| !turn.is_cancelled() && !turn.should_yield();
            let mut control = NativeDecodeControl::new_retained(&mut can_continue);
            self.grammar.step_original_paged(source.retained_bytes(), &mut control, effect)
        })? else { return Ok(None); };
        let mut progress = self.grammar.normal_step_progress();
        if matches!(result, Ok(Some(_))) {
            progress.copied_bytes = progress.copied_bytes.checked_add(capture).ok_or_else(|| refusal("hourly source result receipt overflow"))?;
        }
        cx.consume_retained(progress)?;
        cx.consume_fuel(u64::try_from(performed).map_err(|_| refusal("hourly source decode work overflow"))?);
        match result {
            Ok(Some(value)) => {
                self.finished = true;
                Ok(Some(ParsedHourlySource { zone_index, value }))
            }
            Ok(None) => Ok(None),
            Err(error) => Err(ValueError::literal(error.kind(), "DIN hourly source JSON is invalid").into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_hourly_target_resolves_only_one_exact_zone() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/hourly-source-reader.json")).unwrap();
        let publication = fixture["publicationRevision"].as_u64().unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let hex = row["sha256"].as_str().unwrap();
            let mut digest = [0; 32];
            for (index, byte) in digest.iter_mut().enumerate() {
                *byte = u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16).unwrap();
            }
            let target = text_draft_target(publication, &digest);
            let mut walk = ZoneTargetWalk::default();
            let walked = row["ids"].as_array().unwrap().iter().try_for_each(|id| {
                let zone = id.as_str().unwrap();
                let index = walk.next;
                while walk.next == index {
                    assert!(walk.cost(zone) <= 4096, "{}", row["name"]);
                    walk.visit(zone, &target)?;
                }
                Ok::<(), ValueError>(())
            });
            let actual = walked.ok().and(walk.matched);
            assert_eq!(actual, row["expected"].as_u64().map(|value| value as usize), "{}", row["name"]);
        }
    }
}

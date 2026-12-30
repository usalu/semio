//! ⏳️ Ends a command whose work is declined before it starts in turn after turn, so a step that never fits its time slice fails with a recorded fault instead of retrying for ever.

use super::ArtifactCommandWorkStep;
use semio_plugin_decl_app::ArtifactApp;

const SCHEMA: &str = include_str!("../../🧬️schema/🔣️.json");

/// 🧬️ The declined fresh turns in a row that end a command, read from the retained-command schema.
const MAXIMUM_DECLINED_TURNS: u32 = schema_const(SCHEMA, "\"maximumDeclinedTurns\":");

/// 🧬️ The divisor of the step slice a turn must still offer to be fresh, read from the retained-command schema.
const FRESH_SLICE_DIVISOR: u32 = schema_const(SCHEMA, "\"freshSliceDivisor\":");

const fn after(text: &[u8], needle: &[u8], start: usize) -> usize {
    let mut at = start;
    while at + needle.len() <= text.len() {
        let mut length = 0;
        while length < needle.len() && text[at + length] == needle[length] { length += 1; }
        if length == needle.len() { return at + length; }
        at += 1;
    }
    panic!("the retained-command schema lacks a declined-turn number")
}

const fn schema_const(document: &str, property: &str) -> u32 {
    let text = document.as_bytes();
    let mut at = after(text, b"\"const\":", after(text, property.as_bytes(), 0));
    while text[at] == b' ' { at += 1; }
    let mut value = 0;
    while text[at].is_ascii_digit() { value = value * 10 + (text[at] - b'0') as u32; at += 1; }
    assert!(value > 0, "a declined-turn number must be positive");
    value
}

/// 🚦️ What one work step means for the row of declined turns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CommandTurn { Advanced, Neutral, Declined }

impl CommandTurn {
    /// 🔎️ Reads one finished step: `declined` is the work's own report of a refused start, `posted` whether the step spent any currency, `expired` whether its deadline has passed.
    pub(super) fn of<A: ArtifactApp>(step: &ArtifactCommandWorkStep<A>, declined: bool, posted: bool, expired: bool, cancelled: bool) -> Self {
        let kind = match step {
            ArtifactCommandWorkStep::Replay { .. } => StepKind::Replay,
            ArtifactCommandWorkStep::Pending { .. } => StepKind::Pending,
            ArtifactCommandWorkStep::Progress { .. } | ArtifactCommandWorkStep::Complete(_) | ArtifactCommandWorkStep::CompleteWithEphemeral { .. } | ArtifactCommandWorkStep::CompleteDownload { .. } => StepKind::Advancing,
        };
        Self::decide(kind, declined, posted, expired, cancelled)
    }

    fn decide(kind: StepKind, declined: bool, posted: bool, expired: bool, cancelled: bool) -> Self {
        match kind {
            _ if cancelled => Self::Neutral,
            StepKind::Replay => Self::Neutral,
            _ if declined => Self::Declined,
            StepKind::Advancing => Self::Advanced,
            StepKind::Pending if posted => Self::Advanced,
            StepKind::Pending if expired => Self::Declined,
            StepKind::Pending => Self::Neutral,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StepKind { Advancing, Pending, Replay }

/// 🧮️ Counts the fresh turns in a row that declined the work.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DeclinedTurns { slice_us: u32, count: u32, epoch: Option<u64> }

impl DeclinedTurns {
    pub(crate) const fn new(slice_us: u32) -> Self { Self { slice_us, count: 0, epoch: None } }

    /// 🛑️ Notes one step and answers whether the command must end; a turn counts once and only when it still offered a fresh share of the step slice.
    pub(super) fn note(&mut self, turn: CommandTurn, epoch: Option<u64>, remaining_us: Option<u64>) -> bool {
        match turn {
            CommandTurn::Advanced => self.count = 0,
            CommandTurn::Neutral => {}
            CommandTurn::Declined => {
                let fresh = remaining_us.is_some_and(|remaining| remaining.saturating_mul(u64::from(FRESH_SLICE_DIVISOR)) >= u64::from(self.slice_us));
                if fresh && (epoch.is_none() || epoch != self.epoch) {
                    self.epoch = epoch;
                    self.count += 1;
                }
            }
        }
        self.count >= MAXIMUM_DECLINED_TURNS
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

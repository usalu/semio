//! 📇️ The head state of a saved pair: what opening it needs so that it neither folds nor replays the history.
use super::*;

/// 📇️ The settled position of one history, told as its difference from log order: the applied edits are the first
/// `through` edits of the log without `except`, followed by `then`. A linear history has no exception at any length.
#[derive(Clone, Debug, Default, PartialEq, Eq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase")]
pub struct HistoryHeadPosition {
    pub except: Vec<String>,
    pub then: Vec<String>,
    pub redo: Vec<String>,
    pub checkpoint: Option<String>,
    pub alternative: Option<String>,
    pub changes: Vec<Change>,
    pub checkpoints: Vec<Checkpoint>,
    pub alternatives: Vec<Alternative>,
}

/// 🧮️ The version of the history fold a head position was derived with. Every change to what the fold calls applied, redo,
/// checkpoint or alternative raises it, so that heads written before are not used.
pub const HISTORY_FOLD_VERSION: u32 = 1;

/// 📇️ A position, how far it follows log order, the content revision it had and the snapshot pack its replay builds, as
/// the `state` of a history head record:
/// `fold version (u32 LE) | through (u64 LE) | revision [32] | position length (u64 LE) | position JSON | snapshot pack`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryHeadState {
    pub through: u64,
    pub revision: [u8; 32],
    pub position: HistoryHeadPosition,
    pub snapshot: Vec<u8>,
}

impl HistoryHeadState {
    /// 📇️ How `applied` differs from the log order `log`: `through`, the skipped edits and the rest in their order.
    pub fn follow<'a>(log: impl Iterator<Item = &'a str>, applied: &[String]) -> (u64, Vec<String>, Vec<String>) {
        let members = applied.iter().map(String::as_str).collect::<HashSet<_>>();
        let (mut through, mut next, mut except) = (0, 0, Vec::new());
        for id in log {
            if applied.get(next).is_some_and(|applied| applied == id) {
                next += 1;
            } else if next < applied.len() && !members.contains(id) {
                except.push(id.to_string());
            } else {
                break;
            }
            through += 1;
        }
        (through, except, applied[next..].to_vec())
    }

    /// 📇️ The applied edits of a log in `log` order.
    pub fn applied<'a>(&self, log: impl Iterator<Item = &'a str>) -> Vec<String> {
        let except = self.position.except.iter().map(String::as_str).collect::<HashSet<_>>();
        log.take(usize::try_from(self.through).unwrap_or(usize::MAX)).filter(|id| !except.contains(id)).map(str::to_string).chain(self.position.then.iter().cloned()).collect()
    }

    /// 📇️ How many edits are applied at this head.
    pub fn applied_count(&self) -> usize {
        usize::try_from(self.through).unwrap_or(usize::MAX).saturating_sub(self.position.except.len()).saturating_add(self.position.then.len())
    }

    pub fn encode(&self) -> Vec<u8> {
        let position = semio_framework_pack_json::to_json_string(&self.position);
        let mut state = Vec::with_capacity(52 + position.len() + self.snapshot.len());
        state.extend_from_slice(&HISTORY_FOLD_VERSION.to_le_bytes());
        state.extend_from_slice(&self.through.to_le_bytes());
        state.extend_from_slice(&self.revision);
        state.extend_from_slice(&(position.len() as u64).to_le_bytes());
        state.extend_from_slice(position.as_bytes());
        state.extend_from_slice(&self.snapshot);
        state
    }

    pub fn decode(state: &[u8]) -> Option<Self> {
        let (version, rest) = state.split_first_chunk::<4>()?;
        if u32::from_le_bytes(*version) != HISTORY_FOLD_VERSION {
            return None;
        }
        let (through, rest) = rest.split_first_chunk::<8>()?;
        let (revision, rest) = rest.split_first_chunk::<32>()?;
        let (length, rest) = rest.split_first_chunk::<8>()?;
        let (position, snapshot) = rest.split_at_checked(usize::try_from(u64::from_le_bytes(*length)).ok()?)?;
        let position = semio_framework_pack_json::from_json_str(std::str::from_utf8(position).ok()?, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
        Some(Self { through: u64::from_le_bytes(*through), revision: *revision, position, snapshot: snapshot.to_vec() })
    }
}

/// 📇️ A head state made by a live store and the history it covers, kept to close later saves with until a new one is due.
#[derive(Clone, Debug)]
pub struct HistoryHeadSeal {
    pub state: Vec<u8>,
    pub edits: usize,
    pub transitions: usize,
    pub last_edit: Option<String>,
    pub redo_is_empty: bool,
    pub position_key: String,
}

impl HistoryHeadSeal {
    pub fn as_seal(&self) -> semio_os_spr::HistorySeal<'_> {
        semio_os_spr::HistorySeal { state: &self.state, edits: self.edits, transitions: self.transitions }
    }
}

/// 📇️ A head an opening can use: its state and how many edits it already holds.
#[derive(Clone, Debug)]
pub struct CurrentHistoryHead {
    pub state: HistoryHeadState,
    pub edits: usize,
}

/// 📇️ The head `spr` currently carries, when only plain edits came after it. A stale head and later transitions replay the
/// whole history; a head that does not decode is named in the log. Neither is an error: the events remain the truth.
pub async fn current_history_head(spr: &[u8]) -> Option<CurrentHistoryHead> {
    let (state, edits) = match semio_os_spr::history_head(spr).await {
        Ok(semio_os_spr::HistoryHead::Current { state, edits, later_transitions: 0, .. }) => (state, edits),
        Ok(semio_os_spr::HistoryHead::Corrupt) => {
            eprintln!("history head ignored: its bytes do not decode; replaying the history");
            return None;
        }
        Ok(semio_os_spr::HistoryHead::Absent | semio_os_spr::HistoryHead::Stale | semio_os_spr::HistoryHead::Current { .. }) | Err(_) => return None,
    };
    let decoded = HistoryHeadState::decode(&state);
    if decoded.is_none() {
        eprintln!("history head ignored: its state is of another shape; replaying the history");
    }
    decoded.map(|state| CurrentHistoryHead { state, edits })
}

/// 📇️ Writes a head position and its applied edits into a parsed envelope where [`project_envelope_history`] would write its fold.
pub fn adopt_history_head<P, Mutation>(envelope: &mut ArtifactEnvelope<P, Mutation>, position: HistoryHeadPosition, applied: Vec<String>) -> Result<(), VcsError> {
    envelope.vcs.changes = ArtifactHistoryLedger::try_from_preflighted(position.changes).map_err(|_| VcsError::ValidationFailed("history change capacity exceeded".into()))?;
    envelope.vcs.checkpoints = ArtifactHistoryLedger::try_from_preflighted(position.checkpoints).map_err(|_| VcsError::ValidationFailed("history checkpoint capacity exceeded".into()))?;
    envelope.vcs.alternatives = ArtifactHistoryLedger::try_from_preflighted(position.alternatives).map_err(|_| VcsError::ValidationFailed("history alternative capacity exceeded".into()))?;
    envelope.active_alternative_id = position.alternative;
    envelope.cursor = Some(ArtifactCursor::new(applied, position.redo, position.checkpoint));
    Ok(())
}

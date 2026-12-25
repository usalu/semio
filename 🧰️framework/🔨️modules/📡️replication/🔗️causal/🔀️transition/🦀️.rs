//! 🔀️ History transitions: the structural half of an artifact's semantic event log. An edit's
//! operations travel as ordinary [`super::MutationEnvelope`]s whose `diff` carries the domain op;
//! every other history step (undo, redo, checkpoint commit, alternative branch, checkout, pin)
//! travels as a [`super::MutationEnvelope`] too, tagged with [`HISTORY_TRANSITION_SCHEMA`] and
//! carrying one encoded [`HistoryTransition`]. One causal, HLC-ordered stream therefore holds every
//! semantic change of a document; a replica materializes the document by folding that stream over
//! its genesis snapshot — never by merging another replica's snapshot.
//!
//! Identity across replicas is the per-operation [`semio_framework_replication_ids::MutationId`]: a receiver
//! materializes one local edit per wire operation, so transitions reference operations, never a
//! replica-local edit id. Checkpoint, change and alternative ids are minted once by the author
//! and carried verbatim.

#[path = "🔁️fold/🦀️.rs"]
mod retained_fold;
pub use retained_fold::*;

#[path = "📝️drafts/🦀️.rs"]
mod input_drafts;
#[path = "📥️load/🦀️.rs"]
mod load;
pub use load::*;
#[path = "📤️wire/🦀️.rs"]
mod original_wire;
pub use original_wire::{HistoryTransitionWireCursor,HistoryTransitionBorrowedIdentity,HistoryTransitionCommitView,HistoryTransitionBranchView,HistoryTransitionEditMode,HistoryTransitionEditsView,HistoryTransitionPinSource,HistoryTransitionRepinView};
pub use input_drafts::HistoryInputDrafts;

use semio_framework_replication_ids::{ActorId, ArtifactId, HybridLogicalTimestamp, MutationId, SchemaId};

#[path = "author.rs"]
mod author;

//#region 🔖️Vocabulary
/// 🧬️ `diff.schema` of every transition envelope. Operation envelopes carry their
/// artifact's own schema, so the tag alone routes an envelope to the transition fold.
pub const HISTORY_TRANSITION_SCHEMA: &str = "semio.history.transition";

/// 🧑‍🎨️ Author stamped on a committed checkpoint.
#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[value(rename_all = "camelCase")]
pub struct Author {
    pub id: String,
    pub name: String,
    #[value(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
}

/// 🚩️ The facts one checkpoint commit introduces: the change grouping the operations that
/// were uncommitted at the author, and the checkpoint stacking that change onto `parent_id`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransitionCheckpoint {
    pub checkpoint_id: String,
    pub parent_id: Option<String>,
    pub change_id: String,
    pub mutation_ids: Vec<MutationId>,
    pub description: Option<String>,
    pub saved_at: String,
    pub authors: Vec<Author>,
    pub message: Option<String>,
    pub timestamp: String,
    /// 🌿️ The alternative this checkpoint grows. `None` and the trunk id grow the trunk.
    pub line_id: Option<String>,
}

/// 📌️ One owned child's checkpoint pin, as `(child artifact uri, child checkpoint id)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransitionPin {
    pub child_uri: String,
    pub checkpoint_id: String,
}

/// ♻️ The effective input a [`HistoryTransition::Supersede`] installs for one operation: the
/// artifact aggregate op re-encoded canonically (`schema` names the artifact schema, `payload` holds
/// its `OpBinary` bytes), or a withdrawal that folds the operation as a no-op. The superseded
/// operation itself is never rewritten.
#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum InputReplacement {
    Input { schema: String, payload: Vec<u8> },
    Withdrawn,
}

/// 🎯️ One operation whose effective input a supersession replaces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupersededInput {
    pub target: MutationId,
    pub replacement: InputReplacement,
}

/// 📥️ An atomic batch of input replacements, effective in every alternative (`scope: None`) or only
/// while the alternative named `scope` is the fold's final alternative.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransitionSupersede {
    pub scope: Option<String>,
    pub inputs: Vec<SupersededInput>,
}

/// 🪆️ What one composed member gained in a gesture of its owner: its step under `owner` (the owner-path text of the member
/// holding it, empty for the document itself), the content it was born from when the gesture created it, and the encoded
/// envelopes of its own event log. A share above [`MEMBER_PART_BYTES`] travels as `parts` consecutive slices of its genesis
/// and events, all naming the same `digest`; a whole share has `parts` below 2 and no digest.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemberEvent {
    pub owner: String,
    pub slot: String,
    pub child_id: String,
    pub genesis: Option<Vec<u8>>,
    pub events: Vec<u8>,
    pub part: u32,
    pub parts: u32,
    pub digest: Vec<u8>,
}

/// ✂️ The most genesis and event bytes one member transition carries, leaving room for its address inside the per-operation
/// ceiling of the document backbone.
pub const MEMBER_PART_BYTES: usize = 196_608;
/// 🚫️ The most parts one member share is assembled from, which bounds what a receiver holds for it (192 MiB).
pub const MEMBER_PARTS_MAXIMUM: u32 = 1_024;

fn member_digest(genesis: Option<&[u8]>, events: &[u8]) -> Vec<u8> {
    let mut material = Vec::with_capacity(genesis.map_or(0, <[u8]>::len) + events.len() + 16);
    semio_framework_replication_wire_core::write_varint_u64(&mut material, genesis.map_or(0, |genesis| genesis.len() as u64 + 1));
    material.extend_from_slice(genesis.unwrap_or_default());
    semio_framework_replication_wire_core::write_bytes(&mut material, events);
    semio_framework_replication_crypto::RecordHasher::hash(&semio_framework_replication_wire_core::Blake3Hasher, &material).to_vec()
}

/// ✂️ The ordered parts `member` travels as: itself when it fits one transition.
pub fn split_member_event(member: MemberEvent) -> Vec<MemberEvent> {
    let genesis_length = member.genesis.as_ref().map_or(0, Vec::len);
    let total = genesis_length + member.events.len();
    if total <= MEMBER_PART_BYTES {
        return vec![member];
    }
    let parts = total.div_ceil(MEMBER_PART_BYTES);
    let digest = member_digest(member.genesis.as_deref(), &member.events);
    (0..parts)
        .map(|part| {
            let (start, end) = (part * MEMBER_PART_BYTES, ((part + 1) * MEMBER_PART_BYTES).min(total));
            let genesis = member.genesis.as_ref().map(|genesis| genesis[start.min(genesis_length)..end.min(genesis_length)].to_vec());
            let events = member.events[start.saturating_sub(genesis_length)..end.saturating_sub(genesis_length)].to_vec();
            MemberEvent { owner: member.owner.clone(), slot: member.slot.clone(), child_id: member.child_id.clone(), genesis, events, part: part as u32, parts: parts as u32, digest: digest.clone() }
        })
        .collect()
}

/// 🧩️ The whole share `parts` make, in any order; `None` while one is missing or when they do not add up to their digest.
pub fn join_member_event(parts: &[&MemberEvent]) -> Option<MemberEvent> {
    let first = parts.first()?;
    if first.parts > MEMBER_PARTS_MAXIMUM {
        return None;
    }
    let mut genesis = first.genesis.as_ref().map(|_| Vec::new());
    let mut events = Vec::new();
    for index in 0..first.parts {
        let part = parts.iter().find(|part| part.part == index && part.digest == first.digest)?;
        if let (Some(genesis), Some(slice)) = (genesis.as_mut(), part.genesis.as_ref()) {
            genesis.extend_from_slice(slice);
        }
        events.extend_from_slice(&part.events);
    }
    (member_digest(genesis.as_deref(), &events) == first.digest).then(|| MemberEvent { owner: first.owner.clone(), slot: first.slot.clone(), child_id: first.child_id.clone(), genesis, events, ..Default::default() })
}

/// 🏷️ The transition tag composed members travel under.
pub const HISTORY_MEMBERS_TAG: u64 = 8;

/// 📏️ Codec ceiling of [`TransitionSupersede::scope`] in UTF-8 bytes.
pub const SUPERSEDE_SCOPE_MAX_BYTES: usize = 256;
/// 🎒️ Codec ceiling of one [`InputReplacement::Input`] payload in bytes.
pub const SUPERSEDE_PAYLOAD_MAX_BYTES: usize = 262_144;

impl TransitionSupersede {
    /// 🔗️ The superseded operations in declaration order: the transition envelope's `dependencies`.
    pub fn targets(&self) -> Vec<MutationId> {
        self.inputs.iter().map(|input| input.target.clone()).collect()
    }

    /// 🛂️ The codec law every encoded supersession satisfies: at least one input, unique targets,
    /// `scope` at most [`SUPERSEDE_SCOPE_MAX_BYTES`], every payload at most [`SUPERSEDE_PAYLOAD_MAX_BYTES`].
    pub fn validate(&self) -> Result<(), semio_framework_replication_error::ProtocolError> {
        if self.scope.as_ref().is_some_and(|scope| scope.len() > SUPERSEDE_SCOPE_MAX_BYTES) {
            return Err(malformed(0, format!("supersede scope exceeds {SUPERSEDE_SCOPE_MAX_BYTES} bytes")));
        }
        if self.inputs.is_empty() {
            return Err(malformed(0, "supersede names no input"));
        }
        for (index, input) in self.inputs.iter().enumerate() {
            if self.inputs[..index].iter().any(|earlier| earlier.target == input.target) {
                return Err(malformed(0, format!("supersede repeats target {}", input.target.0)));
            }
            if let InputReplacement::Input { payload, .. } = &input.replacement {
                if payload.len() > SUPERSEDE_PAYLOAD_MAX_BYTES {
                    return Err(malformed(0, format!("supersede payload exceeds {SUPERSEDE_PAYLOAD_MAX_BYTES} bytes")));
                }
            }
        }
        Ok(())
    }
}

/// 🕰️ One structural history step. Every variant is a pure function of the fold state it
/// lands on, so replicas holding the same event set converge regardless of arrival order.
#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum HistoryTransition {
    /// ⏪️ The author withdraws its own operations (undo).
    Revert { mutation_ids: Vec<MutationId> },
    /// ⏩️ The author restores operations it reverted earlier (redo).
    Reinstate { mutation_ids: Vec<MutationId> },
    /// ✔️ A checkpoint commit.
    Commit(TransitionCheckpoint),
    /// 🏠️ A new alternative rooted at `checkpoint_id`. Registration is shared; it does not select any viewer's head.
    Branch { alternative_id: String, name: String, checkpoint_id: String },
    /// 📍️ Names `checkpoint_id` (and `alternative_id`, if any). A viewer head is local; this event selects none.
    Checkout { checkpoint_id: String, alternative_id: Option<String> },
    /// 🧩️ Re-identifies `checkpoint_id` as `pinned_checkpoint_id` once its composed children's pins are known.
    Repin { checkpoint_id: String, pinned_checkpoint_id: String, pins: Vec<TransitionPin> },
    /// ⌨️ Replaces the effective input of existing operations, non-destructively (history editing).
    Supersede(TransitionSupersede),
    /// 📥️ A whole-document load, carrying the document on its other side.
    Load(HistoryLoad),
    /// 🪆️ The composed members' share of one gesture, travelling in their owner's log so that every replica, a late one
    /// included, receives it with the owner's own step. The fold of the owner ignores it.
    Members { members: Vec<MemberEvent> },
}

/// 🧭️ The supersession a fold resolved for one operation: which transition installed it, who
/// authored it and when, its scope, and the effective input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffectiveSupersession {
    pub transition_id: String,
    pub actor: semio_framework_value::SharedUtf8,
    pub timestamp: HybridLogicalTimestamp,
    pub scope: Option<String>,
    pub replacement: InputReplacement,
}

/// 🌉️ Internally tagged on `"kind"` (`input` carries `schema` and `payload` bytes, `withdrawn` nothing).
impl semio_framework_value::ToValue for InputReplacement {
    fn to_value(&self) -> semio_framework_value::DslValue {
        match self {
            InputReplacement::Input { schema, payload } => semio_framework_value::DslValue::object(vec![
                ("kind".to_string(), semio_framework_value::DslValue::String("input".to_string())),
                ("schema".to_string(), semio_framework_value::ToValue::to_value(schema)),
                ("payload".to_string(), semio_framework_value::ToValue::to_value(payload)),
            ]),
            InputReplacement::Withdrawn => semio_framework_value::DslValue::object(vec![("kind".to_string(), semio_framework_value::DslValue::String("withdrawn".to_string()))]),
        }
    }
}
impl semio_framework_value::FromValue for InputReplacement {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        let semio_framework_value::DslValue::Object(fields) = value else {
            return Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("expected an object for InputReplacement, found {value:?}")));
        };
        let mut kind = None;
        let mut schema = None;
        let mut payload = None;
        for (key, entry) in fields {
            match key.as_str() {
                "kind" => kind = Some(<String as semio_framework_value::FromValue>::from_value(entry).map_err(|e| e.under("kind"))?),
                "schema" => schema = Some(<String as semio_framework_value::FromValue>::from_value(entry).map_err(|e| e.under("schema"))?),
                "payload" => payload = Some(<Vec<u8> as semio_framework_value::FromValue>::from_value(entry).map_err(|e| e.under("payload"))?),
                _ => {}
            }
        }
        match kind.as_deref() {
            Some("input") => Ok(InputReplacement::Input {
                schema: schema.ok_or_else(|| semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "InputReplacement::Input missing schema"))?,
                payload: payload.ok_or_else(|| semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "InputReplacement::Input missing payload"))?,
            }),
            Some("withdrawn") => Ok(InputReplacement::Withdrawn),
            Some(other) => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("unknown InputReplacement kind `{other}`"))),
            None => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "InputReplacement missing kind")),
        }
    }
}

impl semio_framework_value::ToValue for EffectiveSupersession {
    fn to_value(&self) -> semio_framework_value::DslValue {
        semio_framework_value::DslValue::object(vec![
            ("transitionId".to_string(), semio_framework_value::ToValue::to_value(&self.transition_id)),
            ("actor".to_string(), semio_framework_value::ToValue::to_value(&self.actor)),
            ("timestamp".to_string(), semio_framework_value::ToValue::to_value(&self.timestamp)),
            ("scope".to_string(), semio_framework_value::ToValue::to_value(&self.scope)),
            ("replacement".to_string(), semio_framework_value::ToValue::to_value(&self.replacement)),
        ])
    }
}
impl semio_framework_value::FromValue for EffectiveSupersession {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        let semio_framework_value::DslValue::Object(fields) = value else {
            return Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("expected an object for EffectiveSupersession, found {value:?}")));
        };
        let mut transition_id = None;
        let mut actor = None;
        let mut timestamp = None;
        let mut scope = None;
        let mut replacement = None;
        for (key, entry) in fields {
            match key.as_str() {
                "transitionId" => transition_id = Some(<String as semio_framework_value::FromValue>::from_value(entry).map_err(|e| e.under("transitionId"))?),
                "actor" => actor = Some(<semio_framework_value::SharedUtf8 as semio_framework_value::FromValue>::from_value(entry).map_err(|e| e.under("actor"))?),
                "timestamp" => timestamp = Some(<HybridLogicalTimestamp as semio_framework_value::FromValue>::from_value(entry).map_err(|e| e.under("timestamp"))?),
                "scope" => scope = <Option<String> as semio_framework_value::FromValue>::from_value(entry).map_err(|e| e.under("scope"))?,
                "replacement" => replacement = Some(<InputReplacement as semio_framework_value::FromValue>::from_value(entry).map_err(|e| e.under("replacement"))?),
                _ => {}
            }
        }
        Ok(EffectiveSupersession {
            transition_id: transition_id.ok_or_else(|| semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "EffectiveSupersession missing transitionId"))?,
            actor: actor.ok_or_else(|| semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "EffectiveSupersession missing actor"))?,
            timestamp: timestamp.ok_or_else(|| semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "EffectiveSupersession missing timestamp"))?,
            scope,
            replacement: replacement.ok_or_else(|| semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "EffectiveSupersession missing replacement"))?,
        })
    }
}

/// 🏷️ The kind of a [`HistoryTransition`], named by its wire tag's lower-case spelling.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HistoryTransitionKind {
    Revert,
    Reinstate,
    Commit,
    Branch,
    Checkout,
    Repin,
    Supersede,
    Load,
    Members,
}

impl HistoryTransitionKind {
    /// 📚️ Every kind, in wire-tag order.
    pub const ALL: [HistoryTransitionKind; 9] = [Self::Revert, Self::Reinstate, Self::Commit, Self::Branch, Self::Checkout, Self::Repin, Self::Supersede, Self::Load, Self::Members];

    /// 🔤️ The kind's name, as the transition corpus and every twin spell it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Revert => "revert",
            Self::Reinstate => "reinstate",
            Self::Commit => "commit",
            Self::Branch => "branch",
            Self::Checkout => "checkout",
            Self::Repin => "repin",
            Self::Supersede => "supersede",
            Self::Load => "load",
            Self::Members => "members",
        }
    }
}

impl HistoryTransition {
    /// 🔖️ This transition's kind.
    pub fn kind(&self) -> HistoryTransitionKind {
        match self {
            Self::Revert { .. } => HistoryTransitionKind::Revert,
            Self::Reinstate { .. } => HistoryTransitionKind::Reinstate,
            Self::Commit(_) => HistoryTransitionKind::Commit,
            Self::Branch { .. } => HistoryTransitionKind::Branch,
            Self::Checkout { .. } => HistoryTransitionKind::Checkout,
            Self::Repin { .. } => HistoryTransitionKind::Repin,
            Self::Supersede(_) => HistoryTransitionKind::Supersede,
            Self::Load(_) => HistoryTransitionKind::Load,
            Self::Members { .. } => HistoryTransitionKind::Members,
        }
    }
}

/// 🗂️ The shape of a history: a `Document` holds every transition; a `Config` holds its edits with undo and redo only —
/// never a checkpoint, an alternative, a pin or a supersession, which a config history does not persist.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum HistoryShape {
    #[default]
    Document,
    Config,
}

semio_framework_value::artifact_retire_leaf!(HistoryShape,HistoryTransitionKind);

impl HistoryShape {
    /// 🔏️ Whether a history of this shape holds a transition of `kind`.
    pub fn admits(self, kind: HistoryTransitionKind) -> bool {
        match self {
            Self::Document => true,
            Self::Config => matches!(kind, HistoryTransitionKind::Revert | HistoryTransitionKind::Reinstate),
        }
    }

    /// 🪞️ The shape's name, as the transition corpus and every twin spell it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Document => "document",
            Self::Config => "config",
        }
    }
}
//#endregion 🔖️Vocabulary

//#region 🔖️Codec
fn write_optional_str(out: &mut Vec<u8>, value: &Option<String>) {
    match value {
        Some(value) => {
            out.push(1);
            semio_framework_replication_wire_core::write_str(out, value);
        }
        None => out.push(0),
    }
}

fn read_u8(bytes: &[u8], pos: &mut usize) -> Result<u8, semio_framework_replication_error::ProtocolError> {
    let value = *bytes.get(*pos).ok_or_else(|| malformed(*pos, "truncated"))?;
    *pos += 1;
    Ok(value)
}

fn malformed(offset: usize, detail: impl Into<String>) -> semio_framework_replication_error::ProtocolError {
    semio_framework_replication_error::ProtocolError::Malformed { what: "history transition", offset: offset as u64, detail: detail.into() }
}

fn write_ids(out: &mut Vec<u8>, ids: &[MutationId]) {
    semio_framework_replication_wire_core::write_varint_u64(out, ids.len() as u64);
    for id in ids {
        semio_framework_replication_wire_core::write_str(out, &id.0);
    }
}

/// 🔃️ `tag varint | variant fields in declaration order` — the transition payload bytes. A
/// `Supersede` (tag 6) writes `scope option | input count varint | (target str | replacement u8
/// (0 = input: schema str, payload bytes; 1 = withdrawn))*` and must satisfy
/// [`TransitionSupersede::validate`], which [`decode_history_transition`] enforces. A `Load` (tag 7) writes `redo u8 |
/// head option | edits varint | archive_bytes varint | archive bytes`. `Members` (tag 8) writes `count varint |
/// (owner str | slot str | child_id str | genesis option bytes | events bytes | part varint | parts varint | digest bytes)*`.
pub fn encode_history_transition(transition: &HistoryTransition) -> Vec<u8> {
    let mut out = Vec::new();
    match transition {
        HistoryTransition::Revert { mutation_ids } => {
            semio_framework_replication_wire_core::write_varint_u64(&mut out, 0);
            write_ids(&mut out, mutation_ids);
        }
        HistoryTransition::Reinstate { mutation_ids } => {
            semio_framework_replication_wire_core::write_varint_u64(&mut out, 1);
            write_ids(&mut out, mutation_ids);
        }
        HistoryTransition::Commit(checkpoint) => {
            semio_framework_replication_wire_core::write_varint_u64(&mut out, 2);
            semio_framework_replication_wire_core::write_str(&mut out, &checkpoint.checkpoint_id);
            write_optional_str(&mut out, &checkpoint.parent_id);
            semio_framework_replication_wire_core::write_str(&mut out, &checkpoint.change_id);
            write_ids(&mut out, &checkpoint.mutation_ids);
            write_optional_str(&mut out, &checkpoint.description);
            semio_framework_replication_wire_core::write_str(&mut out, &checkpoint.saved_at);
            semio_framework_replication_wire_core::write_varint_u64(&mut out, checkpoint.authors.len() as u64);
            for author in &checkpoint.authors {
                semio_framework_replication_wire_core::write_str(&mut out, &author.id);
                semio_framework_replication_wire_core::write_str(&mut out, &author.name);
                write_optional_str(&mut out, &author.avatar);
            }
            write_optional_str(&mut out, &checkpoint.message);
            semio_framework_replication_wire_core::write_str(&mut out, &checkpoint.timestamp);
            write_optional_str(&mut out, &checkpoint.line_id);
        }
        HistoryTransition::Branch { alternative_id, name, checkpoint_id } => {
            semio_framework_replication_wire_core::write_varint_u64(&mut out, 3);
            semio_framework_replication_wire_core::write_str(&mut out, alternative_id);
            semio_framework_replication_wire_core::write_str(&mut out, name);
            semio_framework_replication_wire_core::write_str(&mut out, checkpoint_id);
        }
        HistoryTransition::Checkout { checkpoint_id, alternative_id } => {
            semio_framework_replication_wire_core::write_varint_u64(&mut out, 4);
            semio_framework_replication_wire_core::write_str(&mut out, checkpoint_id);
            write_optional_str(&mut out, alternative_id);
        }
        HistoryTransition::Repin { checkpoint_id, pinned_checkpoint_id, pins } => {
            semio_framework_replication_wire_core::write_varint_u64(&mut out, 5);
            semio_framework_replication_wire_core::write_str(&mut out, checkpoint_id);
            semio_framework_replication_wire_core::write_str(&mut out, pinned_checkpoint_id);
            semio_framework_replication_wire_core::write_varint_u64(&mut out, pins.len() as u64);
            for pin in pins {
                semio_framework_replication_wire_core::write_str(&mut out, &pin.child_uri);
                semio_framework_replication_wire_core::write_str(&mut out, &pin.checkpoint_id);
            }
        }
        HistoryTransition::Supersede(supersede) => {
            semio_framework_replication_wire_core::write_varint_u64(&mut out, 6);
            write_optional_str(&mut out, &supersede.scope);
            semio_framework_replication_wire_core::write_varint_u64(&mut out, supersede.inputs.len() as u64);
            for input in &supersede.inputs {
                semio_framework_replication_wire_core::write_str(&mut out, &input.target.0);
                match &input.replacement {
                    InputReplacement::Input { schema, payload } => {
                        out.push(0);
                        semio_framework_replication_wire_core::write_str(&mut out, schema);
                        semio_framework_replication_wire_core::write_bytes(&mut out, payload);
                    }
                    InputReplacement::Withdrawn => out.push(1),
                }
            }
        }
        HistoryTransition::Load(load) => {
            semio_framework_replication_wire_core::write_varint_u64(&mut out, HISTORY_LOAD_TAG);
            out.push(u8::from(load.redo));
            write_optional_str(&mut out, &load.head);
            semio_framework_replication_wire_core::write_varint_u64(&mut out, load.edits);
            semio_framework_replication_wire_core::write_varint_u64(&mut out, load.archive_bytes);
            semio_framework_replication_wire_core::write_bytes(&mut out, &load.archive);
        }
        HistoryTransition::Members { members } => {
            semio_framework_replication_wire_core::write_varint_u64(&mut out, HISTORY_MEMBERS_TAG);
            semio_framework_replication_wire_core::write_varint_u64(&mut out, members.len() as u64);
            for member in members {
                semio_framework_replication_wire_core::write_str(&mut out, &member.owner);
                semio_framework_replication_wire_core::write_str(&mut out, &member.slot);
                semio_framework_replication_wire_core::write_str(&mut out, &member.child_id);
                match &member.genesis {
                    Some(genesis) => {
                        out.push(1);
                        semio_framework_replication_wire_core::write_bytes(&mut out, genesis);
                    }
                    None => out.push(0),
                }
                semio_framework_replication_wire_core::write_bytes(&mut out, &member.events);
                semio_framework_replication_wire_core::write_varint_u64(&mut out, u64::from(member.part));
                semio_framework_replication_wire_core::write_varint_u64(&mut out, u64::from(member.parts));
                semio_framework_replication_wire_core::write_bytes(&mut out, &member.digest);
            }
        }
    }
    out
}

/// 🎯️ Inverse of [`encode_history_transition`]; refuses trailing bytes.
pub fn decode_history_transition(bytes: &(impl semio_framework_value::ByteReadSource+?Sized)) -> Result<HistoryTransition, semio_framework_replication_error::ProtocolError> {
    HistoryFoldJob::new(|control| async move { decode_history_transition_controlled(bytes, &control).await }).finish_cold()
}
//#endregion 🔖️Codec

//#region 🔖️Envelope
/// 🪪️ Content-addressed transition id: `transition-{hex16(blake3(hlc.actor varint | hlc.physical_ms varint |
/// hlc.logical varint | payload bytes))}`. The HLC already carries the author's numeric replica actor; the
/// envelope's free-form actor string is authentication metadata the hub rebinds to the socket subject, so it
/// never enters the address and every replica re-derives the same id from the authored `(hlc, payload)`.
pub fn history_transition_id(timestamp: &HybridLogicalTimestamp, payload: &(impl semio_framework_value::ByteReadSource+?Sized)) -> MutationId {
    let mut material = Vec::with_capacity(payload.byte_len() + 32);
    semio_framework_replication_wire_core::write_varint_u64(&mut material, timestamp.actor);
    semio_framework_replication_wire_core::write_varint_u64(&mut material, timestamp.physical_ms);
    semio_framework_replication_wire_core::write_varint_u64(&mut material, timestamp.logical);
    semio_framework_replication_wire_core::write_bytes(&mut material, payload);
    let digest = semio_framework_replication_crypto::RecordHasher::hash(&semio_framework_replication_wire_core::Blake3Hasher, &material);
    let mut id = String::with_capacity("transition-".len() + 16);
    id.push_str("transition-");
    for byte in &digest[..8] {
        id.push_str(&format!("{byte:02x}"));
    }
    MutationId(id)
}

/// 🌳️ The id of `document_id`'s trunk — the implicit root line every document starts on, active whenever no branched
/// alternative is: `trunk-{hex16(blake3(str "semio.history.trunk" | str document_id))}` (strings as `varint length |
/// utf-8`). The log never names it: a `Checkout` to the trunk carries no alternative, and the fold resolves the id.
pub fn trunk_alternative_id(document_id: &ArtifactId) -> String {
    let mut material = Vec::with_capacity(document_id.0.len() + 24);
    semio_framework_replication_wire_core::write_str(&mut material, "semio.history.trunk");
    semio_framework_replication_wire_core::write_str(&mut material, &document_id.0);
    let digest = semio_framework_replication_crypto::RecordHasher::hash(&semio_framework_replication_wire_core::Blake3Hasher, &material);
    let mut id = String::with_capacity("trunk-".len() + 16);
    id.push_str("trunk-");
    for byte in &digest[..8] {
        id.push_str(&format!("{byte:02x}"));
    }
    id
}

/// ✉️ Wraps `transition` as a causal envelope: schema-tagged payload, empty inverse (a
/// transition is undone by a later transition, never by an inverse payload), no target and no
/// transaction. A `Supersede` envelope's `dependencies` are its [`TransitionSupersede::targets`];
/// the conflict target is filled from the replacement op by the store, never at this level.
pub fn history_transition_envelope(transition: &HistoryTransition, document_id: &ArtifactId, actor: &ActorId, dependencies: Vec<MutationId>, timestamp: HybridLogicalTimestamp) -> semio_framework_replication_causal::MutationEnvelope {
    let payload = encode_history_transition(transition);
    let mutation_id = history_transition_id(&timestamp, &payload);
    let schema = SchemaId(HISTORY_TRANSITION_SCHEMA.to_string());
    semio_framework_replication_causal::MutationEnvelope {
        mutation_id,
        document_id: document_id.clone(),
        actor: actor.clone(),
        dependencies,
        observed: None,
        target: Vec::new(),
        diff: semio_framework_replication_causal::ArtifactDiff { schema: schema.clone(), payload:semio_framework_replication_causal::CausalPayload::try_from_slice(&payload).expect("bounded transition payload") },
        inverse: semio_framework_replication_causal::InverseMutation { schema, payload: Default::default() },
        timestamp,
        transaction: None, verb: None, line: None,
        references: None,
    }
}

/// 🔎️ Whether `envelope` is a history transition rather than a domain operation.
pub fn is_history_transition(envelope: &semio_framework_replication_causal::MutationEnvelope) -> bool {
    envelope.diff.schema.0 == HISTORY_TRANSITION_SCHEMA
}

/// 📤️ Decodes `envelope`'s transition, or `None` for a domain-operation envelope.
pub fn history_transition_from_envelope(envelope: &semio_framework_replication_causal::MutationEnvelope) -> Result<Option<HistoryTransition>, semio_framework_replication_error::ProtocolError> {
    if !is_history_transition(envelope) {
        return Ok(None);
    }
    decode_history_transition(&envelope.diff.payload).map(Some)
}
//#endregion 🔖️Envelope

//#region 🔖️Fold
/// ✏️ One edit as the fold sees it: its replica-local id, author, HLC and the wire
/// operations it owns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoldEdit {
    pub id: String,
    pub actor: Option<semio_framework_value::SharedUtf8>,
    pub timestamp: HybridLogicalTimestamp,
    pub mutation_ids: Vec<MutationId>,
    /// 📝️ The alternative this edit was authored on. `None` and the trunk id are the trunk.
    pub line: Option<String>,
}

/// 📦️ A change fact the fold materialized from a [`HistoryTransition::Commit`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoldChange {
    pub id: String,
    pub edit_ids: Vec<String>,
    pub description: Option<String>,
    pub saved_at: String,
}

/// ⛓️ A checkpoint fact the fold materialized, with its full change chain and pins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoldCheckpoint {
    pub id: String,
    pub change_ids: Vec<String>,
    pub parent_id: Option<String>,
    pub authors: Vec<Author>,
    pub message: Option<String>,
    pub timestamp: String,
    pub pins: Vec<TransitionPin>,
}

/// 🔱️ An alternative fact with the checkpoint chain the fold grew it to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoldAlternative {
    pub id: String,
    pub name: String,
    pub checkpoint_ids: Vec<String>,
}

/// 🧮️ Everything a document's history projects to: the active edits in HLC order, the redo
/// stack, the undo/redo transitions refused because they name an operation another actor authored
/// (`refused`, transition ids in fold order), the current checkpoint and alternative, every
/// change/checkpoint/alternative fact, and the effective supersession of every superseded operation
/// (every fold site folds an operation's effective input, never its original, once it is listed here).
/// `alternative` is `None` while the folded head is the trunk. `alternatives` lists the named alternatives only; the
/// implicit trunk ([`trunk_alternative_id`]) is never a row, its checkpoint chain is `trunk_checkpoint_ids` and
/// [`HistoryFold::lines`] walks the trunk chain (when it has one) followed by the named alternatives.
/// Which head was folded is the caller's [`ViewerHead`]; the event log does not store it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HistoryFold {
    pub applied: Vec<String>,
    pub redo: Vec<String>,
    pub refused: Vec<String>,
    pub checkpoint: Option<String>,
    pub alternative: Option<String>,
    pub trunk: String,
    pub changes: Vec<FoldChange>,
    pub checkpoints: Vec<FoldCheckpoint>,
    pub alternatives: Vec<FoldAlternative>,
    pub trunk_checkpoint_ids: Vec<String>,
    pub supersessions: HistoryFoldIndex<MutationId, EffectiveSupersession>,
}

impl HistoryFold {
    /// 🌳️ Every line with a checkpoint chain as `(id, checkpoint ids)`: the trunk first, once a commit gave it a chain, then each named alternative.
    pub fn lines(&self) -> impl Iterator<Item = (&str, &[String])> {
        (!self.trunk_checkpoint_ids.is_empty()).then_some((self.trunk.as_str(), self.trunk_checkpoint_ids.as_slice())).into_iter().chain(self.alternatives.iter().map(|alternative| (alternative.id.as_str(), alternative.checkpoint_ids.as_slice())))
    }
}

fn fold_error(detail: impl Into<String>) -> semio_framework_replication_error::ProtocolError {
    semio_framework_replication_error::ProtocolError::Malformed { what: "history fold", offset: 0, detail: detail.into() }
}

/// 👁 One replica's head. `checkpoint_id: None` is the tip of `line_id` (its committed chain plus
/// uncommitted edits tagged to that line). `Some` is that checkpoint alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewerHead {
    pub line_id: String,
    pub checkpoint_id: Option<String>,
}

impl ViewerHead {
    /// 📄️ The trunk of `document_id` at its tip. [`fold_history`] and hub Check In project this head.
    pub fn canonical_trunk(document_id: &ArtifactId) -> Self {
        Self { line_id: trunk_alternative_id(document_id), checkpoint_id: None }
    }
}

/// 🪢️ Folds `edits` and the transition envelopes in `transitions` in `(hlc, id)` order into the
/// canonical trunk projection: the trunk at its tip. A pure function of the event set plus that head.
/// See [`fold_history_for`].
pub trait HistoryTransitionEvents:Send+Sync{fn event_count(&self)->usize;fn event_at(&self,index:usize)->Option<&semio_framework_replication_causal::MutationEnvelope>;}
impl HistoryTransitionEvents for [semio_framework_replication_causal::MutationEnvelope]{fn event_count(&self)->usize{self.len()}fn event_at(&self,index:usize)->Option<&semio_framework_replication_causal::MutationEnvelope>{self.get(index)}}
impl HistoryTransitionEvents for Vec<semio_framework_replication_causal::MutationEnvelope>{fn event_count(&self)->usize{self.len()}fn event_at(&self,index:usize)->Option<&semio_framework_replication_causal::MutationEnvelope>{self.get(index)}}
impl<const N:usize> HistoryTransitionEvents for [semio_framework_replication_causal::MutationEnvelope;N]{fn event_count(&self)->usize{N}fn event_at(&self,index:usize)->Option<&semio_framework_replication_causal::MutationEnvelope>{self.get(index)}}

/// 🪞️ Sized view of any [`HistoryTransitionEvents`] so unsized containers coerce to `&dyn`.
struct HistoryTransitionEventsRef<'a,T:HistoryTransitionEvents+?Sized>(&'a T);
impl<T:HistoryTransitionEvents+?Sized> HistoryTransitionEvents for HistoryTransitionEventsRef<'_,T>{fn event_count(&self)->usize{self.0.event_count()}fn event_at(&self,index:usize)->Option<&semio_framework_replication_causal::MutationEnvelope>{self.0.event_at(index)}}

pub fn fold_history(document_id: &ArtifactId, edits: &[FoldEdit], transitions: &(impl HistoryTransitionEvents+?Sized), excluded: &std::collections::HashSet<String>) -> Result<HistoryFold, semio_framework_replication_error::ProtocolError> {
    fold_history_for(document_id, edits, transitions, excluded, &ViewerHead::canonical_trunk(document_id))
}

/// 📜️ [`fold_history`] for one viewer's [`ViewerHead`]. Branch registration, commits, repins, reverts
/// and supersessions are shared. The head selects `applied`, `checkpoint`, `alternative` and which
/// scoped supersessions are effective. A `Checkout` refuses an unknown checkpoint and otherwise
/// changes nothing. A `Branch` registers the alternative and does not select the head. An uncommitted
/// edit is visible only at the tip of the line it is tagged to (`FoldEdit::line` absent or the trunk id
/// means the trunk).
pub fn fold_history_for(document_id: &ArtifactId, edits: &[FoldEdit], transitions: &(impl HistoryTransitionEvents+?Sized), excluded: &std::collections::HashSet<String>, head: &ViewerHead) -> Result<HistoryFold, semio_framework_replication_error::ProtocolError> {
    HistoryFoldJob::new(|control| async move {
        let mut ignored=control.track(HistoryFoldIndex::<String,()>::new()).unwrap_or_else(|_|unreachable!("cold fold exclusions declare controlled ownership")).await;
        for id in excluded {control.insert_text(&mut ignored,copy_history_text(id,&control).await?,()).await?;}
        fold_history_for_controlled(document_id,edits,&HistoryTransitionEventsRef(transitions),&ignored,head,&control).await
    }).finish_cold()
}

//#endregion 🔖️Fold

mod owned_retirement {
    use super::*;
    semio_framework_value::artifact_retire_struct!(HistoryFold { applied, redo, refused, checkpoint, alternative, trunk, changes, checkpoints, alternatives, trunk_checkpoint_ids, supersessions });
    semio_framework_value::artifact_retire_struct!(EffectiveSupersession { transition_id, actor, timestamp, scope, replacement });
    semio_framework_value::artifact_retire_struct!(FoldChange { id, edit_ids, description, saved_at });
    semio_framework_value::artifact_retire_struct!(FoldCheckpoint { id, change_ids, parent_id, authors, message, timestamp, pins });
    semio_framework_value::artifact_retire_struct!(FoldAlternative { id, name, checkpoint_ids });
    semio_framework_value::artifact_retire_struct!(Author { id, name, avatar });
    semio_framework_value::artifact_retire_struct!(TransitionPin { child_uri, checkpoint_id });
    semio_framework_value::artifact_retire_struct!(FoldEdit { id, actor, timestamp, mutation_ids, line });
    semio_framework_value::artifact_retire_struct!(TransitionCheckpoint { checkpoint_id, parent_id, change_id, mutation_ids, description, saved_at, authors, message, timestamp, line_id });
    semio_framework_value::artifact_retire_struct!(TransitionSupersede { scope, inputs });
    semio_framework_value::artifact_retire_struct!(SupersededInput { target, replacement });
    semio_framework_value::artifact_retire_struct!(ViewerHead { line_id, checkpoint_id });
    semio_framework_value::artifact_retire_struct!(MemberEvent { owner, slot, child_id, genesis, events, part, parts, digest });
}

//! 📡️ dispatches of one streamed gesture — its tool statechart configuration by stable ids, the admission and base
//! 🫧️ The FEM editors' local-only transient: the gumball gesture each window has in flight, persisted between the
//! revision it opened on, and its open `ToolTransaction`'s provisional entries in value form. Artifact-level rather
//! than window-level so the SIBLING windows paint the gesture's preview too (the results window re-solves the moved
//! structure while the drag goes on), and keyed by the owning window id so two windows never clobber each other's
//! gesture. Never history, never shared; fem 2d and fem 3d both keep their gestures here.
//! Schema of record: `🧬️schema/🔣️.json`; design `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️30/NON-DESTRUCTIVE-HISTORY-EDITING/📋️design.md` §5.

use semio_framework_tool_machine::GesturePhase;

use semio_framework_tool_machine::GestureTool;

use semio_framework_tool_machine::ToolRefusal;

use semio_framework_tool_machine::ToolTransaction;

use semio_framework_tool_machine::ToolTransactionState;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;

//#region 🔖️State
/// 🫧️ Every open gumball gesture of one FEM artifact instance, by owning window id.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::SnapshotProjection, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct FemGumballTransient {
    pub gestures: Vec<FemGumballWindowGesture>,
}

/// 🪟️ One window's in-flight gumball gesture, keyed by its owning window id; the transient keeps these ordered by window.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct FemGumballWindowGesture {
    pub window: String,
    pub gesture: FemGumballGesture,
}

/// 💾️ One window's in-flight gumball gesture.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct FemGumballGesture {
    pub states: Vec<String>,
    pub verb: String,
    pub authoring_seed: String,
    pub base_revision: String,
    pub transaction: protocol::TransactionRef,
    pub entries: Vec<FemGumballEntry>,
}

/// 🧷️ One provisional entry of the open transaction, its mutation in value form.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct FemGumballEntry {
    pub key: String,
    pub mutation: semio_framework_value::DslValue,
}

impl FemGumballGesture {
    /// 💾️ The gesture a runner's parts persist: `Some` only while its transaction is open.
    pub fn persist<M: semio_framework_value::ToValue>(states: Vec<String>, verb: &str, authoring_seed: &str, base_revision: &str, transaction: Option<ToolTransaction<M>>) -> Option<Self> {
        let transaction = transaction.filter(|transaction| transaction.state() == ToolTransactionState::Open)?;
        Some(Self {
            states,
            verb: verb.to_string(),
            authoring_seed: authoring_seed.to_string(),
            base_revision: base_revision.to_string(),
            transaction: transaction.reference().clone(),
            entries: transaction.entries().iter().map(|(key, mutation)| FemGumballEntry { key: key.clone(), mutation: semio_framework_value::ToValue::to_value(mutation) }).collect(),
        })
    }

    /// 🧷️ The provisional entries decoded back into mutations; one that no longer decodes refuses the gesture (`Closed`).
    pub fn entries<M: semio_framework_value::FromValue>(&self) -> Result<Vec<(String, M)>, ToolRefusal> {
        self.entries.iter().map(|entry| Ok((entry.key.clone(), semio_framework_value::FromValue::from_value(entry.mutation.clone()).map_err(|_| ToolRefusal::Closed)?))).collect()
    }

    /// ⏯️ The statechart snapshot this gesture persisted, restored for machine `T` with `context`; a configuration the
    /// current chart cannot restore is refused (`Closed`), so the caller drops the gesture with zero trace.
    pub fn snapshot<T: machine::Machine>(&self, context: T::Context) -> Result<machine::Snapshot<T>, ToolRefusal> {
        let persisted = machine::PersistedSnapshot { version: 1, fingerprint: T::definition().fingerprint, states: self.states.clone(), history: Vec::new(), done: false };
        machine::restore::<T, machine::NoMigrations>(&persisted, context, &[]).map_err(|_| ToolRefusal::Closed)
    }
}

impl FemGumballTransient {
    /// 🪟️ This transient with `window`'s gesture replaced by `gesture` (`None` clears it).
    pub fn with_gesture(&self, window: &str, gesture: Option<FemGumballGesture>) -> Self {
        let mut gestures: Vec<FemGumballWindowGesture> = self.gestures.iter().filter(|entry| entry.window != window).cloned().collect();
        gestures.extend(gesture.map(|gesture| FemGumballWindowGesture { window: window.to_string(), gesture }));
        gestures.sort_by(|left, right| left.window.cmp(&right.window));
        Self { gestures }
    }

    /// 🔎️ The gesture `window` holds, if any.
    pub fn gesture(&self, window: &str) -> Option<&FemGumballGesture> {
        self.gestures.iter().find(|entry| entry.window == window).map(|entry| &entry.gesture)
    }

    /// 🪟️ The windows that hold a gesture, in order.
    pub fn windows(&self) -> impl Iterator<Item = &str> {
        self.gestures.iter().map(|entry| entry.window.as_str())
    }

    /// 👁️ `document` with every open gesture's provisional entries applied — the preview every window of this
    /// instance paints, never history. An entry that does not decode or apply is skipped.
    pub fn preview<S, R: Clone, M: semio_framework_value::FromValue + protocol::ColdMutation<R>>(&self, document: &S, to_reference: impl FnOnce(&S) -> R, from_reference: impl FnOnce(R) -> Option<S>) -> Option<S> {
        Self::fold(&self.open_entries::<M>()?, document, to_reference, from_reference)
    }

    /// 🧷️ Every open gesture's provisional entries decoded into mutations, `None` while no gesture holds one.
    fn open_entries<M: semio_framework_value::FromValue>(&self) -> Option<Vec<M>> {
        let entries: Vec<M> = self.gestures.iter().flat_map(|entry| &entry.gesture.entries).filter_map(|entry| semio_framework_value::FromValue::from_value(entry.mutation.clone()).ok()).collect();
        (!entries.is_empty()).then_some(entries)
    }

    /// 🧮️ `document` with `entries` applied through its reference form.
    fn fold<S, R: Clone, M: protocol::ColdMutation<R>>(entries: &[M], document: &S, to_reference: impl FnOnce(&S) -> R, from_reference: impl FnOnce(R) -> Option<S>) -> Option<S> {
        from_reference(entries.iter().fold(to_reference(document), |state, mutation| protocol::apply_diff_cold(protocol::ColdMutation::diff(mutation, &state).diff(), &state).unwrap_or(state)))
    }

    /// 🔑️ The identity of the preview of `base`: the base revision and every open gesture's provisional entries, hashed.
    fn preview_key(&self, base: &[u8; 32]) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        base.hash(&mut hasher);
        for entry in &self.gestures {
            entry.window.hash(&mut hasher);
            for provisional in &entry.gesture.entries {
                provisional.key.hash(&mut hasher);
                format!("{:?}", provisional.mutation).hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// 🧠️ Lends the instance's resident preview cache to `act`; `None` when the instance already closed its sessions.
    fn lend<S: semio_framework_value::retirement::RetireOwned, T>(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, act: impl FnOnce(&mut GesturePreviewCache<S>) -> T) -> Option<T> {
        let mut act = Some(act);
        owner.with_inference_session_cold(PREVIEW_SESSION, GesturePreviewCache::<S>::default, |cache| Ok(act.take().map(|act| act(cache)))).ok().flatten()
    }

    /// 👁️ Paints with the preview of `document` under every open gesture, built once per tick and kept in the mounted instance's resident cache so no render pays for the snapshot or its retirement: a render of the same tick (the sibling window) reuses it, the next tick or the gesture's end hands the superseded one to `retire`, the owner-less funded close, never to the interactive turn's grant. Without a base revision nothing is kept and the preview retires right after `paint`.
    #[expect(clippy::too_many_arguments, reason = "One preview resolution: the instance's resident cache, the base revision, the document with its two reference conversions, the funded retirement and the painter.")]
    pub fn with_preview<S, R, M, T>(
        &self,
        owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        base: Option<[u8; 32]>,
        document: &S,
        to_reference: impl FnOnce(&S) -> R,
        from_reference: impl FnOnce(R) -> Option<S>,
        retire: fn(S),
        paint: impl FnOnce(Option<&S>) -> T,
    ) -> T
    where
        S: semio_framework_value::retirement::RetireOwned,
        R: Clone,
        M: semio_framework_value::FromValue + protocol::ColdMutation<R>,
    {
        let Some(entries) = self.open_entries::<M>() else {
            Self::lend(owner, |cache: &mut GesturePreviewCache<S>| cache.clear(retire));
            return paint(None);
        };
        let key = base.map(|base| self.preview_key(&base));
        let cached = key.and_then(|key| Self::lend(owner, |cache: &mut GesturePreviewCache<S>| cache.take(key, retire)).flatten());
        let snapshot = cached.or_else(|| Self::fold(&entries, document, to_reference, from_reference));
        let painted = paint(snapshot.as_ref());
        match (key, snapshot) {
            (Some(key), Some(snapshot)) => {
                let mut held = Some(snapshot);
                Self::lend(owner, |cache: &mut GesturePreviewCache<S>| held.take().map(|snapshot| cache.put(key, snapshot, retire)));
                held.into_iter().for_each(retire);
            }
            (None, Some(snapshot)) => retire(snapshot),
            (_, None) => {}
        }
        painted
    }
}

/// 🏷️ The name of the preview cache among the sessions of a mounted instance.
const PREVIEW_SESSION: &str = "fem.gumball-preview";

/// 🗄️ One preview snapshot with the key of the tick it was built for.
#[derive(semio_framework_value::RetireOwned)]
struct CachedPreview<S: semio_framework_value::retirement::RetireOwned> {
    key: u64,
    snapshot: S,
}

/// 🗄️ The preview snapshot of the open gesture, resident in the mounted instance's operation owner beside its other sessions: built on a tick, reused by every window of that tick, handed to the owner-less funded close when superseded or cleared, and retired by the instance's own funded close ladder if the instance closes first.
#[derive(semio_framework_value::RetireOwned)]
pub struct GesturePreviewCache<S: semio_framework_value::retirement::RetireOwned> {
    slot: Option<CachedPreview<S>>,
}

impl<S: semio_framework_value::retirement::RetireOwned> Default for GesturePreviewCache<S> {
    fn default() -> Self {
        Self { slot: None }
    }
}

impl<S: semio_framework_value::retirement::RetireOwned> GesturePreviewCache<S> {
    /// 🎟️ The snapshot cached for `key`; a snapshot cached for another key retires through `retire` and `None` comes back.
    pub fn take(&mut self, key: u64, retire: fn(S)) -> Option<S> {
        let cached = self.slot.take()?;
        if cached.key == key {
            return Some(cached.snapshot);
        }
        retire(cached.snapshot);
        None
    }

    /// 📥️ Keeps `snapshot` for `key`; a snapshot it displaces retires through `retire`.
    pub fn put(&mut self, key: u64, snapshot: S, retire: fn(S)) {
        if let Some(displaced) = self.slot.replace(CachedPreview { key, snapshot }) {
            retire(displaced.snapshot);
        }
    }

    /// 🧹️ Hands the cached snapshot, if any, to `retire`.
    pub fn clear(&mut self, retire: fn(S)) {
        if let Some(cached) = self.slot.take() {
            retire(cached.snapshot);
        }
    }

    /// 🫙️ Whether no snapshot is cached.
    pub fn is_empty(&self) -> bool {
        self.slot.is_none()
    }
}
//#endregion 🔖️State

//#region 🛠️Drive
/// 🧮️ What one gumball dispatch did: the transaction it committed (publish it as ONE edit) and the next transient when
/// the dispatch opened, advanced, committed or dropped the window's gesture.
pub struct FemGumballDrive<M> {
    pub committed: Option<(protocol::TransactionRef, Vec<M>)>,
    pub transient: Option<FemGumballTransient>,
}

/// 🛠️ Drives `window`'s gumball tool through ONE dispatch of a transform verb on the shared streamed-gesture runner
/// ([`semio_framework_tool_machine::drive_gesture`]) against the gesture this transient holds for that window; a refused
/// start or tick raises its tool-transaction fault (`toolTransaction.closed` | `toolTransaction.unclosed`).
pub fn fem_gumball_drive<T: GestureTool<Gesture = FemGumballGesture>>(
    transient: &FemGumballTransient,
    window: &str,
    verb: &str,
    phase: GesturePhase,
    tick: Option<T::Tick>,
    authoring_seed: &str,
    base_revision: &str,
) -> Result<FemGumballDrive<T::Mutation>, semio_plugin::Fault> {
    let drive = semio_framework_tool_machine::drive_gesture::<T>(transient.gesture(window), verb, phase, tick, authoring_seed, base_revision)
        .map_err(|refusal| semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, refusal.code(), "the gumball tool refused the dispatch"))?;
    Ok(FemGumballDrive { committed: drive.committed, transient: drive.next.map(|gesture| transient.with_gesture(window, gesture)) })
}
//#endregion 🛠️Drive

//#region 🔖️Mutation
semio_plugin::transient_root! {
    state: FemGumballTransient,
    mutation: FemGumballTransientMutation,
    diff: FemGumballTransientDiff,
    owner: "✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🫧️transient",
    kind: "set-snapshot",
    display_name: "Set Gumball Transient",
    payload_schema: "🧬️schema/🔣️.json",
    envelope: "fem.gumballtransient",
    extension: "femgumballtransient",
    retained: true,
    fields: { gestures: Vec<FemGumballWindowGesture> },
}

semio_os_kernel::original_pack_value_operation_receiving!(FemGumballTransientMutation);

impl semio_framework_pack_json::ArtifactCanonicalJsonTree for FemGumballTransientMutation {
    fn canonical_tree_node(&self) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonNode<'_>, semio_framework_value::ValueError> {
        Ok(semio_framework_pack_json::ArtifactCanonicalJsonNode::Object(2))
    }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn semio_framework_pack_json::ArtifactCanonicalJsonTree, semio_framework_value::ValueError> {
        static KIND: &str = "snapshot";
        match (self, ordinal) {
            (_, 0) => Ok(&KIND),
            (Self::Snapshot { transient }, 1) => Ok(transient),
            _ => Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "canonical gumball mutation ordinal is absent")),
        }
    }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonText<'_>, semio_framework_value::ValueError> {
        match ordinal {
            0 => Ok("kind".into()),
            1 => Ok("transient".into()),
            _ => Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "canonical gumball mutation key ordinal is absent")),
        }
    }
}
//#endregion 🔖️Mutation

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

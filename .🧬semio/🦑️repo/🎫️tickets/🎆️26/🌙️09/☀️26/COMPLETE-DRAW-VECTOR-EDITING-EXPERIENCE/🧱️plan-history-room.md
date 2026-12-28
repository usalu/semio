# 🧱️ Stage H0: refuse before anything is recorded

Stops the silent loss of `📚️long-history.md` while the 8,192 bound exists: the change that does not fit is refused in English and German, nothing is recorded or shown, save and export stay possible, and from 80 % on a warning says so. Goes into batch 00 with `limit-refusal`. Prepared by reading; nothing is compiled or run. Drop it if the XLSX stage `atomic-gesture` (which removes the bound) lands first.

`C` = `🧰️framework/🔨️modules/📡️replication/🔗️causal`
`Q` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine`
`M` = `🧰️framework/🛍️products/💻️os/🔨️modules`
`K` = `🧰️framework/🔨️modules/🎠️kernel`
`R` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`

## A. A configurable limit and the test (behaviour unchanged, the test is red)

Already in the tree, unmounted: `M/🏪️store/🧪️tests/🚧️history-room/🦀️.rs` and its fixture `M/🏪️store/🧪️tests/🧫️fixtures/🚧️history-room/🔣️.json`. It publishes single gestures through a bound store with a limit of 32. After A alone, edit 33 is on screen and never announced (`an edit is on screen and was never announced`); after B it passes. 33 publications, seconds.

Run: `repo test` of the crate `os-store-durable-group-tests`, filter `a_change_the_history_cannot_hold_is_refused_before_it_shows`.

`C/🦀️.rs`

Find:

```
    drained: usize,
    pending: MutationDagFixedSlots<String>,
}
```

Replace with:

```
    drained: usize,
    pending: MutationDagFixedSlots<String>,
    limit: usize,
}
```

`C/🦀️.rs`

Find:

```
        Self { original_seed_stage:None,original_seed_epoch:0,envelopes: MutationDagFixedSlots::new(), applied: MutationDagFixedSlots::new(), drained: 0, pending: MutationDagFixedSlots::new() }
```

Replace with:

```
        Self { original_seed_stage:None,original_seed_epoch:0,envelopes: MutationDagFixedSlots::new(), applied: MutationDagFixedSlots::new(), drained: 0, pending: MutationDagFixedSlots::new(), limit: MUTATION_DAG_CAPACITY }
```

`C/🦀️.rs`

Find:

```
drained: self.drained, pending: self.pending.clone() }
```

Replace with:

```
drained: self.drained, pending: self.pending.clone(), limit: self.limit }
```

`C/🦀️.rs`

Find:

```
        Self { original_seed_stage:None,original_seed_epoch:0,envelopes: MutationDagFixedSlots::empty(), applied: MutationDagFixedSlots::empty(), drained: 0, pending: MutationDagFixedSlots::empty() }
    }

```

Replace with:

```
        Self { original_seed_stage:None,original_seed_epoch:0,envelopes: MutationDagFixedSlots::empty(), applied: MutationDagFixedSlots::empty(), drained: 0, pending: MutationDagFixedSlots::empty(), limit: MUTATION_DAG_CAPACITY }
    }

    /// 🎚️ Lowers how many identities this history admits; [`MUTATION_DAG_CAPACITY`] is the most its tables hold.
    #[cfg(any(test, feature = "history-limit"))]
    pub fn limit_identities(&mut self, limit: usize) {
        self.limit = limit.min(MUTATION_DAG_CAPACITY);
    }

```

`C/🦀️.rs`

Find:

```
        if self.envelopes.len() + seeded_only == MUTATION_DAG_CAPACITY {
```

Replace with:

```
        if self.envelopes.len() + seeded_only >= self.limit {
```

`C/🦀️.rs`

Find:

```
if unique_seed&&self.envelopes.len()+seeded_only==MUTATION_DAG_CAPACITY{
```

Replace with:

```
if unique_seed&&self.envelopes.len()+seeded_only>=self.limit{
```

`C/🌱️original-seeds/🦀️.rs`

Find:

```
if self.envelopes.len()+stage.seeded>=MUTATION_DAG_CAPACITY{
```

Replace with:

```
if self.envelopes.len()+stage.seeded>=self.limit{
```

`Q/📥️lifted/🏪️store/📑️delegating-operations-and-publication/🦀️.rs`

Find:

```
    /// 🪞️ Delegates to [`StoreLog::admit_history_shape`].
    #[inline] pub fn admit_history_shape(&self, envelopes: &[semio_os_spr::MutationEnvelope]) -> Result<(), VcsError> { self.log.admit_history_shape(envelopes) }
```

Replace with:

```
    /// 🪞️ Delegates to [`StoreLog::admit_history_shape`].
    #[inline] pub fn admit_history_shape(&self, envelopes: &[semio_os_spr::MutationEnvelope]) -> Result<(), VcsError> { self.log.admit_history_shape(envelopes) }

    /// 🎚️ Lowers how many causal identities this document admits.
    #[cfg(feature = "history-limit")]
    #[inline] pub fn limit_history_identities(&mut self, limit: usize) { self.log.dag.limit_identities(limit) }
```

`M/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/🦀️.rs`

Find:

```
mod published_reload_tests;

```

Replace with:

```
mod published_reload_tests;
#[path = "../../../../🧪️tests/🚧️history-room/🦀️.rs"]
mod history_room_tests;

```

The limit is a test seam behind the feature `history-limit`, forwarded down to the causal crate; only the companion test crate turns it on, so no product build can lower the bound.

`🧰️framework/🔨️modules/📡️replication/🔗️causal/📦️packages/🦀️rust/Cargo.toml`

Find:

```
[dependencies]
semio-framework-replication-codec = { path = "../../../⚙️codec/📦️packages/🦀️rust" }
```

Replace with:

```
[features]
history-limit = []

[dependencies]
semio-framework-replication-codec = { path = "../../../⚙️codec/📦️packages/🦀️rust" }
```

`🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/Cargo.toml`

Find:

```
deflate = ["dep:semio-framework-deflate", "semio-framework-replication-codec/deflate", "semio-framework-replication-format/deflate"]
```

Replace with:

```
deflate = ["dep:semio-framework-deflate", "semio-framework-replication-codec/deflate", "semio-framework-replication-format/deflate"]
history-limit = ["semio-framework-replication-causal/history-limit"]
```

`🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📦️packages/🦀️rust/Cargo.toml`

Find:

```
mutation-testing = ["semio-os-command/mutation-testing"]
```

Replace with:

```
mutation-testing = ["semio-os-command/mutation-testing"]
history-limit = ["semio-framework-replication/history-limit"]
```

`🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📦️packages/🦀️rust/Cargo.toml`

Find:

```
replay-census = []
```

Replace with:

```
replay-census = []
history-limit = ["semio-os-spr/history-limit"]
```

`🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/Cargo.toml`

Find:

```
semio-os-store-engine = { path = "../../../../../../⚙️engine/📦️packages/🦀️rust" }
```

Replace with:

```
semio-os-store-engine = { path = "../../../../../../⚙️engine/📦️packages/🦀️rust", features = ["history-limit"] }
```

## B. The rule, the words and the warning

### Table (test first)

New file `C/🧪️tests/🧫️fixtures/🧮️history-room/🔣️.json`:

```json
{
  "capacity": 8192,
  "reserve": 512,
  "cases": [
    {"name": "a new document", "edits": [], "transitions": 0, "identities": 0, "more": 2, "reserve": 512, "admitted": true, "percent": 0},
    {"name": "one operation is one identity", "edits": [{"operations": 1, "count": 3}], "transitions": 2, "identities": 5, "more": 1, "reserve": 0, "admitted": true, "percent": 0},
    {"name": "several operations cost one more", "edits": [{"operations": 100, "count": 1}], "transitions": 0, "identities": 101, "more": 1, "reserve": 0, "admitted": true, "percent": 1},
    {"name": "the last step before the warning", "edits": [{"operations": 1, "count": 6143}], "transitions": 0, "identities": 6143, "more": 1, "reserve": 512, "admitted": true, "percent": 79},
    {"name": "the warning starts at 80 percent", "edits": [{"operations": 1, "count": 6144}], "transitions": 0, "identities": 6144, "more": 1, "reserve": 512, "admitted": true, "percent": 80},
    {"name": "the last edit before the reserve", "edits": [{"operations": 1, "count": 7678}], "transitions": 0, "identities": 7678, "more": 2, "reserve": 512, "admitted": true, "percent": 99},
    {"name": "the first edit inside the reserve", "edits": [{"operations": 1, "count": 7679}], "transitions": 0, "identities": 7679, "more": 2, "reserve": 512, "admitted": false, "percent": 99},
    {"name": "undo uses the reserve", "edits": [{"operations": 1, "count": 7679}], "transitions": 512, "identities": 8191, "more": 1, "reserve": 0, "admitted": true, "percent": 100},
    {"name": "a full history refuses undo too", "edits": [{"operations": 1, "count": 7680}], "transitions": 512, "identities": 8192, "more": 1, "reserve": 0, "admitted": false, "percent": 100},
    {"name": "two-operation edits count three", "edits": [{"operations": 2, "count": 2731}], "transitions": 0, "identities": 8193, "more": 0, "reserve": 0, "admitted": false, "percent": 100}
  ]
}
```

`C/🧪️tests/🔬️unit/🦀️.rs`

Find:

```
#[test]
fn opdagerror_display_is_non_empty() {
```

Replace with:

```
#[test]
fn history_identities_admission_and_fill_follow_the_neutral_table() {
    let table: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧮️history-room/🔣️.json")).expect("history room table");
    let history = MutationDag::empty();
    assert_eq!(table["capacity"].as_u64(), Some(MUTATION_DAG_CAPACITY as u64));
    assert_eq!(table["reserve"].as_u64(), Some(history.history_verb_reserve() as u64));
    let number = |value: &serde_json::Value| value.as_u64().expect("count") as usize;
    for case in table["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let edits = case["edits"].as_array().expect("edits").iter().flat_map(|run| std::iter::repeat_n(number(&run["operations"]), number(&run["count"])));
        let held = MutationDag::history_identities(edits, number(&case["transitions"]));
        assert_eq!(held, number(&case["identities"]), "{name}");
        assert_eq!(history.admits_identities(held, number(&case["more"]), number(&case["reserve"])), case["admitted"].as_bool().expect("admitted"), "{name}");
        assert_eq!(history.history_fill_percent(held) as usize, number(&case["percent"]), "{name}");
    }
}

#[test]
fn opdagerror_display_is_non_empty() {
```

`C/🦀️.rs`

Find:

```
    /// 🎚️ Lowers how many identities this history admits;
```

Replace with:

```
    /// 🧮️ Identities a history holds once it is opened again: an edit of one operation is one, an edit of several is the edit and each operation, a transition is one.
    pub fn history_identities(operations_per_edit: impl IntoIterator<Item = usize>, transitions: usize) -> usize {
        operations_per_edit.into_iter().map(|operations| if operations == 1 { 1 } else { operations.saturating_add(1) }).fold(transitions, usize::saturating_add)
    }

    /// ↩️ Identities kept free for undo, redo and checkpoints once edits are refused: a sixteenth of the limit.
    pub fn history_verb_reserve(&self) -> usize {
        self.limit / 16
    }

    /// 🚧️ Whether `more` identities fit beside `held` while `reserve` stays free.
    pub fn admits_identities(&self, held: usize, more: usize, reserve: usize) -> bool {
        held.saturating_add(more).saturating_add(reserve) <= self.limit
    }

    /// 📊️ How full the room for edits is with `held` identities, in percent.
    pub fn history_fill_percent(&self, held: usize) -> u32 {
        (held.saturating_mul(100) / (self.limit - self.history_verb_reserve()).max(1)).min(100) as u32
    }

    /// 🎚️ Lowers how many identities this history admits;
```

### The store asks before it records

`Q/🧱️store-components/📥️lifted/🏪️store/📒️store-log-operations/🦀️.rs`

Find:

```
    /// 🖊️ The actor this replica authors its history transitions as.
```

Replace with:

```
    /// 🚧️ Refuses, before anything is recorded, `count` history transitions authored here that the history could not hold. A peer's
    /// transitions are never asked: what does not fit is judged before it is folded, and one already held replays.
    pub fn admit_transition_room(&self, count: usize) -> Result<(), VcsError> {
        self.admit_identity_room(count, 0)
    }

    /// 🚧️ Refuses, before anything is recorded, one edit of `operations` that the history could not hold beside the reserve.
    pub fn admit_edit_room(&self, operations: usize) -> Result<(), VcsError> {
        self.admit_identity_room(semio_os_spr::MutationDag::history_identities([operations], 0), self.dag.history_verb_reserve())
    }

    /// 📊️ How full the room for edits is, in percent.
    pub fn history_full_percent(&self) -> u32 {
        self.dag.history_fill_percent(self.held_identities())
    }

    fn held_identities(&self) -> usize {
        semio_os_spr::MutationDag::history_identities(self.envelope.vcs.edits.iter().map(|edit| edit.forwards.len()), self.envelope.transitions.iter().count())
    }

    fn admit_identity_room(&self, more: usize, reserve: usize) -> Result<(), VcsError> {
        if self.dag.admits_identities(self.held_identities(), more, reserve) { Ok(()) } else { Err(VcsError::HistoryFull { capacity: self.envelope.vcs.edits.len() }) }
    }

    /// 🖊️ The actor this replica authors its history transitions as.
```

`Q/🧱️store-components/📥️lifted/🏪️store/🖱️store-cursor-operations/🦀️.rs`

Find:

```
        if admitted_items==0{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"batched publication requires original mutation inputs"));}
```

Replace with:

```
        if admitted_items==0{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"batched publication requires original mutation inputs"));}
        store_log.admit_edit_room(admitted_items).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"history.full: this document's history is full"))?;
```

`Q/🧱️store-components/📥️lifted/🏪️store/🖱️store-cursor-operations/🦀️.rs`

Find:

```
        let admitted_items = source.inputs.len();
        let line = match store_log.authoring_line() {
```

Replace with:

```
        let admitted_items = source.inputs.len();
        if let Err(error) = store_log.admit_edit_room(admitted_items) {
            return Err(reject(error.to_string(), source));
        }
        let line = match store_log.authoring_line() {
```

`Q/🎞️live/📥️lifted/🏪️store/🛰️history-lane-commands-and-outbound/🦀️.rs`

Find:

```
            return Err(VcsError::TransactionOpen { transaction_id });
        }
        let started_at = now_iso();
        let pre_snapshot = Arc::clone(&*store_live.current);
```

Replace with:

```
            return Err(VcsError::TransactionOpen { transaction_id });
        }
        if let Err(error) = store_log.admit_edit_room(mutations.len()) {
            retire_operations::<P, Mutation>(mutations);
            return Err(error);
        }
        let started_at = now_iso();
        let pre_snapshot = Arc::clone(&*store_live.current);
```

`Q/📥️lifted/🏪️store/📑️delegating-operations-and-publication/🦀️.rs`

Find:

```
    /// 🎚️ Lowers how many causal identities this document admits.
```

Replace with:

```
    /// 🚧️ Delegates to [`StoreLog::admit_edit_room`].
    #[inline] pub fn admit_edit_room(&self, operations: usize) -> Result<(), VcsError> { self.log.admit_edit_room(operations) }

    /// 📊️ Delegates to [`StoreLog::history_full_percent`].
    #[inline] pub fn history_full_percent(&self) -> u32 { self.log.history_full_percent() }

    /// 🎚️ Lowers how many causal identities this document admits.
```

`M/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs`

Find:

```
                    let streams=emit.transaction_phase==TransactionPhase::Stream;
                    let outbound=self.stores.store.backbone_ref().is_some();
```

Replace with:

```
                    if let Err(error) = self.stores.store.admit_edit_room(emit.artifact_mutation_iter().count()) {
                        return Err(store_publication_fault(error).into());
                    }
                    let streams=emit.transaction_phase==TransactionPhase::Stream;
                    let outbound=self.stores.store.backbone_ref().is_some();
```

`Q/📥️lifted/🏪️store/🚦️cursor-admission-dispatch-and-apply-batch/🦀️.rs`

Find:

```
        if let Err(error) = self.admit_history_shape(&envelopes) {
```

Replace with:

```
        if let Err(error) = self.admit_history_shape(&envelopes).and_then(|()| self.log.admit_transition_room(envelopes.len())) {
```

`Q/🎞️live/📥️lifted/🏪️store/🛰️history-lane-commands-and-outbound/🦀️.rs`

Find:

```
            store_log.admit_history_shape(std::slice::from_ref(&envelope))?;
```

Replace with:

```
            store_log.admit_history_shape(std::slice::from_ref(&envelope))?;
            store_log.admit_transition_room(1)?;
```

### The words (the existing `history.full` says what happened; `history.nearly-full` is new)

`K/📜️history/🦀️.rs`

Find:

```
pub const HISTORY_NOTICE_LABELS: [(&str, &str, &str); 16] = [
```

Replace with:

```
pub const HISTORY_NOTICE_LABELS: [(&str, &str, &str); 17] = [
```

`K/📜️history/🦀️.rs`

Find:

```
    ("history.full", "This document's history is full ({n} edits).", "Der Verlauf dieses Dokuments ist voll ({n} Bearbeitungen)."),
```

Replace with:

```
    ("history.full", "This document's history is full ({n} edits). This change was not made; saving and exporting still work.", "Der Verlauf dieses Dokuments ist voll ({n} Bearbeitungen). Diese Änderung wurde nicht vorgenommen; Speichern und Exportieren funktionieren weiterhin."),
    ("history.nearly-full", "This document's history is {n} % full. At 100 % no further changes are recorded; save or export your work.", "Der Verlauf dieses Dokuments ist zu {n} % voll. Bei 100 % werden keine weiteren Änderungen aufgezeichnet; speichere oder exportiere deine Arbeit."),
```

`K/🏷️notice-labels/🟦️.ts`

Find:

```
  { code: "history.full", en: "This document's history is full ({n} edits).", de: "Der Verlauf dieses Dokuments ist voll ({n} Bearbeitungen)." },
```

Replace with:

```
  { code: "history.full", en: "This document's history is full ({n} edits). This change was not made; saving and exporting still work.", de: "Der Verlauf dieses Dokuments ist voll ({n} Bearbeitungen). Diese Änderung wurde nicht vorgenommen; Speichern und Exportieren funktionieren weiterhin." },
  { code: "history.nearly-full", en: "This document's history is {n} % full. At 100 % no further changes are recorded; save or export your work.", de: "Der Verlauf dieses Dokuments ist zu {n} % voll. Bei 100 % werden keine weiteren Änderungen aufgezeichnet; speichere oder exportiere deine Arbeit." },
```

`K/🧪️tests/🧫️fixtures/🧫️history-notices/🔣️.json`

Find:

```
      "en": "This document's history is full ({n} edits).",
      "de": "Der Verlauf dieses Dokuments ist voll ({n} Bearbeitungen)."
    },
```

Replace with:

```
      "en": "This document's history is full ({n} edits). This change was not made; saving and exporting still work.",
      "de": "Der Verlauf dieses Dokuments ist voll ({n} Bearbeitungen). Diese Änderung wurde nicht vorgenommen; Speichern und Exportieren funktionieren weiterhin."
    },
    {
      "code": "history.nearly-full",
      "en": "This document's history is {n} % full. At 100 % no further changes are recorded; save or export your work.",
      "de": "Der Verlauf dieses Dokuments ist zu {n} % voll. Bei 100 % werden keine weiteren Änderungen aufgezeichnet; speichere oder exportiere deine Arbeit."
    },
```

`🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/🧫️fault-notices/🔣️.json`

Find:

```
"This document's history is full (64 edits)."
```

Replace with:

```
"This document's history is full (64 edits). This change was not made; saving and exporting still work."
```

`R/🛠️ShellHelpers/⏪️time-travel/🧪️tests/🧺️list-notices-and-document-load/🟦️.tsx`

Find:

```
toBe("This document's history is full (12 edits).");
```

Replace with:

```
toBe("This document's history is full (12 edits). This change was not made; saving and exporting still work.");
    expect(historyRoomNoticeV1(79)).toBeNull();
    expect(historyRoomNoticeV1(80)?.code).toBe("history.nearly-full");
```

`🧰️framework/🔨️modules/⏪️time-travel/🧪️testing/🌍️copy/🟦️.ts`

Find:

```
/^This document's history is full \((\d+) edits\)\.$/
```

Replace with:

```
/^This document's history is full \((\d+) edits\)\. This change was not made; saving and exporting still work\.$/
```

`🧰️framework/🔨️modules/⏪️time-travel/🧪️testing/🌍️copy/🟦️.ts`

Find:

```
/^Der Verlauf dieses Dokuments ist voll \((\d+) Bearbeitungen\)\.$/
```

Replace with:

```
/^Der Verlauf dieses Dokuments ist voll \((\d+) Bearbeitungen\)\. Diese Änderung wurde nicht vorgenommen; Speichern und Exportieren funktionieren weiterhin\.$/
```

### The warning from 80 % on

`K/📜️history/🦀️.rs`

Find:

```
    #[serde(default)]
    #[value(default)]
    pub edit_count: u32,
}
```

Replace with:

```
    #[serde(default)]
    #[value(default)]
    pub edit_count: u32,
    /// 📊️ How full the history is, in percent of the room for edits; from 80 on a host warns (`history.nearly-full`).
    #[serde(default)]
    #[value(default)]
    pub history_full_percent: u32,
}
```

`K/🕰️history/🟦️.ts`

Find:

```
  readonly editCount?: number;
};
```

Replace with:

```
  readonly editCount?: number;
  /** 📊️ How full the history is, in percent of the room for edits (absent = 0). */
  readonly historyFullPercent?: number;
};
```

`K/🧬️schema/🔣️history-patch/🔣️.json`

Find:

```
        "editCount": {
          "$ref": "#/definitions/U32"
        }

```

Replace with:

```
        "editCount": {
          "$ref": "#/definitions/U32"
        },
        "historyFullPercent": {
          "$ref": "#/definitions/U32"
        }

```

`M/🔌️plugin/🧵️instance/🖼️render/📥️staging/📜️history-view/🦀️.rs`

Find:

```
            edit_count: u32::try_from(self.stores.store.envelope().vcs.edits.len()).unwrap_or(u32::MAX),

```

Replace with:

```
            edit_count: u32::try_from(self.stores.store.envelope().vcs.edits.len()).unwrap_or(u32::MAX),
            history_full_percent: self.stores.store.history_full_percent(),

```

`R/🛠️ShellHelpers/🔩️plumbing/🟦️.ts`

Find:

```
  readonly editCount: number;

```

Replace with:

```
  readonly editCount: number;
  readonly historyFullPercent: number;

```

`R/🛠️ShellHelpers/🔩️plumbing/🟦️.ts`

Find:

```
reprojection: null, editCount: 0 };
```

Replace with:

```
reprojection: null, editCount: 0, historyFullPercent: 0 };
```

`R/🛠️ShellHelpers/🔩️plumbing/🟦️.ts`

Find:

```
editCount: patch.editCount ?? 0 };
```

Replace with:

```
editCount: patch.editCount ?? 0, historyFullPercent: patch.historyFullPercent ?? 0 };
```

`R/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx`

Find:

```
/** 🔕️ The notice a refused dispatch earns:
```

Replace with:

```
/** ⚠️ The warning a history at `percent` of its room earns: `null` below 80. */
export function historyRoomNoticeV1(percent: number): ShellNoticeV1 | null {
  return percent >= 80 ? historyLaneNoticeV1({ code: "history.nearly-full" }, percent) : null;
}

/** 🔕️ The notice a refused dispatch earns:
```

`R/🛠️ShellHelpers/⏪️time-travel/🧪️tests/🧺️list-notices-and-document-load/🟦️.tsx` (import)

Find:

```
historyLaneNoticeV1,
```

Replace with:

```
historyLaneNoticeV1, historyRoomNoticeV1,
```

`R/🏛️ShellHost/🎮️focus-and-input/🎯️focused-program-and-introduction/🟦️.tsx`

Find:

```
resolveFrameworkLayoutSeed } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
```

Replace with:

```
resolveFrameworkLayoutSeed, historyRoomNoticeV1 } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
```

`R/🏛️ShellHost/🎮️focus-and-input/🎯️focused-program-and-introduction/🟦️.tsx`

Find:

```
  const focusedHistoryEntries = useSyncExternalStore(historyStore.subscribe, () => focusedHistoryV1().entries, () => EMPTY_SHELL_HISTORY_PROJECTION_V1.entries);

```

Replace with:

```
  const focusedHistoryEntries = useSyncExternalStore(historyStore.subscribe, () => focusedHistoryV1().entries, () => EMPTY_SHELL_HISTORY_PROJECTION_V1.entries);
  const historyNearlyFull = useSyncExternalStore(historyStore.subscribe, () => historyRoomNoticeV1(focusedHistoryV1().historyFullPercent) !== null, () => false);
  useEffect(() => {
    const notice = historyRoomNoticeV1(focusedHistoryV1().historyFullPercent);
    if (notice !== null) core.showTransientNoticeRef.current(notice.text, "warning", notice.code);
  }, [historyNearlyFull, focusedHistoryKey]);

```

`R/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/⏪️history/🧬️component/🦀️.rs`

Find:

```
    pub history_current_checkpoint_id: Option<String>,

```

Replace with:

```
    pub history_current_checkpoint_id: Option<String>,
    /// 📊️ `HistoryPatch.historyFullPercent` as last carried.
    pub history_full_percent: u32,

```

`R/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🐙️state/🧩️session-and-topology/🦀️.rs`

Find:

```
                history_current_checkpoint_id: None,

```

Replace with:

```
                history_current_checkpoint_id: None,
                history_full_percent: 0,

```

`R/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/⏪️time-travel/🦀️.rs`

Find:

```
    /// ⏪️ Takes the session status one history patch carries (absent = no session) and answers its transition
```

Replace with:

```
    /// ⚠️ Warns once when the history a patch describes reaches 80 % of its room.
    pub fn observe_history_room(&mut self, percent: u32) {
        let reached = self.history.history_full_percent < 80 && percent >= 80;
        self.history.history_full_percent = percent;
        if let Some((en, de)) = semio_framework::kernel::history_notice("history.nearly-full").filter(|_| reached) {
            let text = if self.prefs.active_locale() == Locale::De { de } else { en };
            self.chrome.show_transient_notice(text.replace("{n}", &percent.to_string()), semio_framework::Severity::Warning, Some("history.nearly-full"));
        }
    }

    /// ⏪️ Takes the session status one history patch carries (absent = no session) and answers its transition
```

`R/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/🎬️shell-actions/🦀️.rs`

Find:

```
                self.history.observe_history_reprojection(patch.reprojection.as_ref());

```

Replace with:

```
                self.history.observe_history_reprojection(patch.reprojection.as_ref());
                self.observe_history_room(patch.history_full_percent);

```

`R/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/⏪️time-travel/🦀️.rs`

Find:

```
                self.history.observe_history_reprojection(patch.reprojection.as_ref());

```

Replace with:

```
                self.history.observe_history_reprojection(patch.reprojection.as_ref());
                self.observe_history_room(patch.history_full_percent);

```

`R/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🔄️backbone-and-check-in/🦀️.rs`

Find:

```
                self.history.observe_history_reprojection(patch.reprojection.as_ref());

```

Replace with:

```
                self.history.observe_history_reprojection(patch.reprojection.as_ref());
                self.as_session().observe_history_room(patch.history_full_percent);

```

## Not in this stage

- Closed by the list `🧾️edits/history-room-gaps` (same batch) and `history-room-units` (after `multi-user`): the transaction lane, config and draft in the same gesture, composed groups, peers at the bound, the hub. See "H0 gaps" below.

## H0 gaps (lists, not compiled)

`A` = `Q/📥️lifted/🏪️store`, `T` = `Q/🎞️live/📥️lifted/🏪️store/📣️replay-invalidation-announcements-and-transactions/🦀️.rs`

- Gesture in the transaction lane: asked before the first and every later append; commit adds no identity (the open edit is already counted, and it stays counted while lifted for a peer's change).
- Config and draft: asked together with the artifact before the first of the three records. Transient, window transient and presence keep no history (`M/🏪️store/🫧️ephemeral/🌫️transient-and-interaction-stores/🦀️.rs:12-19`: a current value and a generation). Window config publishes through its own `ArtifactStore` partitions, so the store's own refusal covers it; it is not asked before the artifact records.
- Composed members: every member batch passes the store's admission before it stages (`Q/🧱️store-components/📥️lifted/🏪️store/🖱️store-cursor-operations/🦀️.rs:361-384`), and a group becomes visible only whole.
- Peer at the bound: nothing is recorded, no error, the rest of the batch still folds, one notice `history.peer-full`, no store acknowledgement afterwards.
- Who says "accepted": the hub, once it has stored the batch (`ApplyOutcome::Accepted`, `M/🏪️store/🔄️sync/🖥️native/🎭️actor/📨️actor-hub-frames-acks-and-delivery/🦀️.rs:155-156`). The replica's own `Ack` is read by nobody (`…/🎬️actor-construction-drive-and-commands/🦀️.rs:489`, `A/↩️supersede-undo-redo-and-backbone-pump/🦀️.rs:402`). So the hub now refuses a batch past `DbLimits.max_document_operations` (default 8,192) with `history.hub-full`; the sender's actor takes it back and says so.

Still open:

- The hub counts operations; a replica also counts the id of each of its own multi-operation edits, so a replica can be full before the hub is. It then keeps the peer's change out and says so, while the hub has told the sender "accepted".
- Peer changes kept out are durable where they came from (hub log, the sender's replica, a folder file), not in this replica; after a restart they are offered and refused again.
- The wgpu host does not show `history.hub-full` (it has no edit here); not traced.
- A TypeScript or third-party twin of the table.
- The walk over the history at each admission and history patch is linear (at most 8,192 entries).
- Whether the wgpu host shows the warning over an open dialog, and both notices on a device, was not seen.

## Principle and `history-room-open` (list, not compiled)

A refusal happens only where a new change is created; what was once accepted replays; a document opens and can be exported above a bound.

Closed by `🧾️edits/history-room-open`: a document above the 8,192 bound opens read-only (`history.read-only`, EN/DE) through all load paths; the folder actor writes received operations only up to the bound, counted over the file with the store's rule (`MutationDag::history_identities`; it cannot ask the running store: the channel is one-way and in a hub space the store's `Ack` does not reach the actor); group, config, draft, window-config and media refusals say `history.full`; the atomic ingest asks before it folds. Closed in this plan: the room check no longer sits in `admit_history_shape`, which replay of a peer's (also an already held) transition passes.

Stated, not changed:

- A peer's change that does not fit is accepted elsewhere and not shown here (inherent in the fixed table; H1 removes it). On a read-only replica an already held operation beyond the table that is delivered again is reported the same way.
- Accepting a quarantined conflict at the bound fails with a validation error, not `history.full`.
- Byte bounds on load are older and stay: an archive above `DOCUMENT_ARCHIVE_MAXIMUM_BYTES` and a composed member above `ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES` (256 KiB) are refused when opened, even if they grew to that size by accepted changes.
- `limit-refusal`: undo and redo are treated as new changes and are refused when they would grow a drawing past a limit (so a delete in an over-limit drawing cannot be undone); formats other than JSON are not written above a limit; a drawing above a shown limit opens without its canvas picture.
- Not run: whether the initialization replay's ledger accepts a skipped seed (`🏪️store/🏗️initialization/🔁️replay`), and a real open of more than 8,192 identities.

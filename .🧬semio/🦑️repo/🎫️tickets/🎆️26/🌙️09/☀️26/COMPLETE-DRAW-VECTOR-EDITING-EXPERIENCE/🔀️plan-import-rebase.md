# 🔀️ Plan: edits never cancel a running import

`P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`, `U` = `P/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs`, `E` = draw `✏️editor`. Read from source 2026-12-23; nothing run.

## Contract: released, version 2.1 (2026-12-23)

Version 2.1 clarifies one table row: "order among siblings" is not a change **unless the operation read it** (operand order). No type or signature differs from version 2. How writers are held or a batch is taken back, described under "Calls" and "Rounds", is not built yet (step C).

Later changes get a new version number and a list of what changed. `P` as below. Write your job's edits against this.

Changed since version 1:
1. `publication_source_changed` takes the verb.
2. `Emit.prepared` / `PublicationEmission.prepared`.
3. The hook gets the emission **read-only** and answers `Settled(PublicationResult)`: an ordered list of `Keep(index)` and `New(mutation)`, with optional new effects and selection. It may be called more than once.
4. The table of changes is the default; an app may be narrower per verb. "Style" is now "style the operation computed from". A source moved in the tree with the same effective transform, lock and visibility is not changed (version 1 said another parent is).
5. Draw's comparison is `E/🎮️commands/🎛️edit-selection/🧵️region-job/🛂️sources` (`🪡️path-operations.md`), owned by its author and used by draw-paths-tools.
6. A job may run its own publish function on `current` and answer with its whole output (preferred).
7. The revision is compared again at the commit; writers are held only as a last resort.

```rust
// P/📜️declaration/📨️emission/🦀️.rs, re-exported as semio_plugin::{…}
pub const PUBLICATION_SOURCES_MAXIMUM: usize = 4_096;
pub const PUBLICATION_COMPARE_ITEMS: usize = 65_536;
#[derive(Default)]                        // plus Clone, Debug, PartialEq, Eq, RetireOwned
pub enum PublicationDependency {
    #[default]
    Strict,                               // any change of the document: stale, as today (short commands)
    Nothing,                              // exports: publish whatever changed
    Additions,                            // imports: only new items
    Sources(Vec<String>),                 // ids of every item the result is computed from, replaces or changes
}
pub struct Emit<…> { …, pub depends: PublicationDependency, pub prepared: Option<DslValue> }   // both default: Strict, None
pub const PUBLICATION_PREPARED_BYTES: usize = 1_048_576;
pub const PUBLICATION_PREPARED_NODES: usize = 65_536;

/// Where a comparison of one source stands; `items` is what this call may still visit.
#[derive(Clone, Copy, Default)]
pub struct PublicationCompare { pub position: u64, pub items: usize }
/// The job's emission as it made it, the same at every call. Nothing in it can be changed.
pub struct PublicationEmission<'a, Mutation> {
    pub sources: &'a [String],
    pub changed: &'a [String],            // the sources for which publication_source_changed said so
    pub prepared: Option<&'a DslValue>,
    pub mutations: &'a [Mutation],
    pub effects: &'a [Effect],            // inline selection requests and notices included
    pub selection: &'a [InteractionWrite],
}
pub enum PublicationStep<Mutation> {
    Keep(usize),                          // the job's mutation at this index, moved, not copied
    New(Mutation),                        // one built by the hook
}
/// What this call publishes, in order. An index left out is skipped in this round only.
pub struct PublicationResult<Mutation> {
    pub mutations: Vec<PublicationStep<Mutation>>,
    pub effects: Option<Vec<Effect>>,            // None: the job's
    pub selection: Option<Vec<InteractionWrite>>, // None: the job's
}
impl<Mutation> PublicationResult<Mutation> { pub fn unchanged(count: usize) -> Self }
pub enum PublicationRebase<Mutation> { Settled(PublicationResult<Mutation>), Refused(Fault), Unhandled }   // a notice code: Refused(Fault::from("x.y.z"))

// ArtifactApp and ArtifactEditor (EditorApp forwards)
/// Whether one source differs; `None`: the items of this call are used up, call again with the same cursor.
fn publication_source_changed(_verb: &str, _base: &Self::Snapshot, _current: &Self::Snapshot, _id: &str, _cursor: &mut PublicationCompare) -> Option<bool> { Some(true) }
/// Settles the job's emission, prepared against `base`, with `current`. One turn per call; may be called again after a later edit.
fn rebase_publication(_verb: &str, _base: &Self::Snapshot, _current: &Self::Snapshot, _emission: PublicationEmission<'_, Self::Mutation>) -> PublicationRebase<Self::Mutation> { PublicationRebase::Unhandled }

// NaturalFileStream (BatchNaturalFileStream answers Additions)
fn dependency(&self) -> PublicationDependency { PublicationDependency::Strict }
```

**Framework rule**, when the document moved: `Strict` → stale. `Nothing` → publish. `Additions` → `rebase_publication`. `Sources` → `publication_source_changed` for each id, over as many turns as it takes, then `rebase_publication` with `changed`. `Settled` → publish on the current revision; `Refused(fault)` → nothing is published and the fault is the operation's; `Unhandled` → stale. More than 4096 sources: the job refuses at its start.

**`base`** is the one snapshot the job was started with: the `Arc<Snapshot>` of its request, which every turn of the job reads (`P/📜️declaration/👷️job/🧵️reserved-tool-job/🦀️.rs`, `pub snapshot: std::sync::Arc<A::Snapshot>`). A job never reads from two states; the publication gets a clone of that `Arc`, not a new read, and releases it through the same retirement lease as the request's.

**Cost of comparing.** Snapshots are **not** persistent: `PagedList` owns its pages (`🌱️value/📋️list/🦀️.rs:208` `root: Vec<Page<T>>`), `Clone` copies every item (`:985`), and equality walks both (`📦️paged/🦀️.rs:762` `self.iter().eq(other.iter())`). Nothing can be skipped: comparing a source costs its size, with all descendants. Hence the cursor: at most `PUBLICATION_COMPARE_ITEMS` (nodes plus path segments) per turn; an edit during a long comparison starts it again, and after 3 superseded rounds writers are held (see "Rounds and starvation"), so it finishes. Keeping `base` costs one more copy of the document from the first concurrent edit until the publication ends; the running job holds it anyway, so no digests.

**Calls.** The store may find at the commit that the document moved again; the batch is then taken back, the kept mutations return to their indices, built ones are dropped, and the hook is called again with the new `current`. Because it only reads, **every call sees the job's original**: a mutation skipped last time (an equal asset) is there to keep this time, a renamed id or moved parent is decided anew. The framework keeps no copy, and nothing is ever rewritten in place. Cost: `Keep` copies nothing; a `New` that differs from an original (another parent, a new id) clones that one item, so an import copies no asset unless the same id holds other bytes (then that asset once).

**`prepared`** is a value of the job that every call gets unchanged: what the hook needs and cannot read from the mutations (for example the owner index and id of each created layer). Local only: never persisted, never sent, released with the emission. At most `PUBLICATION_PREPARED_BYTES` and `PUBLICATION_PREPARED_NODES` (4,096 entries of an index and a 64-byte id are about 400 KiB and 12,000 nodes). A job that needs more refuses at completion with `interactive-job.prepared-too-large`; the framework refuses the same way and never cuts the value.

**Own publish function (preferred for jobs that compute with the document).** Run it on `current` and answer with everything it emits as `New`, plus its effects and selection: positions, ids and selection follow by themselves. One turn, so it assembles results the job already computed and recomputes no geometry.

**What counts as changed** (default; an app may be narrower per verb, never wider than what the job read):

| changed | not changed |
|---|---|
| deletion | name, order among siblings unless the operation read it (operand order), another parent with the same effective transform, lock and visibility |
| geometry and **style the operation computed from**, own or any descendant's (groups) | selection, hover, view |
| **effective** transform (own × all ancestors'), so moving a parent group counts exactly when it moves the source | an ancestor renamed, reordered or re-parented that leaves the effective transform, lock and visibility as they were |
| **effective** lock or visibility, own or inherited | any other item |

The left column is what the result was computed from or would overwrite; the right column does not enter it, and positions are recomputed from where the sources are now.

**A refusal is final.** The shell reruns only `completion?.fault?.fault.code === STALE_FAULT_CODE` (`program-dispatch/🟦️.ts:126,209,235`). A `Refused` fault carries the app's own code, so it is shown once (EN, DE from the app's `fault_notices`) and nothing reruns; the framework turns a refusal that uses `interactive-job.stale` into `plugin.internal`.

**All or nothing.** One result is one `admit_apply_batch_with_pages`, one edit: its deletes and creates commit together at one store step or not at all; a batch taken back has shown and sent nothing. Selection and effects apply after the commit and only then. Child-document edits of the same emission (`child_emits`) are separate publications and are not covered.

**Rounds and starvation:** after 3 superseded rounds other writers are held for one round (bounded by comparing and preparing, never by the job's computation), so publication always completes.

**Early end: left out.** It would compare sources at every edit of anyone, at the cost above, on the frame path, and a job names its sources only in its completing emission.

### Examples

```rust
// export
Emit { effects, depends: PublicationDependency::Nothing, ..Default::default() }

// import
Emit { artifact_mutations, interaction_writes, depends: PublicationDependency::Additions, ..Default::default() }
"importSvg" | "importPdf" | "importImage" => PublicationRebase::Settled(rebase_import(current, emission.mutations)),
// rebase_import: an asset equal to one in `current` is left out (this round); a layer whose parent is gone or closed is
// New(the same layer, parent None, index clamped); everything else is Keep(i)

// replacing operation (divide): a and b deleted, c, d, e created and selected
Emit {
    artifact_mutations: vec![delete(a), delete(b), create(parent, at, c), create(parent, at + 1, d), create(parent, at + 2, e)],
    interaction_writes: vec![InteractionWrite::replace(DRAWING_INTERACTION_DOMAIN, DRAWING_INTERACTION_GRANULARITY, [c, d, e])],
    depends: PublicationDependency::Sources(vec![a, b]),
    ..Default::default()
}
"divide" => {
    if !emission.changed.is_empty() {
        return PublicationRebase::Refused(Fault::from("drawing.publication.source-changed"));   // nothing deleted, nothing created, selection untouched
    }
    // preferred: the job's publish function on `current`, fed from emission.mutations and emission.prepared
    let published = divide::publish(current, emission.mutations, emission.prepared);             // positions and free ids come from `current`
    PublicationRebase::Settled(PublicationResult {
        mutations: published.mutations.into_iter().map(PublicationStep::New).collect(),         // two deletes and three creates, one edit
        effects: Some(published.effects),
        selection: Some(published.selection),
    })
    // without one: Keep the deletes, New(create at position_of(current, a)) with free ids, selection rebuilt from those ids
}
```
`drawing.publication.source-changed`: EN "A layer this action was changing was edited in the meantime, so nothing was applied. Run it again." DE "Eine Ebene, die diese Aktion ändern sollte, wurde inzwischen bearbeitet; es wurde nichts übernommen. Führe sie erneut aus."

## Step A (framework batch; no store change)

Not compiled, nothing run. After it: `depends` and `prepared` exist, job authors can compile against version 2, exports never go stale; `Additions` and `Sources` behave exactly like `Strict`, no hook is called, `prepared` is not yet checked against its limits.

**Verified by reading:** draw's exports are retained commands, so they do not pass the reserved preparation or mount checks (`🏷️reserved:105`, `🎟️producers:156`), which only reserved routes (natural file, media, clipboard copy) do. A `Nothing` emission reaches no store step. The configuration admission check (`⌨️typed-command/🦀️.rs:482`, before a command is mounted) is not changed: an edit in that one short window still refuses; whether an export passes it was not traced. Ephemeral publications keep their own generation check. Clipboard **copy** of the editor stays `Strict` (not asked).

**Exhaustive `Emit` uses:** 729 `Emit { .. }` sites in `.rs` files (brace-matched scan of the whole tree) contain no struct literal without `..`; two destructurings list every field and are R8 and R9/R10 below.

### R1. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📨️emission/🦀️.rs` (matches: 1)
Note: exhaustive `Emit { .. }` literals without `..Default::default()` must add both fields; search them when applying (not searched).
Find:
```rust
    pub tasks: Vec<AsyncTask<Mutation, ConfigMutation, DraftMutation>>,
}
```
Replace:
```rust
    pub tasks: Vec<AsyncTask<Mutation, ConfigMutation, DraftMutation>>,
    /// 🔗️ What these mutations depend on; decides what a newer revision does to them.
    pub depends: PublicationDependency,
    /// 🔒️ A read-only value of the job for its publication hook; local, never persisted or sent.
    pub prepared: Option<semio_framework_value::DslValue>,
}
```

### R2. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📨️emission/🦀️.rs` (matches: 1)
Find:
```rust
            tasks: Vec::new(),
        }
```
Replace:
```rust
            tasks: Vec::new(),
            depends: PublicationDependency::Strict,
            prepared: None,
        }
```

### R3. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📨️emission/🦀️.rs` (matches: 1)
Note: also export these names from `P/🦀️.rs` beside `FileActionSpec`; whether `semio_framework::Fault` is the path this crate uses was not checked.
Find:
```rust
/// 🔁️ One extension capability call plus the app command its RESULT is dispatched into
```
Replace:
```rust
/// 🔗️ What a job's mutations depend on.
#[derive(Clone, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum PublicationDependency {
    #[default]
    Strict,
    /// 📤️ Published whatever changed meanwhile; only for emissions without mutations.
    Nothing,
    /// ➕️ Only new items. Behaves as `Strict` until the publication can settle it.
    Additions,
    /// 🔎️ The ids of the items read, replaced or changed. Behaves as `Strict` until the publication can settle it.
    Sources(Vec<String>),
}
pub const PUBLICATION_SOURCES_MAXIMUM: usize = 4_096;
pub const PUBLICATION_COMPARE_ITEMS: usize = 65_536;
pub const PUBLICATION_PREPARED_BYTES: usize = 1_048_576;
pub const PUBLICATION_PREPARED_NODES: usize = 65_536;
/// 🧭️ Where a comparison of one source stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PublicationCompare {
    pub position: u64,
    pub items: usize,
}
/// 📥️ The job's emission as it made it.
pub struct PublicationEmission<'a, Mutation> {
    pub sources: &'a [String],
    pub changed: &'a [String],
    pub prepared: Option<&'a semio_framework_value::DslValue>,
    pub mutations: &'a [Mutation],
    pub effects: &'a [Effect],
    pub selection: &'a [InteractionWrite],
}
/// 🧱️ One mutation of a result: the job's, by index, or a new one.
pub enum PublicationStep<Mutation> {
    Keep(usize),
    New(Mutation),
}
/// 📤️ What one settling round publishes.
pub struct PublicationResult<Mutation> {
    pub mutations: Vec<PublicationStep<Mutation>>,
    pub effects: Option<Vec<Effect>>,
    pub selection: Option<Vec<InteractionWrite>>,
}
impl<Mutation> PublicationResult<Mutation> {
    pub fn unchanged(count: usize) -> Self {
        Self { mutations: (0..count).map(PublicationStep::Keep).collect(), effects: None, selection: None }
    }
}
/// ⚖️ The answer of the publication hook.
pub enum PublicationRebase<Mutation> {
    Settled(PublicationResult<Mutation>),
    Refused(semio_framework::Fault),
    Unhandled,
}

/// 🔁️ One extension capability call plus the app command its RESULT is dispatched into
```

### R4. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs` (matches: 1)
Note: **after draw-paths-tools**; the docstring above the anchor stays with `operation_progress_scope`: insert above that docstring.
Find:
```rust
    fn operation_progress_scope() -> UiDirtyScope {
```
Replace:
```rust
    /// 🔎️ Not called yet: the publication cannot settle an emission.
    fn publication_source_changed(_verb: &str, _base: &Self::Snapshot, _current: &Self::Snapshot, _id: &str, _cursor: &mut semio_plugin_decl_emission::PublicationCompare) -> Option<bool> {
        Some(true)
    }
    /// 🔀️ Not called yet: the publication cannot settle an emission.
    fn rebase_publication(_verb: &str, _base: &Self::Snapshot, _current: &Self::Snapshot, _emission: semio_plugin_decl_emission::PublicationEmission<'_, Self::Mutation>) -> semio_plugin_decl_emission::PublicationRebase<Self::Mutation> {
        semio_plugin_decl_emission::PublicationRebase::Unhandled
    }
    fn operation_progress_scope() -> UiDirtyScope {
```

### R5. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs` (matches: 1)
Note: **after draw-paths-tools**; the docstring above the anchor stays with `operation_progress_scope`: insert above that docstring.
Find:
```rust
    fn operation_progress_scope() -> UiDirtyScope {
```
Replace:
```rust
    /// 🔎️ Not called yet: the publication cannot settle an emission.
    fn publication_source_changed(_verb: &str, _base: &Self::Snapshot, _current: &Self::Snapshot, _id: &str, _cursor: &mut semio_plugin_decl_emission::PublicationCompare) -> Option<bool> {
        Some(true)
    }
    /// 🔀️ Not called yet: the publication cannot settle an emission.
    fn rebase_publication(_verb: &str, _base: &Self::Snapshot, _current: &Self::Snapshot, _emission: semio_plugin_decl_emission::PublicationEmission<'_, Self::Mutation>) -> semio_plugin_decl_emission::PublicationRebase<Self::Mutation> {
        semio_plugin_decl_emission::PublicationRebase::Unhandled
    }
    fn operation_progress_scope() -> UiDirtyScope {
```

### R6. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs` (matches: 1)
Note: **after draw-paths-tools**; the docstring above the anchor stays with `operation_progress_scope`: insert above that docstring.
Find:
```rust
    fn operation_progress_scope() -> UiDirtyScope {
```
Replace:
```rust
    /// 🔎️ Not called yet: the publication cannot settle an emission.
    fn publication_source_changed(verb: &str, base: &Self::Snapshot, current: &Self::Snapshot, id: &str, cursor: &mut semio_plugin_decl_emission::PublicationCompare) -> Option<bool> {
        E::publication_source_changed(verb, base, current, id, cursor)
    }
    /// 🔀️ Not called yet: the publication cannot settle an emission.
    fn rebase_publication(verb: &str, base: &Self::Snapshot, current: &Self::Snapshot, emission: semio_plugin_decl_emission::PublicationEmission<'_, Self::Mutation>) -> semio_plugin_decl_emission::PublicationRebase<Self::Mutation> {
        E::rebase_publication(verb, base, current, emission)
    }
    fn operation_progress_scope() -> UiDirtyScope {
```

### R7. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` (matches: 1)
Find:
```rust
    InteractionWrite,

```
Replace:
```rust
    InteractionWrite,
    PublicationCompare,
    PublicationDependency,
    PublicationEmission,
    PublicationRebase,
    PublicationResult,
    PublicationStep,
    PUBLICATION_COMPARE_ITEMS,
    PUBLICATION_PREPARED_BYTES,
    PUBLICATION_PREPARED_NODES,
    PUBLICATION_SOURCES_MAXIMUM,

```

### R8. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📨️dispatch/📥️staging/📤️emit/🦀️.rs` (matches: 1)
Note: if the function rebuilds an `Emit` from these names, carry `depends` and `prepared` over (not checked).
Find:
```rust
ephemeral_writes, tasks } = emit;
```
Replace:
```rust
ephemeral_writes, tasks, depends: _, prepared: _ } = emit;
```

### R9. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🪟️mounted/♻️frontier/🦀️.rs` (matches: 1)
Find:
```rust
        ui_scope, child_emits, owned_child_emits, child_preparations, interaction_writes, ephemeral_writes, tasks,
    } = emit;
```
Replace:
```rust
        ui_scope, child_emits, owned_child_emits, child_preparations, interaction_writes, ephemeral_writes, tasks,
        depends, prepared,
    } = emit;
```

### R10. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🪟️mounted/♻️frontier/🦀️.rs` (matches: 1)
Note: `Emit` is also retired field by field somewhere if `RetireOwned` is not derived for it: the derive covers the new fields, a hand written retirement would not (none found by this destructuring search).
Find:
```rust
    artifact_mutation_pages.is_none() && transaction.is_none()

```
Replace:
```rust
    artifact_mutation_pages.is_none() && transaction.is_none() && prepared.is_none()
        && !matches!(depends, semio_plugin_decl_emission::PublicationDependency::Sources(sources) if sources.capacity() != 0)

```

### R11. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs` (matches: 1)
Note: `mounted.publication` is popped from, never taken, so the answer is the same on every turn. A `Nothing` emission has no mutations, so no store step runs and the store's own revision checks do not apply (`U:511` admits only mutations).
Find:
```rust
        if !typed_operation_document_is_fresh(&mounted.operation, mounted.canonical_revision, live_revision, live_generation) || stale_window_config {
```
Replace:
```rust
        let independent = match mounted.publication.as_ref() {
            Some(ArtifactToolCompletionValue::Download(Ok(_), _)) => true,
            Some(ArtifactToolCompletionValue::Emit(Ok(emit), _)) if emit.depends == semio_plugin_decl_emission::PublicationDependency::Nothing => {
                if emit.has_artifact_mutations() || !emit.config_mutations.is_empty() || !emit.draft_mutations.is_empty() || !emit.window_config_mutations.is_empty() || !emit.child_emits.is_empty() || !emit.owned_child_emits.is_empty() || !emit.child_preparations.is_empty() {
                    return Err(plugin_sdk_fault("an emission that depends on nothing carries mutations").into());
                }
                true
            }
            _ => false,
        };
        if !independent && (!typed_operation_document_is_fresh(&mounted.operation, mounted.canonical_revision, live_revision, live_generation) || stale_window_config) {
```

### R12. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/📥️staging/🖼️render/🦀️.rs` (matches: 1)
Note: media export reads the snapshot it retained at its start and writes nothing; `stores` may become unused here.
Find:
```rust
                let live_revision_bytes = stores.store.content_revision();
                let live_revision = semio_framework_job::RevisionId(u64::from_be_bytes(live_revision_bytes[..8].try_into().expect("revision lane width")));
                let live_generation = semio_framework_job::Generation(stores.store.generation());
                if !matches!(semio_framework_job::validate_commit(&active.operation, live_revision, live_generation), semio_framework_job::CommitValidation::Accepted) {
                    return self.finish_media_poll(operation_id, active, ArtifactMediaExportPoll::Failed("media export completed against a stale revision or generation".into()));
                }

```
Replace:
```rust

```

### R13. `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` (matches: 1)
Note: the clipboard export; file downloads need nothing (`Download` counts as `Nothing`).
Find:
```rust
  emit.effects.push(semio_plugin::Effect::ClipboardWrite { fragment });
```
Replace:
```rust
  emit.effects.push(semio_plugin::Effect::ClipboardWrite { fragment });
  emit.depends = semio_plugin::PublicationDependency::Nothing;
```

### Tests (step A)

| test | expect |
|---|---|
| start an export, apply a remote edit before it publishes | completes once; bytes equal those of the snapshot at its start; no rerun |
| the same with the person's own edit, and with undo | the same |
| clipboard export with a remote edit | one `ClipboardWrite`, content of the start snapshot |
| media export with an edit before the poll | succeeds with the start snapshot |
| an emission with `Nothing` and one artifact mutation; one with a config mutation | internal fault, nothing published |
| `Additions` and `Sources` with a concurrent edit | refused as stale and rerun, as `Strict` |
| `Strict` with a concurrent edit | unchanged |

### One order for the framework batch

1. `📢️plan-export-notices.md` steps 1 to 3 (serializer, download type, queue).
2. This step A: R1 to R3 (emission), R7 (export names), R4 to R6 (traits, **after draw-paths-tools**), R8 to R10 (destructurings).
3. `📚️plan-batch-files.md` edits in their numbered order, without its `depends:` line in the natural-file `Emit` if step A is not in yet (it is by now).
4. `📢️plan-export-notices.md` step 4 (the `Download` arm of the publication unit), then R11 (the freshness condition, same file, other place).
5. `📢️plan-export-notices.md` steps 5 to 9; R12 (media export poll); R13 (draw's clipboard export).

The batch plan declares the trait method `dependency()` for file streams; with step A its `Additions` behaves as `Strict`.

## DRAFT (step C, contract version 3): after the review

Job authors keep version 2. Checked by reading only.

| # | finding | checked | consequence |
|---|---|---|---|
| 1 | ingest during seed reservations panics | **holds**: `🔗️causal/🦀️.rs:404-408` asserts; `📤️message:71` reserves over turns; `bundle:659` clones. Window: from `stage.seed_owner` set in `Publishing` until the seeds are committed, or aborted by the close | exists today; step B. No settling design may ingest in that window |
| 2 | take-back leaks reservations | **holds**: my plan listed too little; `prepare_apply_batch_close` (`📑️delegating…:227`) unwinds them step by step | a take-back is several turns with writers waiting |
| 3 | receivers get one edit per mutation | **partly wrong**: a batch of more than one mutation does carry a shared ref (`📬️store-owners-batch-fold-and-history/🦀️.rs:95`: `grouped = transaction.is_none() && admitted_items > 1` → `TransactionRef::edit_group`), and `document_backbone_batches` keeps one ref in one batch. **Holds** that the receiver builds one `Edit` per envelope (`📒️ledger/🦀️.rs:539`); receiver-side atomic apply and one-step undo by that ref were not found | step B (atomic group at every participant) |
| 4 | rule checked against what arrived, not the hub's order | **holds** by design: replay does not rerun a hook | state it: version 3 settles against the arrived state; a condition carried by the edit would be needed for more |
| 5 | error after the first commit write | holds as read (`bundle` around `:439-443`, `📬️commit` before the generation is raised) | step B; `Superseded` only before the first write |
| 6 | selection and effects leave before the commit | **holds**: `U:158` moves inline verbs out before `U:173` | a hook would not see them; one "commit pending" flag, set before `:158`, gates the later lanes |
| 7 | streamed transaction not all or nothing | holds by reading `bundle` append path | refuse a non-`Strict` emission with a transaction |
| 8 | starvation, hold owner, release, writers | holds; my text released too little and counted no restarts | one owner; release at commit, fault or end of close, never at the acknowledgement |
| 9 | commit empties redo | holds (`replace_redo_edit_ids_retained(store, Vec::new())`) | as every new edit; say so in the own-undo case |
| 10 | clock set back; applied-count error | holds as read | step B; under a hold the first cannot happen from ingest |

### Take back, or a short hold for every round

| | take back and settle again | hold from settling to commit |
|---|---|---|
| remote and own edits | visible at once | wait in their queues |
| store change | phase, advance result, per-item reclaim over `prepare_apply_batch_close`, every match on the phases | one flag read by the writers |
| findings 1, 2, 5 | each must be solved for the take-back path | 1 and 10 cannot happen in the window; 2 and 5 do not arise |
| rounds, starvation | rounds, then a hold anyway | one round |
| hold bound (turns) | the same, in round 4 | settle `ceil(source items / 65,536) + 1`, admission 1, store at most about `20 m + 15` for `m` mutations (one step per turn at worst; `store_unit_run` does several when funded). Never on a job's work |

Recommendation for version 3: **hold for every round.** The take-back ends in a hold under steady edits anyway, and its multi-turn close needs writers to wait too; the extra store machinery buys visibility only in the first rounds. Cost to state openly: a large import (`m` near 4,000) can hold for many turns; the estimate is read from the phases, not measured, and must be measured before deciding. Open for the hold: where `ingest_operations` messages wait (no queue exists; queued in memory they are lost on a crash, and closing must apply them first), and writers that call `store.dispatch` directly.

### State slot per publication, and a hook over several turns

The wish: an empty typed slot, filled by `publication_source_changed`, read in `rebase_publication`, dropped with the publication, counted in memory, discarded when `current` changes; `rebase_publication` with a cursor over several turns.
- For: imports (`Additions`) have no comparison phase, so the hook must be able to fill the slot itself, above all with an id index of `current`; `rebase_import` and `position_of` then look layers up through that index (owned by agent a048ca7313a2124d7) instead of walking the tree, and large emissions settle in bounded turns.
- Against: an associated type on two traits and on the mounted operation; its retirement must be funded and can be large (an index of 10,000 layers); a resumable hook needs the hold (with take-back, each edit would throw the work away); the read-only emission then has to stay alive over turns.
- Shape to decide: `type PublicationState: Default + RetireOwned`; `publication_source_changed(…, state, cursor)`; `rebase_publication(…, emission, state, cursor) -> Option<PublicationRebase>` with `None` for "call again".

## DRAFT (step C): settling edits

Failures first: **the settling step in the publication unit is not written as code**, and the store take-back it needs does not exist (above). Until both exist, nothing below changes behaviour. None of it is compiled. The counted edits are the declaration layer, the same-turn commit and the two early windows. Files changed: the emission module, the three trait files (**after draw-paths-tools**), the publication unit, the reserved preparation and mount, the notice tables.

**Publication unit, to write** (`U`, before the line `if !typed_operation_document_is_fresh(...)` `:173`), state on the mounted operation: `base: Option<Arc<Snapshot>>` (the request's), `compare: (usize, PublicationCompare)`, `changed: Vec<String>`, `submitted` (the step list, to restore indices after a take-back), `rounds: u8`, `held: bool`.
1. `depends == Strict`, or the document did not move: as today.
2. `Nothing`: adopt the live revision and generation (as `:274-276` do).
3. Otherwise `current = self.stores.store.snapshot_owner()` (an `Arc`, no copy: `📜️history-view/🦀️.rs:345` uses the same call; no history cache is needed). For `Sources`, call `A::publication_source_changed` with `items = PUBLICATION_COMPARE_ITEMS` until it answers, one source after the other, returning while items are used up; restart if the revision moved meanwhile.
4. Call `A::rebase_publication`; `Refused` → `return Err(fault.into())` (as `:429` does for a viewer), with `interactive-job.stale` replaced by `plugin.internal`; `Unhandled` → `cancel_stale_publication`; `Settled` → build the submitted list by moving `Keep` items out of the emission, adopt the revision, admit.
5. On `Superseded`: reclaim, put kept items back at their indices, drop built ones, `rounds += 1`; at 3 set the hold.
6. `:173` is skipped for a pending artifact batch with `depends != Strict`.

**Paged publications** (original picker of `importImage`: `admit_original_media_batch_with_pages`, `U` about `:503`) carry `artifact_mutation_pages` and no `artifact_mutations`: the hook cannot see them and these edits do **not** cover them. Its picker authority also pins the revision (`U:672`, `:710` "the picker authority changed"). `importImage`'s owner has to publish plain mutations, or keep it strict.

**With `📢️plan-export-notices.md`, step 4** (it edits the `Download` arm of the same unit): different places; apply that one first, then this step. A download is not an `Emit`, so it has no `depends`; `U:173` must treat `ArtifactToolCompletionValue::Download` as `Nothing`.

**Shell:** `STALE_RETRY_LIMIT` stays for `Strict` commands (short ones: nudges chain by rerunning). No job with another dependency ever raises `interactive-job.stale`, so no long job restarts silently. No shell code changes.

### C7. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs` (matches: 1)
Note: commit in the turn of the admission; check the unit's turn accounting allows one re-entry.
Find:
```rust
                        mounted.pending_artifact_publication=Some(PendingArtifactStorePublication::Artifact(publication));
                    }else{
```
Replace:
```rust
                        mounted.pending_artifact_publication=Some(PendingArtifactStorePublication::Artifact(publication));
                        return self.publish_mounted_typed_operation_unit(mounted,retained,cx);
                    }else{
```

### C8. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🏷️reserved/🦀️.rs` (matches: 1)
Note: first early window: an edit before the document is bound just moves the bound revision; `validate` then takes `&mut self` (all call sites use `get_mut`/`as_mut`: check). After `bind_cache` the revision is the job's `base` and stays.
Find:
```rust
if !self.matches(cx)||self.revision!=revision{return Err(
```
Replace:
```rust
if !self.matches(cx)||(self.revision!=revision&&self.cache_roots.is_none()){self.revision=revision;}if !self.matches(cx){return Err(
```

### C9. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📨️dispatch/📥️staging/🎟️producers/🦀️.rs` (matches: 1)
Note: second early window: the document may move; publication settles it. The mounted operation must then carry the preparation's bound revision as `canonical_revision`, not the live one: that assignment (where the reserved mount is admitted) was not located.
Find:
```rust
if mounted.canonical_revision!=self.stores.store.content_revision_now()||mounted.artifact_generation!=self.stores.store.generation_now()||mounted.config_generation!=self.stores.config_store.generation_now()
```
Replace:
```rust
if mounted.config_generation!=self.stores.config_store.generation_now()
```

### C10. `🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs` (matches: 1)
Note: raise the array length by 2 (the batch plan raises it too); add the same rows to the TypeScript table and the notice fixture.
Find:
```rust
    ("interactive-job.stale",
```
Replace:
```rust
    ("interactive-job.source-changed", "Something this action was changing was edited in the meantime, so nothing was applied. Run it again.", "Etwas, das diese Aktion ändern sollte, wurde inzwischen bearbeitet; es wurde nichts übernommen. Führe sie erneut aus."),
    ("interactive-job.prepared-too-large", "This action is too large to be applied at once. Choose fewer items.", "Diese Aktion ist zu groß, um auf einmal übernommen zu werden. Wähle weniger Elemente."),
    ("interactive-job.stale",
```



## DRAFT (step C): the window between settling and commit

**Is anything visible before the commit?** No. The batch prepares into its own `stage` (`🏪️store/⚙️engine/🧳️bundle/🦀️.rs`, phases `Preparing` → `PreparingCursor` → `PreflightingCommit` → `Publishing`); the document changes only in `Publishing` (`replace_current_retained(store, post)?;`, `bump(store)?;`, then `publication.published = true;`). Every earlier step starts with `if store.cursor.generation != publication.expected_generation || store.cursor.content_revision != publication.expected_revision {` (`:189`).

**Can the store take it back?** Not today: that line sets `fault`, phase `Fault`, `begin_close()`, which retires the staged and unstaged mutations; `cancel_apply_batch` (`…/📒️store-log-operations/🦀️.rs:219`) does the same. What has to change (not written; the store's owner):
- `ArtifactStoreOneItemPublicationPhase::Superseded` and `ArtifactStoreOneItemAdvance::Superseded`, returned at `:189` instead of the fault (every phase reaching it is before the commit);
- `reclaim_apply_batch_item(&mut self, publication, grant) -> Result<Option<Mutation>, ValueError>`: one mutation per funded step, first those in `stage.edit.forwards`, then those left in `publication.source`, in submitted order, then closes the empty owner. Released: inverse rows, post root, snapshot reads, the actor capture (the plugin takes a new one). Assumed: `forwards` are the submitted values, unchanged; not verified, and not for paged (original media) sources.
- `U:173` must not cancel while such a batch is pending: skip it when `pending_artifact_publication` is an artifact batch and `depends != Strict`; the store's own comparison decides.

**Turns between settling and commit.** Today one turn for admission (`U:511` returns), then as many as the grant needs; `store_unit_run` (`U:22-36`) already runs store steps one after another while funded. Per mutation census, begin, prepare, fold; then cursor, digest, diagnostics, publish: about `4m + 5` steps for `m` mutations (read from the phases, not measured). Shrink: let admission fall through to `store_unit_run` in the same turn (drop the `return Ok(());` after `pending_artifact_publication = Some(..)`). A small emission then settles, prepares and commits in one turn, in which nothing else runs.

**Progress under steady edits.** Rounds 1-3 run unheld; a superseded round costs its preparation and settling again, nothing of the job. Without a hold, edits arriving faster than one preparation would supersede every round, so round 4 holds: the plugin queues remote envelopes (`ingest_operations`, `P/🧵️instance/🔌️plugin-app-impl/🦀️.rs:1127`) and applies them in order after the commit, skips the backbone pump (`:1176`) so messages stay in its queue, and other publications of the instance wait (`note_publication_wait`). Nothing is refused or lost; queued remote edits return no merge report at that call (assumed harmless, not verified). Cancel clears the hold in the same turn. Longest hold: comparing (source items / 65,536 turns: one for a 65,536-item source) plus `4m + 5` store steps; unmeasured. Local input: a tool preview that streams an edit publishes through the same path and waits too; whether the canvas has a preview of its own was not checked.

## Whole copies of the document (for shared pages)

`ST` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`. Read, not measured.

| where | line text | when | copies |
|---|---|---|---|
| `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🔺️diff/🦀️.rs:120` `apply_diff_cold`, called at `ST/📬️paged-one-item/❄️cold-apply/🦀️.rs:238` (draw's preparation, `E/💾️store-preparation`) | `let mut unpublished = base.clone();` | every mutation of every publication | one full copy per mutation, one after another; at most 3 alive (live, previous staged, new) |
| `ST/⚙️engine/🧱️store-components/📥️lifted/🏪️store/📬️store-owners-batch-fold-and-history/🦀️.rs:416` `replay_mutations` | `ScratchOwner::new(pre_snapshot.clone(), …)` | replay | 1 |
| `ST/⚙️engine/🎞️live/📥️lifted/🏪️store/🎞️event-sourced-history-reprojection/🦀️.rs:344,405` prefix ring | `length.isqrt().clamp(PREFIX_SNAPSHOT_RING_FLOOR, PREFIX_SNAPSHOT_RING_CAPACITY)` (8 to 16, `ST/🔁️replay/…:308,311`) | kept for undo and replay | **8 to 16 retained snapshots** |
| running job (request `snapshot: Arc<…>`), publication `base`, history cache (`snapshot_owner()`, `📜️history-view/🦀️.rs` about `:345`) | `Arc` clone | | no copy by itself; a job's `Arc` is a second document from the first edit until it ends |

No `Arc::make_mut` is applied to a document snapshot (the one hit, `📜️history-view/🦀️.rs:215`, is on the history view). The `dag.clone()` candidates (`🧳️bundle/🦀️.rs:659`, `🧩️atomic-ingest.rs:87`) copy the causal graph, not the document.

**Size of one copy.** Sizes are computed from the field types (`🧬️schema/🦀️.rs`: `DrawingLayerBase` id, name, blend mode as `PagedUtf8` of 72 bytes, transform 48, attributes about 440; `PathSegment` 56; `PagedList` header 64, `🌱️value/📋️list/🦀️.rs:75` `PAGE_BYTES = 4096`), not with `size_of`; expect ±30 %. A path layer: node about 1.1 KB (the enum is as large as its largest variant), three strings with their pages about 0.5 KB, segments 20 → 1.1 to 4 KB (whether a short leaf reserves a full page was not checked), 200 → 11 to 12 KB.

| layers | 20 segments each | 200 segments each |
|---|---|---|
| 1,000 | 3 to 6 MB | 13 to 14 MB |
| 10,000 | 27 to 56 MB | 128 to 139 MB |

Image assets add their bytes to every copy. With the ring, 1,000 layers of 200 segments are about 100 to 220 MB retained. Draw's store preparation refuses more than `DRAWING_BOUNDED_WORK_ITEMS = 4_096` layers plus assets (`E/💾️store-preparation/🦀️.rs`), so 10,000 layers cannot be edited today.

## General table against `🛂️sources` (`🪡️path-operations.md`)

Real differences, to be decided by its author and draw-paths-tools:
1. **Transforms:** it compares the list of own and ancestor transforms, not the effective one. A move into another group with the same effective transform (other depth, or translations that cancel) is refused; the table settles it.
2. **Hidden or locked:** it refuses whenever a source is hidden or locked in the current document, also if it already was at the start (a hidden operand or group member of a Boolean then always refuses once the document moved); the table refuses only a change.
3. **Group member order:** `members` is a list, so reordering refuses; the table ignores order. Where the order shows in the result (operands), theirs is right and the table's "order among siblings" must be read as "unless the operation read it".
4. **Answers per reason** (`Changed`, `Gone`, `Locked`, per id): the contract's hook gets only `changed`; a job that wants the reason asks in the hook.

Everything else agrees (style only as read, name, opacity, blend and fill colour ignored, deletion, undo back to the read values, document order).

**Does the cursor bound hold for it? No.** `answer(started, current, ids, reads)` does all sources in one call; `read()` clones each node (`other.clone()`, all path segments) twice; `find(started, id)` walks the whole tree for every id (4,096 sources × 10,000 layers). It needs: `source_changed(started, current, id, reads, cursor) -> Option<bool>` for one source; comparison by reference, segment by segment from `cursor.position`, at most `cursor.items` per call (no `read()` clone); one id → index path table built once per call for the start and the current document.

## What is checked today

The whole document: `P/🧵️instance/📄️docs/📥️staging/🧵️instance-root/🦀️.rs:156` `canonical_revision == live_revision && matches!(semio_framework_job::validate_commit(...))`, and `validate_commit` (`🧵️job/🕰️clock-identity-and-budget/🦀️.rs:136`) `op.base_revision == live_revision && op.generation == live_generation`; every verb but undo, redo and three history verbs is `Strict` (`:150`). Run at publication (`U:173`), at the reserved preparation (`🏷️reserved/🦀️.rs:105`) and mount (`🎟️producers/🦀️.rs:156`), and at every store step (`🧳️bundle/🦀️.rs:189`). It applies to emissions without mutations too, so exports are cancelled by any edit. The window config is compared only if the job writes it, so panning and zooming cancel nothing. Retained commands are rerun by the shell up to 8 times (`program-dispatch/🟦️.ts:126,149`), then "The document changed while this action was being applied — try again."; natural-file actions have no rerun.

## `E/🔀️rebase` (new, mounted by `🧾️edits/publication-path.json`, W.1 to W.3; no list of this plan mounts it)

When `CreateLayers` comes: `rebase_import`, `repoint_creates` and `rename_taken_ids` have to read it too, together with `📥️import-pdf/➕️additions`.

`E/🔀️rebase/🦀️.rs`: `rebase_publication` (one `match` on the verb), `source_changed`, `rebase_import`, `position_of`, `repoint_creates(mutations, parent, target, at)`, `rename_taken_ids(current, mutations)`. Shared: other authors add only their arms. Fixtures `🧫️fixtures/🔣️.json` and `🧪️tests/🔬️unit/🦀️.rs` cover `rebase_import` (with the asset that disappears between rounds) and the renaming; the two helpers for moved parents have no case yet. No TypeScript twin and no third-party check (none fits). Not compiled; assumed: `assets.get` takes the asset id as given, `DrawingImageAsset` has `PartialEq` and its wire names are `mimeType`, `data`, `width`, `height`. Mount in the crate that has the mutations (`E/🚪️io-commands`), and forward it from `E/🖥️play-app`.
The other rows of the table below are for the job owners.

## Other long jobs

| job | declares |
|---|---|
| `importPdf`, `importSvg`, `importImage` without pages | `Additions` |
| outline stroke, offset, flatten boolean, erase, simplify, text to outlines | `Sources`, via `🛂️sources` |
| exports | `Nothing` |
| canvas trace | per pointer command today; one retained job first |
| media export poll | `📄️docs/📥️staging/🖼️render/🦀️.rs:341` checks the revision on its own route; not covered |

## Fixtures still to run through `U`

| case | change between start and publication | expect |
|---|---|---|
| edit-elsewhere | rename a layer outside the target | published unchanged, one edit |
| edit-inside-target | another layer added into the target group, list now longer or shorter | published into the group, index clamped |
| target-deleted | target group removed | layers at the root, index ≤ root length |
| target-locked | target group locked | root |
| asset-same-bytes | asset id already added with equal bytes | no `ImportImageAsset`, layers reference it |
| asset-other-bytes | same id, different bytes | new id, layers repointed |
| permission-lost | actor becomes viewer | refused `read-only`, nothing published |
| own-undo | user undoes an earlier edit | published |
| two-imports | a second import published first | both present, ids distinct |
| equal-asset-then-deleted | round 1: the asset is there with equal bytes; before the commit it is removed | round 1 leaves `ImportImageAsset` out, round 2 keeps it; the layers resolve |

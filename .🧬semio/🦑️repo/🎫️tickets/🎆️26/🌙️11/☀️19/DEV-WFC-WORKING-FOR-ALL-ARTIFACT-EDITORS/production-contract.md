# WFC production contract

One child session per artifact kind; the coordinator owns the engine, the component build, serving and the browser acceptance.

| Session | Artifact folder (under `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/`) | Slot unit | Domain id |
| --- | --- | --- | --- |
| wfc-bitmap | `🖼️bitmap` | output pixel | `cell` |
| wfc-grid2d | `🔲️grid2d` | cell x,y | `cell` |
| wfc-wfc2d | `◻️2d` | graph slot | existing slot domain |
| wfc-grid3d | `🧱️grid3d` | cell x,y,z | `cell` |
| wfc-wfc3d | `🧊️3d` | graph slot | existing slot domain |

## What exists

- The fill tool runs `WfcJob` in bounded steps, publishes a tick per batch of visible changes and has framework pause, resume, step and abort.
- Pins (one tile per slot) and `initial_domains` in the engine. No artifact feeds `initial_domains` yet.
- wfc2d and wfc3d highlight the framework slot selection in the graph window. bitmap, grid2d and grid3d only have the artifact tree domain. No artifact has an inspector.

## Required behaviour, every artifact

1. **Watch it collapse.** While a run is live or paused, each open slot shows its number of remaining candidates (and a preview of them where there is room), the active slot, the propagation wave, contradictions and undone choices. Never by colour alone.
2. **Interrupt it.** Pause, resume, single step and cancel answer within one frame. Cancel leaves document and last committed solve untouched.
3. **Collapse by hand.** Select one or many slots, then:
   - *fully*: choose one tile (`pin`);
   - *partially*: keep a subset of tiles (`restrict`), new document content beside pins;
   - *collapse selected*: run the solver for the selected slots only, the rest stays open but consistent;
   - *release*: drop pins and restrictions of the selection;
   - *keep*: turn the shown assignment (partial or complete) into pins, for the selection or for everything. bitmap already has this as `pin-preview`/`pin-solution`.
4. **One selection.** All windows, the tree and the inspector use the same framework-owned interaction domain (`InteractionState`). Selecting anywhere highlights everywhere. No selection in config or document. Click, additive click and marquee where the surface supports it, plus keyboard.
5. **Inspector.** A Details panel tab (`FRAMEWORK_PANEL_TAB_INSPECTION_ID`; pattern: `📋️forms/…/📌️panels/🔍️inspection`). For slots: identity, state (open, pinned, restricted, masked, collapsed, contradiction), remaining candidates with media and weight, entropy, neighbours, and the actions of point 3. For several slots: the shared values and batch actions. For tiles, rules and edges: their editable fields. Without selection: problem and run summary.
6. **Handcrafted surface.** 2D artifacts are designed for 2D, 3D artifacts for 3D (occlusion, inner cells reachable through layers or slicing, ghosted candidates). Do not port one design to the other.
7. English and German for every text, no default language. Keyboard reachable, readable labels.
8. Event-sourced: every document change is a mutation with inverse, diff and codecs in every representation the artifact already has (Rust, TypeScript, JSON schema, GraphQL, protobuf, text, SQLite). One batch action is one undo step.

## Shared command names

`restrict-cells`, `release-cells`, `pin-cells`, `keep-preview`, `collapse-selected` (graph artifacts: `-slots`). Each needs a declaration, a `TOOL_JOB_IDS` row, a publication contract and a dispatch arm; `check-tool-declarations.py` in this folder checks the match. Fault notice codes need three segments or more and never start with `mutation.` or `app.command.`; `validate-notices.ts` checks them.

## Engine API (coordinator delivers in `⚙️engine`)

- `WfcJob::with_scope(self, scope: Option<Vec<NodeId>>) -> Self`: observes only these nodes, then completes. `Some(vec![])` only propagates, which gives the consistent candidates for the inspector without collapsing anything.
- `WfcJob::partial_assignment(&self) -> Vec<Option<u32>>`: the committed result of a scoped run.
- `WfcJob::domain_counts(&self) -> &[u32]`, `WfcJob::domain(&self, NodeId) -> Option<&PatternSet>`, `WfcJob::entropy(&self, NodeId) -> Option<f64>`.
- `WfcJob::activity(&self) -> WfcActivity<'_>`: `active: Option<NodeId>`, `wave: &[NodeId]`, `contradiction: Option<NodeId>`, `backtrack: &[NodeId]`, without cloning.
- Restrictions go in through the existing `initial_domains`.

Until it lands, build everything else and code against these signatures.

## Working rules

- One shared checkout: no worktree, no git command that changes anything. Edit only your artifact folder. Need a change in the engine, hub or framework: message the coordinator, or fix it if it is small and clearly broken, and say so.
- `repo` for all commands, always with `SEMIO_OFFLOAD=never`. This Mac has 16 GB: one cargo command at a time per session, only for your artifact's workspace (`wfc-rust-tests.sh` shows the call). Do not build the component and do not start a playground; the coordinator does both.
- A build failure in a file you did not touch may be another machine's change still arriving. Check its modification time and retry before you change it. Never revert someone else's file.
- Test first: a language-agnostic fixture per feature, checked by Rust and TypeScript, and validated against a third-party or independent oracle.
- Concise code, no comments inside definitions, docstrings start with an emoji, paths under 256 characters.
- Notes go to `<artifact>-production.md` in this ticket folder. Do not open, close or reopen tickets or goals.
- Use Haiku 5.5 agents for read-only exploration if that helps.

## Done, per session

The behaviour above is implemented, `cargo test` for the artifact workspace and its TypeScript tests pass, and the notes list every file touched, what was run with its result, and what is still open.

## Keyboard scheme (all five editors)

The graph view uses plain Enter (open node) and Delete (remove node), so the shared commands use Shift.

| Keys | Command | Editors |
| --- | --- | --- |
| Shift+Enter | collapse selected | all |
| Shift+K | keep preview | all |
| Shift+U | release | all |
| Mod+A | select all | all |
| Shift+P, Shift+N, Shift+C | pin, select neighbours, select connected | wfc2d, wfc3d |
| Arrows, Shift+Arrows | move, extend the selection | bitmap, grid2d, grid3d |
| Alt+Up, Alt+Down | move along z | grid3d |
| 1 to 9 | pin that candidate | bitmap, grid2d, grid3d |
| Delete, Backspace | release | bitmap, grid2d, grid3d |
| Shift+M | toggle mask | grid2d |

3D rectangle selection: Shift+drag or Ctrl/Cmd+drag. A plain drag orbits unless Select or Lasso is armed.

## Large documents (added 2026-12-22, 21:52)

Basis: `engine-production.md`, section on the lifetime budgets.

1. **A tick costs what changed, not the size of the grid.** A fill or collapse tick updates the cells the engine reports as changed (`drain_changed`) and keeps the rest. It never rebuilds the whole cell list. The full list is built once at the start, on resume and on restart.
2. **A solve that stops early keeps its result.** When a job ends for any reason other than cancel or a contradiction, the decided cells from `partial_assignment()` stay as a preview that the user can keep.
3. **Every stop has a text.** Each refusal of the interactive tool and of the headless inference job has a named code with an English and a German message that says what happened and what to do next. No raw code and no empty message reaches the user.
4. **Budgets follow the document.** Fuel and stock of a headless site are derived from cells times patterns of the document, with a margin, up to the documented maximum size. No fixed constant that a permitted document can exceed.
5. **Each has a language-agnostic case and an oracle:** a tick on a large grid touches only the changed cells; a job that runs out of budget keeps its partial result; every code has both texts.

### Parts: one format for ticks and for the finished result (all five editors)

A full list (start, resume, restart, the finished result) can be larger than one tick or one action message. It is sent in parts. Reference: `wfc3d-large-documents.patch` (`Wfc3dFillTickPayload::into_parts`, `Wfc3dFillJoin`, fixture `🧩️parts.json`, oracle `🧪️tests/🧩️parts/🟦️.ts`).

- **Members.** `part` (from 0) and `parts` (total, 2 or more). Both absent or 0 means the message is whole. Every part repeats all scalar members (`sourceRevision`, `run`, `revision`, `done`, `contradiction`, ...) and carries the next run of the list entries.
- **Split.** A message whose list entries are at most 65,536 bytes (`TOOL_RUN_TICK_BYTES_MAX / 4`) stays whole. Otherwise entries fill parts in a fixed order up to that size; one larger entry is a part of its own. The cost of an entry is the bytes of its JSON strings plus a small fixed overhead (wfc3d: assignment key+value+2, count key+12, list item+1, trace slot+tile+48). A packed cell code list splits into equal runs of cells.
- **Join.** Part 0 starts over. Part k is added only if it has the same `run`, `revision`, `sourceRevision` and `parts` as the held ones and follows part k-1. Anything else drops everything held. The message is applied once, as one step, when the last part arrived; nothing of an incomplete message is visible.
- **Cancel and close.** The job sends one tick part per step and dispatches the result messages only after the last tick part was published, so cancel stores nothing. Held parts are released with the app instance.
- **Result.** One `commit-fill` action per part, each with its own request id. The route must be admitted whatever the document size, and its declared output bytes must cover the whole stored result (the framework caps them at 32 MiB, `ARTIFACT_SEGMENTED_DOWNLOAD_TOTAL_BYTES`).
- **Progress.** The run publishes the counters `part` ("List part" / "Listenteil") and `parts` ("List parts" / "Listenteile").
- **Stop early.** A search that runs out of backtracks or attempts settles the run as `Complete` with a danger step and sends the decided cells through the same path. It must not end as a fault: the tool run driver answers a `Fault` publication with an error and never settles the run (`⏯️tool-run/🧵️instance/🎟️job-admission-and-finalize-turn/🦀️.rs`, the `JobOutcomeView::Fault` arm).

### Packed result: preferred when the whole result fits in one message

When the schema caps the document so that the finished result always fits one message (at most 65,536 bytes), do not split it. Pack it: `{sourceRevision, contradiction, cells}`, where `cells` is base64 of one little-endian `u16` pattern index per cell of that revision in row-major order (`0xFFFF` = open or masked, empty when nothing is assigned). No ids travel, so the size does not depend on them; the schema must cap the patterns below `0xFFFF`. A result for another revision is refused with `wfc-job-superseded`. Reference: grid2d `Grid2dCachedSolve::pack`/`unpack` (128×128 is under 44 KB). Parts remain for documents where the result does not fit.

**3D slot documents (wfc3d, and wfc2d alike).** The same form with one `u16` tile index per slot in the slot order of that revision replaces the parts of the finished result (65,536 slots are 174,764 characters); parts then remain for ticks only. Reference: `wfc3d-keep-solution.patch`, which also keeps a solution as one mutation `set-slot-pins {layout, pins}`.

### Engine refusal codes (final names, engine session)

A code reaches an editor as the fault detail of a job, or as the `Err` string of `WfcRestore::new`. A `HeadlessFailure` carries a runner message instead: pass it to `semio_s_plugin_wfc_engine::job::headless_refusal(message)`, which returns one of the three `wfc-solve-*` codes.

| code | English | German |
|---|---|---|
| `wfc-unsatisfiable` | No solution fits these rules. Relax a rule or remove a pin, then solve again. | Keine Lösung erfüllt diese Regeln. Eine Regel lockern oder eine angeheftete Zelle lösen und erneut starten. |
| `wfc-backtrack-budget-exhausted` | The search gave up after too many backtracks. Raise the backtrack limit or relax the rules. | Die Suche wurde nach zu vielen Rücksprüngen abgebrochen. Rücksprunggrenze erhöhen oder Regeln lockern. |
| `wfc-attempts-exhausted` | Every attempt ran into a contradiction. Allow more attempts or relax the rules. | Jeder Versuch endete in einem Widerspruch. Mehr Versuche erlauben oder Regeln lockern. |
| `wfc-commit-too-large` | The grid is too large for one result. Reduce its size to at most 262,144 cells. | Das Raster ist zu groß für ein Ergebnis. Auf höchstens 262.144 Zellen verkleinern. |
| `wfc-memory-exhausted` | There is not enough memory to finish. Close other work or reduce the grid. | Der Speicher reicht zum Abschließen nicht aus. Andere Arbeiten schließen oder das Raster verkleinern. |
| `wfc-job-superseded` | The document changed while solving. Solve again. | Das Dokument wurde während des Lösens geändert. Erneut lösen. |
| `wfc-internal-error` | The solver stopped because of an internal error. Solve again. | Der Löser wurde durch einen internen Fehler beendet. Erneut lösen. |
| `wfc-checkpoint-state-absent` | No saved state exists for this solve, because it was too large to save. Start the solve again. | Für diesen Lösevorgang gibt es keinen gespeicherten Zustand, weil er zum Speichern zu groß war. Den Lösevorgang neu starten. |
| `wfc-checkpoint-input-mismatch` | The saved state belongs to another document or rule set. Start the solve again. | Der gespeicherte Zustand gehört zu einem anderen Dokument oder Regelsatz. Den Lösevorgang neu starten. |
| `wfc-checkpoint-pins-mismatch` | The pinned cells changed since the state was saved. Start the solve again. | Die angehefteten Zellen wurden seit dem Speichern geändert. Den Lösevorgang neu starten. |
| `wfc-checkpoint-restrictions-mismatch` | The cell restrictions changed since the state was saved. Start the solve again. | Die Zelleinschränkungen wurden seit dem Speichern geändert. Den Lösevorgang neu starten. |
| `wfc-checkpoint-scope-mismatch` | The selection changed since the state was saved. Start the solve again. | Die Auswahl wurde seit dem Speichern geändert. Den Lösevorgang neu starten. |
| `wfc-checkpoint-damaged` | The saved state is damaged. Start the solve again. | Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten. |
| `wfc-checkpoint-version-mismatch` | The saved state is from another version of the solver. Start the solve again. | Der gespeicherte Zustand stammt von einer anderen Version des Lösers. Den Lösevorgang neu starten. |
| `wfc-checkpoint-admission-exceeded`, `-truncated`, `-trailing-bytes`, `-header-missing`, `-header-size-mismatch`, `-terminal-invalid`, `-terminal-incomplete`, `-attempt-out-of-range`, `-capacity`, `-overflow`, `-domain-invalid`, `-trail-out-of-range`, `-decision-out-of-range`, `-observation-out-of-range`, `-scope-invalid`, `-restore-consumed` (each with the prefix `wfc-checkpoint`) | The saved state is damaged. Start the solve again. | Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten. |
| `wfc-solve-budget-exhausted` | The solve used up its work budget. The decided cells are kept. Solve the open cells again or reduce the grid. | Der Lösevorgang hat sein Arbeitsbudget aufgebraucht. Die entschiedenen Zellen bleiben erhalten. Die offenen Zellen erneut lösen oder das Raster verkleinern. |
| `wfc-solve-deadline-exceeded` | The solve ran out of time. The decided cells are kept. Solve the open cells again or reduce the grid. | Die Zeit für den Lösevorgang ist abgelaufen. Die entschiedenen Zellen bleiben erhalten. Die offenen Zellen erneut lösen oder das Raster verkleinern. |
| `wfc-solve-host-refused` | The solver could not start. Close other work and solve again. | Der Löser konnte nicht starten. Andere Arbeiten schließen und erneut lösen. |

The interactive tool's stock refusal is the framework's `plugin.original-stock-exhausted`, which already has both texts.

### Engine support for the editors

```rust
impl<T: Topology + Clone> WfcJob<T> {
    pub fn drain_changed(&mut self, into: &mut Vec<NodeId>);
}
pub fn headless_refusal(message: &str) -> &'static str;
```

Both are in `semio_s_plugin_wfc_engine::job`.

- `drain_changed` appends every node whose domain was set, narrowed or restored (backtracking, restart) since the last call. Each node appears once per drain, without a cap, in the order of its first change. It costs the number of reported nodes, not the grid size. It works with `advance_one` and with `step`. A node may be back at its earlier domain.
- Read each reported node with `domain(node)` or `domain_counts()[node.index()]`.
- While the domains initialize, every node is reported once, over as many drains as initialization takes.
- A scoped job reports every changed node, inside and outside its scope, because propagation narrows neighbours outside it and their candidates must stay current on screen. Only nodes in the scope are decided by the run; the editor draws changed nodes outside it as narrowed, never as part of the run.
- A job restored from a checkpoint reports only later changes. Build the full list once at the start, on resume and on restart of the job.
- `changed_domains` no longer exists, neither in `WfcPreview` nor in the engine state. No artifact folder reads it. `activity()` (active slot, wave, contradiction, backtrack path) stays for highlighting; its lists are capped at 256, so never drive ticks from them.
- A solve whose state is larger than the checkpoint limit keeps running, publishes no checkpoint and completes with an EMPTY commit state. Do not store an empty state as a resume point.
- A commit holds up to 262,144 cells. An editor's own output byte limit must allow for that.

## Replace content

The shared form of loading an example, for all five editors. Reference implementation: wfc3d, leaf `🧬️schema/🧬️mutations/🔁️replace-content` (in the tree, not compiled yet; patch `wfc3d-replace-content.patch`, generator `wfc3d-replace-content-build.py`).

**Name.** Mutation `replace-content`, variant `ReplaceContent`, emoji 🔁️, semantics `{verb: "replace", entity: "content", kind: "replace-content", record: "ReplaceContent"}`, label "Replace document content" / "Dokumentinhalt ersetzen", `target()` empty, history target none, `sync_bounded`. wfc3d binary tag 24, proto field 25; every artifact takes its own next free tag.

**Wire form.** Payload `{content}`; `content` is every field of the snapshot except `schema`, all of them always present (the solver too, also when it is the default). The content type (wfc3d: `Wfc3dContent`, with `of(document)` and `is_held_by(document)`) derives `ToValue, FromValue, RetireOwned, CanonicalJsonTree, RetainedClone, NativeReceive, Default`. Externally tagged JSON `{"ReplaceContent": {"content": {...}}}`. Text and binary op forms carry `content` as one DSL value, the pattern of the tile-media field (`WireContent` beside `WireMedia`).

**Diff.** Refused whole with `mutation.invariant` when the content breaks a document invariant (the artifact's own create rules: ids unique and ascending where the list is sorted, references resolve, sizes and weights positive, solver valid). `mutation.no-op` when the document already holds it. Otherwise every held row removed, every carried row inserted, scalars set where they differ.

**Inverse.** One `ReplaceContent` carrying what the document held; empty when it already held the content.

**Editor.** `setActiveExample` emits exactly `[replace_content(content)]`, or nothing. One operation, 2 declared rows, one undo step, for any current document.

**Limits** (read from the framework, not run).
- Forward operation: 258,048 bytes (`sync.edit-too-large`). It is the example's content, so bundled examples are far below it.
- The inverse never travels and is not checked against that limit.
- The whole edit (operation plus inverse as canonical JSON) may not exceed 16 MiB (`CANONICAL_EDIT_MAXIMUM_BYTES`). Replacing a document whose content is larger than that is refused before anything changes. wfc3d: 65,536 slots fit; 65,536 slots together with some 100,000 or more edges do not. grid3d at 262,144 cells with full per-cell lists does not.

**What the other editors have today (read, not run).** The row ceiling is 65,536 per edit, and it counts the rows a mutation declares (`x-semio-inverse-rows`), not the rows it produces.
- **grid2d** (`example_load_mutations`): same fault. Each current tile costs 1,026 declared rows (`delete-tile` is `bounded: 1025`), a resize another 1,026, each masked cell 2. So 64 current tiles, or 32 with all 16,384 cells masked, are refused. Change: add `replace-content`, emit it alone, delete `example_load_mutations`.
- **grid3d** (same function name): same fault; 64 current tiles, or some 32,000 masked or restricted cells, are refused. Same change.
- **wfc2d**: `Effect::LoadDocument`, no row limit, not undoable. Same change.
- **bitmap**: over an authored document it emits a bounded list of bulk operations (`transition_operations`), one undo step, well below the row ceiling: nothing must change for the limit. Only over the pristine `BitmapSnapshot::default()` it uses `Effect::LoadDocument`, so that one switch has no undo; its stated reason is that nothing authored is lost. To follow the shared form, `replace-content` replaces both paths.

## 📌️ Pins and restrictions, one rule for all five editors (23 December, 12:35)

- A pin never changes or removes a restriction. Releasing the pin brings the restriction back into effect unchanged.
- A tile (bitmap: color) that the cell's or slot's restriction excludes cannot be pinned. The edit is refused as a whole, the
  document stays as it is, and the notice names what to do in English and German: change or lift the restriction first.
- This holds for every way to pin: choosing a candidate by click or by digit key, pin commands, several cells at once, keep
  preview, content replacement. A solve never yields an excluded tile, so keep preview cannot be refused for that reason.
- With several cells or slots selected, one excluded target refuses the whole edit and the notice says how many are affected.
- Candidate lists show excluded tiles as unavailable, not as normal choices.
- Lifting a restriction is always an own, visible edit with its own undo step.

grid2d is the example (`wfc.grid2d.…` notice, `pin-cell`, `assign-cells`). Quietly lifting or dropping a restriction, as wfc2d
(`✋️manual-collapse`), wfc3d (`🧺️batch-commands`), bitmap (`✋️hand`) and grid3d (`🎯️cell-selection`) did, is a fault.

## 👥️ Undo and merging with several users, final rule (23 December, 20:15; replaces the version of 20:10)

Facts (`close-and-history.md`): undo and redo never apply inverses. They mark the edit as reverted and replay the log without it.
The same replay happens when offline edits are merged. An operation sees only the document, so it cannot tell a replay from a new
edit. An operation that fails with `Fatal` has no effect at all; its edit stays in the history and works again after redo.

1. **Strict in the command.** Everything a user can correct is checked before the edit is written: an excluded tile, a masked cell, a
   limit. One invalid target refuses the whole command, with a notice in English and German that gives the number affected.
2. **Tolerant in the mutation.** `diff` applies every target that is still possible, skips the others, and emits one `Warning` that
   names the count (and the first few targets). Stale targets are never `Fatal`: cell cut off or masked, slot, tile, color or edge
   gone, tile excluded by a restriction. `Fatal` only for an invalid payload. If nothing can be
   applied, the operation is a no-op with the same `Warning`.
   A single-target operation whose target is gone is a no-op with a `Warning` (`mutation.partial`), even if nothing else is applied.
3. **Only its own targets.** An operation names only the cells or slots it changes, never the whole list.
4. **By id where it fits.** Operations of a selection name slots by id. Positions with a digest of the whole layout are only for edits
   too large for that (keep solution, select all on very large documents). If such an edit no longer fits the layout, it is refused as
   a whole with a notice that says what to do (solve or select again).
5. **Never silent.** A pin or restriction that an operation releases as a consequence is named (`mutation.cascade`).
6. **Inverses** restore exactly what the operation changed, with restrictions before pins. They are used for receipts and size limits.
7. **Same result everywhere.** The decision depends on document and payload alone.

Tests per editor, mutation level: a packed operation with one stale target among many applies the rest and warns with the number, for
each kind of stale target; the same operation without stale targets behaves as before; the command refuses the same case strictly.
Two users: B's edit below and above A's reverted step, delivered before and after the undo, undo and redo.

### Packed pin and restriction operations: one form (wfc3d implemented 23 December; wfc2d to match)

- `set-slot-pins { slots: [id], tiles: [id], pins, layout }` and `set-slot-restrictions { slots: [id], tiles: [id], tileSets, restrictions, layout }`. `pins`: one u16 per named slot, an index into `tiles` or `0xFFFF` to unpin. `tileSets`: every set as its length followed by its indices into `tiles`; `restrictions`: one set index per named slot.
- By id: `layout` is `""`, `slots` names the changed slots. Used while the names (each id's bytes plus 7) total at most 196,608 bytes, three quarters of one sync message (258,048 bytes).
- By position, only above that: `slots` is `[]`, `layout` is the digest, one word per slot of the document; `0xFFFE` (pins) or `0xFFFF` (restrictions) leaves a slot. A changed layout: nothing applied, `Warning` `mutation.partial`, text says to solve or select again.
- Outcome codes have a fixed level (`outcome_code_level`): a skipped target is `Warning` **`mutation.partial`**, whether some or all were skipped, single-slot operations included. `mutation.target-missing` is fixed at `Error` and `mutation.invariant` at `Fatal`; neither may be used as a `Warning` or with another level.
- A released pin: `Info` `mutation.cascade`, naming count and first slots. `restrict-slot` and `set-slot-restrictions` release it themselves, so the command writes no separate unpin; their inverses hold the pin too (`x-semio-inverse-rows: {bounded: 2}`), restrictions applied before pins.

Scope for now (23 December, 20:35): the rule is mandatory for pins, restrictions, masks, release and keep, in every form, because
collapsing by hand is what several people do at the same time. Adding must not collide either: an insert position is a hint, the
order is settled the same way on every replica. All other kinds ("target is gone" as `Error`) behave like every other artifact in the
repository; their right place is the store (blocker g1-m20-620), the list per editor is in `close-and-history.md`.
Known limit in bitmap: colors are addressed by index, so an edit merged after a palette change can hit another color.

## ⏯️ A new request while a solve is running or paused (24 December)

One rule for all five editors; a request is never dropped silently.

1. There is one fill run per document view. Solve, Collapse Selected and the fill tools of the run panel and the toolbar all address that run; none starts a second one beside it, from whichever window they are used.
2. **Collapse Selected** while a run is live or paused: the run takes the new selection, keeps every slot that is shown as decided, and goes on. Slots outside the selection that are not decided stay open.
3. **Solve** while a run is paused: it goes on where it stands. If the run was limited to a selection, it widens to all slots and keeps what is shown as decided.
4. If the kept slots cannot be completed, the run ends with the usual contradiction message, which names keeping the shown slots as the possible reason and offers a new solve.
5. A changed document or setting restarts the run on the new document; a paused run stays paused.
6. While a cancelled run is still closing, a request is answered with a notice in the person's language (closing, try again in a moment).
7. What is shown is what counts: window, inspector, Keep, export and the kept slots of rule 2 and 3 read the same state.
8. **Finalize** stops the run and keeps what is shown: everything decided stays as the result (window, inspector "Partly solved · n/m", Keep, export), undecided slots stay open, no document edit, no notice. **Abort** is the one that discards. A new run replaces the kept result.

How an editor does rule 8 without a framework change (bitmap is the example):
- One predicate says whether a run is shown: not `Aborting`, and either not terminal or `Finalized`.
- Window, inspector, Keep and export read the run's payload or folds through that predicate; a finalized run that decided everything has already committed its result and is read from the transient.
- The job must not drop its folds when it closes: Finalize and Abort close it the same way, only the view state tells them apart. Binding the next run drops the older ones.
- What a finalized run keeps lives in the run's own entry: it is gone after Dismiss, a new start or a reload. A durable form would need a framework hook that hands the decided state over at Finalize.

### The run panel, toolbar and chords from another window (24 December, web shell)

- How it was: `toolRunStart` carried the focused window (keyboard chord) or none (panel button, then the focused window), and the guest admits a read-only run per tool and window, so a second run could start. Pause, resume, step and abort name the run (`runId`, else the primary run) and always reached it.
- Now (`🛠️ShellHelpers/⏯️tool-run-window`, applied in the input funnel to every `toolRunStart`, also the editors' own effects): the target is the window of the program's last start of that tool while it is open; else the dispatching window if it is of the first open kind in `run.windows`; else the first open instance of that kind; no declared kind open, or a mutating run: unchanged.
- A `toolRunStart` of the editor's own effects goes through the same rule (`⚡️host-effects`); a window of the first declared kind that the program names itself is taken as it is.
- An editor declares `ToolRunDefinition.windows` with the run's home window kind first. All five do; no Rust change.
- Not covered: the window that holds a live run is closed and another one is open (the new start opens a second run); the wgpu shell; grid3d's second tool `collapse_selected` is its own lane beside `fill`.

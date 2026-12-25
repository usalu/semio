# Edits while a large import runs (2026-12-24, read only, nothing built or run)

**l2 (l2n) has the problem. l3 has it too for every queued command; only l3 undo and selection act at once.**
This contradicts `brush-path-and-interruptions-2026-12-24.md` ("a short stroke publishes before the import"): the stroke never mounts. raster-colour asked.

Paths are under `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`.
`MI` = `🧵️instance/`; `LW` = `MI🧾️typed-operations/📥️staging/📬️publication/🖱️inline-interaction-and-latest-wins/🦀️.rs`.

## Cause
1. The file import (picker, drop, clipboard) is the typed command `importPngFile`.
2. No raster factory overrides `latest_wins_target` (default `None`, `📜️declaration/👷️job/🧾️bounded-proof-and-factory-registry/🦀️.rs:64`), so every raster command is "ordinary", the import mounts with `ordinary_serial` (`MI📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs:231`).
3. While an `ordinary_serial` operation is in `Worker` or `Publishing`, the next ordinary command stays at the head of `latest_wins_order` (l2 `LW:47`, `LW:131`; l3 `MI👷️jobs/📥️staging/⏳️operation-progress/🦀️.rs:145-147`, `LW:128`).
4. Only the head is taken (`LW:66`), so everything behind it waits too. Round-robin only serves mounted operations.

## Per path, while the import runs
| action | route | l2 | l3 |
|---|---|---|---|
| brush stroke (and its stream ticks) | typed queue | waits for the whole import; live preview still draws | waits |
| menu command, `selectLayerAbove/Below`, zoom, add layer | typed queue | waits | waits |
| layer pick in the Layers panel (`interactionSelect`) | reserved, answered in its turn (`MI🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs:96`) | at once | at once |
| undo | reserved route, not queued (`…/🚦️actions/🦀️.rs:370`) | runs, but takes back the previous history edit, not the waiting stroke; the moved revision then discards the import (`MI…/📬️typed-operation-unit/🦀️.rs:173-179`); the stroke applies afterwards | at once: cancels the newest queued or running command (`…/🧊️reserved-routes/🦀️.rs:104`, `♻️cancellation/↩️undo-target/🦀️.rs:13`) |
| stroke commit | typed queue, then mount | starts after the import settled | same |
| retained operation already mounted | round-robin | shares turns | shares turns |

l3 marks `importPngFile` `.rebasable()` (`…/🎞️reserved-import/📂️file/🦀️.rs:38,68`), but rebasing only ever helps against a collaborator: the gate keeps the user's own edits from publishing first. l3's import also waits for tile storage while `Worker`, which lengthens the block.

The `image:in` media lane (`import_media`) is not gated (`ordinary_serial: false`), but the UI import does not use it.

## No patch: design for l3
Exempting rebasable operations from the gate alone would let the stroke through and break undo (point 3) and keeps two imports blocking strokes (point 2). The pieces belong together, and they touch queue ownership, close ladders and the undo schema.

### 1. Preparation does not hold edits
`ordinary_typed_operation_unsettled` ignores operations whose contract `rebases()` (`🎯️action-bus/🦀️.rs:288`). `latest_wins_runnable` uses the same predicate and follows.

### 2. One large preparation at a time, in its own queue
A second FIFO `preparation_order` beside `latest_wins_order`. `⌨️typed-command/🦀️.rs:91` pushes into it when the admitted contract rebases. Its head mounts only while no rebasing operation is in `Worker|Publishing`; a waiting one stays there and never sits in front of an edit. `advance_latest_wins_command_one` alternates between the two heads. Same birth, close-ladder and close-terminal treatment as `latest_wins_order` (`🧱️components/🦀️.rs:238,257,312,364,433`, `📥️staging/🔒️close-ladder`, `🔒️close-terminal`), and `has_runnable`, `waiting_commands`, cancellation see both.

### 3. Undo takes back the last thing the user did
Today `undo_cancels` looks only at unfinished commands. After the stroke landed and retired, the pending import is the "newest" one and undo would cancel it instead of the stroke.
- History entries of own document edits carry the operation id (issue order).
- `undo_cancels(candidates, newest_applied_own_operation)` cancels the newest unemitted candidate only if its id is greater than that; else undo takes the last edit. Extend the fixture of `↩️undo-target` first.
- **Product decision:** once the import landed after a later stroke, history is `[stroke, import]`. Recommended: undo takes the import (the last visible change; the log stays append-only). The alternative (issue order) needs selective undo of an earlier edit.

### 4. Publication window
`rebasable` requires `pending_artifact_publication.is_none()` (`📬️typed-operation-unit/🦀️.rs:173`). Once the import started publishing, an edit that publishes in between would make it stale. Rule: while a rebasing operation holds a pending store publication, other document publications wait (bounded by its publication turns). Verify whether the store already enforces this; law it either way.

### 5. Effects of landing late
- The import's emit selects the new layer (`…/📂️file/🦀️.rs`, `interaction_writes`). Drop that write if the user picked a layer or edited after the import was issued.
- `admit_rebased_publication` must refuse when the document was replaced (example switch, load) rather than edited.
- Order within one layer is unchanged: edits stay FIFO among themselves, the import only creates layers.

## Law (write first)
Fixture, language-agnostic: `issue import(large); run k turns; issue stroke(layer A); issue stroke(layer A); issue undo` with `k` in both `Worker` (decode, tile storage) and `Publishing`.
1. Stroke 1 is in history within `2 × (its turns with no import) + 8` turns, the import still unfinished. Fails today.
2. The undo answers within the same kind of bound and takes back stroke 2; stroke 1 stays; the import still lands.
3. Stroke order on layer A equals issue order.
4. Undo after both strokes landed and retired, import pending: takes stroke 2, the import is not cancelled.
5. Two imports then a stroke: at most one decode mounted, the stroke meets bound 1.
6. Edit issued while the import publishes: both land, no `interactive-job.stale`.

For l2n (frozen) the honest release note: during an import, strokes and menu commands take effect only after it finishes, and undo discards the import while taking back the edit before it.

## Implemented in l3 (same day, not compiled, not run; rustfmt parses every edited file)
Sections above marked "No patch" are superseded by this.
- A second queue was not needed: `next_latest_wins_command` passes over a preparation that waits for the one in front; queue ownership and close ladders are unchanged.
- `⏳️operation-progress`: `edit_unsettled`, `ordinary_typed_operation_unsettled(preparation)`, `preparation_publishing`, `next_latest_wins_command`, `newest_own_applied_edit`.
- Undo order without new struct fields: `♻️cancellation/↩️undo-target` notes the newest own edit when a preparation's turn comes (`mark_preparation`), and `outrun` keeps undo from cancelling it while a later edit stands.
- A preparation publishes only while no edit is under way (`📬️typed-operation-unit`); edits wait while it publishes; an undo/redo commit waits too (`🧊️reserved-routes`).
- `rebases()` on the pending command (`🎮️command/📥️admission`).
- Laws: fixture cases in `↩️undo-target`; raster `⏳️edits-during-import` (7 cases, included from `🧪️tests/🥣️documents`).

## Left open
1. Nothing is built or run.
2. `an_undo_during_an_import_keeps_the_photo` (`🔁️import-rebase`) expects `(1, 0)`: undo takes the edit before the running import. That contradicts the decision and l3's existing cancel-newest undo; it was not changed. Its owner has to restate it (undo cancels the import: one layer fewer imported, the added layer stays).
3. A JSON import is rebasable by contract but `admit_rebased_publication` refuses it, so a stroke during it now discards it as stale (`a_json_import_stays_strict_when_the_document_moves` expects this). The pixels of a JSON import should either rebase or hold edits (raster: give the JSON form a `strict()` admission, the framework then holds edits for it).
4. The import still selects its new layer when it lands, even after the user picked another one.
5. `admit_rebased_publication` refusing a replaced document (example switch, load) is raster's and unchecked.
6. Under strokes queued back to back the import publishes only at the first pause.
7. A collaborator edit, or the publication of a reserved clipboard edit, during the import's publication window can still make it stale.

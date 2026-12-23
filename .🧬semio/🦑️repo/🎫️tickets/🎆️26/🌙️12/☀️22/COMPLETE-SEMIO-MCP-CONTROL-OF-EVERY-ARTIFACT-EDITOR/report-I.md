# Owner I: LoadDocument option B (keep the previous archive)

## Outcome
Not implemented. No source file changed. Option B with persistence needs about 35 to 40 production files (limit given: about 15), so the work stopped before editing. Nothing was compiled or run. Loading still discards earlier checkpoints.

## Why it is not small
1. **The log drops what it does not know.** `print_document_spr` (store `🚪️io/📝️text/📦️document-spr-pack-and-history-composition`) rebuilds `HistoryLog` from the envelope, and the retained decoder (`📡️spr/📜️history/🛬️decode/🗂️file`) skips unknown non-critical records. A kept archive survives save and reopen only as a real record that the envelope holds.
2. **The closest existing optional record spans about 30 production files.** The viewer record (`REC_VIEWER`, `viewer_checkpoint`) is in:
   - spr (8): `📜️history/🦀️.rs`, `🧬️schema`, `⚙️codec/📝️text-grammar`, `⚙️codec/🔀️transition-and-conflict-payloads`, `🔁️fold`, `🛬️decode/🗂️file`, `🛬️decode/🗂️file/🌱️staged`, `🔌️io`
   - store (about 20): envelope, ledger, codec factory and owned-schema decoder, read and retirement, document creation, hydration pack scan, spr print and parse, composition open, engine store operations, plugin-host backbone document
3. **The load path carries no members.** `Effect::LoadDocument` is `{ pack, spr }` only (kernel, WIT `LoadDocumentEffect`, wit bridge, host imports, TypeScript). Undo through that effect would restore a composed document without its children. Restoring the full archive needs the effect (or an in-guest load) to carry an archive.
4. **A load and an open look the same to the guest.** Both arrive as `LoadDocumentArchive`. The only place that knows a load replaces the current document is `InstanceStores::stamp_load_document_identity` (plugin `🧵️instance/🏪️stores/📥️staging/🧵️instance-root`), so capture belongs there and must write into the new `.spr`. That again requires item 1.
5. **Undo has several routes.** After the replacement the new store has no applied edit, so `can_undo` (history dispatch), the history view, the reserved `FrameworkUndoJob`, reserved command routes, member action dispatch and the time-travel undo target must each learn "undo returns the previous load" (about 6 files).

## Rejected smaller variants
- Kept archive in plugin memory only: lost on reopen, against the requirement.
- A `previous` field on `DocumentArchivePack`: changes the channel wire in Rust and TypeScript, about 40 struct literals, and documents saved as a `.pack` + `.spr` pair lose it.
- A reserved member entry in the archive: member admission validates entries against the parent's child slots.

## Proposed order for an owner with compile turns
1. spr: an optional critical record holding the compressed previous archive (`encode_document_archive_bytes`, then the deflate already used by `.spr`), schema and fixture first, all decoders.
2. store: envelope field, retirement, print and parse, hydration. Bounded by `DOCUMENT_ARCHIVE_MAXIMUM_BYTES` (16 MiB); refuse above it with an EN and DE message. Nesting is inherent: the previous `.spr` holds its own record.
3. plugin: capture at the identity stamp; give the effect the whole archive; undo and redo routes (the restored document keeps the undone load as its redo record).
4. MCP: `history_get` shows the kept load as an entry and `canUndo`; `history_apply` undo and redo follow from the guest verb.

Each step changes retained-ownership code, so each needs a build before the next.

## Implementation (staged, `staged-load-history/`, see `steps.md`)

Correction: the estimate above (35–40 files, a new envelope field) was too high. The load record is a new history transition (`load`, tag 7), so no envelope or `HistoryLog` change was needed; 51 files are staged, many of them tests and fixtures.

Semantics:
- The record holds the replaced document as raw DEFLATE of its archive, the applied head and the edit count. Undo is due when the head matches; redo when head and edit count match. A kept document carries its own record, so loads nest.
- New loads stay an ordinary `(pack, spr)` pair. Only a restore publishes a carrier: `LoadDocument { pack: encoded archive, spr: empty }`.
- Above 16 MiB compressed, the load is refused (`document.load.history-too-large`, EN/DE). If the way back would not fit on undo, it is dropped with a notice.

Checked: Python oracles, replication vitest, parse-only `rustc` on every staged Rust file. Not run: any Cargo build or test, the TS typecheck of the React shell.

Risks:
- `keep_load_effect` is driven with `resolve_ready` in the typed-operation publication; a member archive export that suspends would panic.
- Tests under `✏️s`/`🌎️hub` that compare an emitted `spr` or an archive after a load now see the extra record.
- Chrome-shell inverse rows older than a load are undone before the load.
- The ops-text parser caps its input at 16 MiB, so a near-limit record may not reparse from text. Backbone replication of a large record is unverified.
- `plugin-app-impl`, `extension-router` and the replication `lib.rs` changed in the frozen copy during the work and were rebased; `base.json` names the newer base.

## Risk pass on the staged set (2026-12-22)
- The publication step no longer resolves the archive export with a panicking poll: `keep_load_effect_now` polls once and refuses with `document.load.history-suspended` (EN/DE). The added `semio-framework-async` dependency is dropped again.
- Fixed while re-reading: the load keeper rejected every effect that is no document load (would have broken typed operations emitting notifications); the plugin law read `InvocationResult.effects` (field is `requested_effects`) and used a hand-built command address.
- Expectation change: remodel `set-active-example` (`can_undo` true after a load). Other load-related tests in `✏️s`/`🌎️hub` were searched by pattern, not run.
- New MCP law `checkpoints_from_before_a_load_return_with_the_undone_load` with fixture `history-load.json`.
- TS: `tsc` strict with the staged files overlaid on the live tree, 0 diagnostics (a deliberately broken variant was reported).
- `apply.py <step> [--check]`: all four steps check clean against the live tree; applied twice to a scratch copy, parse-only of every merged `.rs` passed.
- Still unverified: any `cargo build`/`test`; `Send` bounds and borrow checking; the wgpu crate.

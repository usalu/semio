# Snapshot laws and host source: state on 2026-12-22 evening

`A` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow`, `F` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow`.

A sync at 15:32 overwrote the unpublished edits; the main session restored them at 15:55.

## Fixed
- Semantic SQLite snapshot codec (production bug): snapshot laws 11 pass, 0 fail.
- Default ports: one rule, `selects_default_port`, shared by the evaluator and `resolve_synapse_port`.
- Registry generation change: the session now keeps the cache entries of unchanged operators (`unchanged_cache_keys`, `NeuralCache::retain_keys`). Root-level neurons only; cluster and function bodies are recomputed. An unknown change history still drops everything.

## `receiving`: still open
Fixed: the law admits the return table; the receiver uses the work its scope lends and reports the scope outcome; the admission's `projectionStart` step runs.

Open: `NativeReceivingOriginal::advance` keeps its action's work lease across turns, and the per-turn scope refuses live work (`🌱️value/🛬️decode/🦀️.rs:146`).

`JsonField` **is used in production** (an earlier version of this file said it was not): `✏️s/🔌️plugins/🌊️flow/…/✏️editor/🪆️composed-source/📥️field/🦀️.rs` imports it as `flow::FlowJsonField`, and the evaluation and authoring commands run through it. Reading a widget field there will fail as the law does; not observed in the running app.

Rebuild on `OriginalJsonOutputSource` (`🎒️pack/🔤️json/📥️decode/🧳️receiving/🫴️unique/🎟️source`) was not done. It closes with a `StepContext`, while `JsonField` and the plugin's `FieldWork` → `NodeWork` → assembly → command ladder close with an effect, so the ladder changes too. The input is a borrowed `&str` there, so the contiguous-bytes requirement is met. That the owner resolves the failure is not verified.

## Test results
- Before the sync: host source 3 pass, 3 fail (`receiving`; two display tests awaiting `snapshot-recipient-draft/`); `original_text_order` 1 pass; snapshot laws 11 pass.
- After the restore: no run of these crates. Two attempts stopped before compiling on a stale `🔣️shortcodes.json` catalogue.
- Never run: the ports test, the new cache law, TypeScript.

## Follow-ups of 2026-12-22 (source only, nothing compiled or run)

- List port types: `runs_over_list` / `publish_list_type` (artifact schema) feed connect checks, published node ports and the authoring connect path. Case: `🖥️host/🔌️ports/🧪️tests/🧫️fixtures/🗂️mapped-types`.
- Preview of lists: `FlowSourceReadTarget::Preview{item}` walks nested lists (depth 8), ends with `EndOfList`. No production caller uses the preview target yet.
- `JsonField` sits on `OriginalJsonOutputSource` and closes with a `StepContext`; the plugin chain field → node → assembly follows.
- Snapshot-recipient draft placed.

### Drawing retention
- The kernel keeps claims per owner (`DrawingStore::claim_sync`); a session claims its current channels and cached outputs after each converged evaluation, and drawings made since a running evaluation began survive.
- Accounting gap: a sweep with drawings present allocates inside the publication turn without a receipt.
- Only works where the draw operators run in the session's process. A draw extension in its own component keeps its own kernel; the host would have to send it the live set.
- Drawings created outside any evaluation are removed by the next claim.
- Geometry (brep) has the same leak and is not fixed: `retain_geometry_handles` lives in the spatial-kernel session and no framework hook reaches it; the brep extension must receive the live handles.

### Handle lifecycle across components (open, design only)
- Because extensions run as their own components, the host-side claims above reach no extension kernel in production.
- Contract to add: a reserved extension capability taking `{session, handles}` (empty handles = session closed), handled by `ExtensionBundle::invoke`, delivered to `ExtensionResourceOwner`; the SDK keeps claims per session and hands the store their union.
- The `evaluate` / `tessellate` requests must carry the same `session`, otherwise a sweep cannot spare what another session's unfinished evaluation made (the mark `begin_claim_sync` sets in process).
- Host side: the plugin's evaluation job emits it after convergence; `ExtensionInvocation` requires a `response_action` naming an app command, and a closing instance cannot emit, so both a fire-and-forget form and a close-time route are missing in the framework.
- Once it exists, the in-process sweep in the session (and its unreceipted allocation) should be removed, not receipted.
- Host handle collection can stay kind-neutral: every `handle` string atom in the channels and cache; stores ignore handles they do not own.

### Refusal law
`⚠️refusal/🧪️tests/🟦️.ts` had three outdated expectations (snapshot grant now travels in the staged `SnapshotInput`, progress is accumulated through `&mut s.progress`, `IoPayload` path renamed). 12/12 pass.

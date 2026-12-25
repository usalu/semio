# 📖️ Partial document open (`partial-document-open.patch`) — design, 2026-12-24

## Goal
If edit *k* of a stored document cannot be applied, the document opens in the state before *k*, read-only, and says why.
Nothing is deleted, shortened or rewritten, neither locally nor in the shared store.

## When it applies
Only when the edit itself is the cause: the replay of edit *k* refuses with a value refusal that
`contained_value_fault` accepts (work, ownership, depth, allocation, operation refused) or with a domain `Fault` of the
mutation. Not for `InvariantViolated`, receipt/context/work refusals, a rejected history decode or an identity or schema
mismatch: those keep failing as today.

## Where it hooks in (read in l1)
- `📜️history/💧️hydration/📥️fold/📖️resolved-history` yields the applied edit ids (`take_applied`).
- The hydration then replays them in order; today any failure ends the whole load
  (`🪜️maintenance-ladder` → `request_fault` or `Err`).
- New: the replay keeps its position. On an edit-caused refusal at position *k* it retires the half-applied step, keeps
  the state after *k−1* and completes with a **held-back report** instead of a fault:
  `{ editId, position, actor, timestampMs, kind, reason: { code, message }, after: count }`.
  The history ledger stays complete (all edits, all ids); only the applied frontier of this open instance ends at *k−1*.
- Schema first: `held-back` report schema plus fixtures (edit too large at start, middle, end); Rust and TypeScript read
  the same rows.

## Read-only
The store instance carries `heldBack: Option<Report>`. While set it refuses every authoring, undo, redo, checkpoint,
compaction, archive-save-over-original and outbound publication with one code, `document.held-back`. Inbound remote
edits are still recorded in the ledger (not applied), so nothing is lost and peers are unaffected.

## Actions (shell, EN and DE)
- **Try again** – reload from the same stored bytes (a newer build may apply the edit).
- **Export** – the existing document export of the stored bytes, complete history included.
- **Continue as a copy** – new document id from the state before *k* (a normal import of that snapshot); the original
  stays untouched.
Message: "Opened up to an edit that could not be applied: {kind} by {actor}, {time}. {reason}. {after} later edits are
kept but not shown." / "Geöffnet bis zu einer Änderung, die nicht angewendet werden konnte: {kind} von {actor}, {time}.
{reason}. {after} spätere Änderungen bleiben erhalten, werden aber nicht angezeigt."

## Tests
Too large edit first, in the middle, last: document opens, snapshot equals the replay of the prefix, stored bytes are
identical before and after open/close, every write is refused. Two users: the other replica stays writable, keeps all
edits and receives nothing from the held-back one. Contradiction (`InvariantViolated`) still ends the load.

## What reading the replay loop changed (2026-12-24, l1)
- Load replay: `hydration-step/replay-and-targets` builds `replay_order` (one id per applied edit), then steps one
  `EditReplay` in `ReplayMode::Report`. Report mode already records a mutation's inverse or apply refusal as a message and
  keeps going, so an edit its own mutation rejects **already opens**. Only an `Err` of `replay.step` aborts the load, and
  hydration reduces it to `MemberOpenDiagnostic::Replay` (the cause is lost).
- "The edit is the cause" = `VcsError::InverseRefused` with a kind other than `InvariantViolated`/`UnsupportedOwner`.
  Contradictions = those two kinds, `UnknownEdit`, `ValidationFailed` and every error outside `replay.step`. One resource
  refusal is raised as `ValidationFailed` ("replay inverse page exceeds its body grant") and would have to become a value
  refusal to count.
- The position is `EditReplay::cursor`. A state per edit is not kept: decided for a **second pass** with
  `replay_order` cut to `cursor` entries. No cost when nothing fails.
- The second pass is not a local change: the first replay owns base, order and supersessions by move and must be retired
  through the hydration's retained retirement before a new one is built from the same envelope.

## State
`partial-open-cause.patch`: the classification, shared cases and its test (dry-run applies, not compiled). **Not
written:** the second pass, the held-back report schema, the read-only gate, the shell actions, the two-user and
bit-identity tests. Each needs compile runs.

## Live overlap (files changed in the last 4 h, 2026-12-24)
`🔌️plugin/🪜️maintenance-ladder/🦀️.rs` (also patch A) and `🏪️store/👷️worker/⚙️constants/🟦️.ts` (not touched). Replay,
hydration and instance/docs: unchanged. No claim and no ticket naming the ladder was found, so no note was left.

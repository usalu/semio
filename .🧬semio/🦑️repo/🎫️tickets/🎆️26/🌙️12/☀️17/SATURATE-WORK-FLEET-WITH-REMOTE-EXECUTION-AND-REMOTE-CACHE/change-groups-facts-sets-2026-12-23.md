# Change sets in the shared-worktree replica: facts (2026-12-23)

Paths relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/`. Read-only research. **Sets are live: every Rust daemon emits and applies them today.**

## 1. Mark fields
- Event field `set: {id, size}`, nothing else: `id` = hlc of the first member in path order, `size` = 2..256 (`📒️journal/🧾️event/🦀️.rs:49-68`, `📒️journal/🟦️.ts:84-91`, line written at `📒️journal/✍️append/🦀️.rs:14-18`).
- No set hash, member list, bases or seal. Each member is an ordinary `put`/`delete` with its own `sha256`/`base`. Completeness = `size` members seen.

## 2. Who emits
- Rust daemon publish pass, no verb, no opt-in: `replica.group_sets = true` (`🔁️replica/🏃️daemon/🦀️.rs:245`); `🔄️engine-refresh/📮️publish/🦀️.rs:922-925` (puts + deletes of one publish call) and `🏛️reassert/🦀️.rs:47-48`. Grouping: `mark_sets` (`publish/🦀️.rs:1081-1091`), `set_plan` (`🎣️tiers/🦀️.rs:515ff`; TS `🎣️tiers/🟦️.ts:624-636`): path order, max 256 members / 64 MiB, >256 files = whole window unmarked; `.git/`, `.cache/`, links, oversize files, chunks of 1 unmarked. The unit is a publish window, not a task.
- Unmarked: git-stage link/delete append (`🌿️stage/🦀️.rs:63`). `repo land` marks nothing; no CLI/MCP verb does.
- Fleet condition: every other origin with an attestation younger than 7 days advertises protocol >= 4 (`publish/🦀️.rs:985-1005`, `📶️protocol/🟦️.ts:5-10`). True now: all live origins are 4 (m19: proto 2, stale since 12-08; m09: none).
- Evidence: newest g1-server segment 217/297 lines marked (g1-m01 1513/4084, g1-m04 1662/1702). Local `.cache/f/sets/ledger.jsonl`: 8663 `set-applying`, 8663 `set-applied`, 0 rolled back. 131 conflict rows of reason `set`.

## 3. Receiver (Rust: `🔁️replica/🧳️engine-sets/🦀️.rs`, `🛬️engine-follow/🧳️sets/🦀️.rs`; called at `🔄️engine-refresh/🛬️follow/🦀️.rs:83`)
- Collect: marks noted per folded slice (`⚙️engine/🦀️.rs:248-257, 289`); links are `refuse`d.
- Verdict (`🎣️tiers/🦀️.rs:508-513`), in order: **release** if size <= superseded+foreign or set hlc older than **900 s**; conflict; missing: **wait** <60 s, **escalate** 60-300 s (both hold), **abandon** >=300 s; veto; **apply**. Release/abandon drop the set: members then apply one by one (partial). Horizon release happens without looking at disk (`sets:66`), so a lagging or rejoining machine applies old sets non-atomically.
- Conflict (local edit on a member): a `conflict-detected` event of reason `set`, the member leaves the set and applies like any path; **the others commit without it** (`sets:74-82`). So not all-or-nothing under local edits.
- Veto: `.cache/f/gates/sets/<id>.json` (`engine-sets:87-90`); `required` is always false and nothing in the module writes such a record. A compile gate is possible, unused.
- Writes (`engine-sets:152-216`): stage `.<name>.set-<id>` beside each target; fsync ledger `set-applying`; per file atomic swap (`renamex_np`/`renameat2`), deletes last; on I/O error restore all, `set-rolled-back`. Atomic per file plus rollback, **not** atomic for readers across the set. Staged files and renames are not fsynced.
- **Crash recovery: none.** `open_sets` (`engine-sets:111`) and TS `openSetsV1` (`🧳️change-sets/🟦️.ts:98`) have no callers. The `Sets` table is memory only (no serialisation): after any restart/handover, held or half-committed members are applied per file, leftover `.set-` files and `undo/` stay. No ignore rule for `.set-` found (none left in this tree).
- Ledger: `.cache/f/sets/ledger.jsonl`, append only, not rotated (48 MB here). **Undo/rollback after success: none** (`undo/` deleted on commit, `engine-sets:214`). Only the generic `replica undo/restore` (deletes) and `lost/`.
- Inferred from code, not reproduced: no re-hash between judging and swapping, and the swapped-out bytes are deleted, so a local write in that window is lost.
- Inferred: `note_marks` runs before `hold_stale_publisher` (`engine:289-290`), so a held member stays in the set as "missing" until abandon at 300 s. TS instead drops it as refused (`🚦️gate/🟦️.ts:29-45`).
- Fairness: the gate uses at most half the slice, keeps a cursor, always lands the first ready set (`sets:45-131`).

### TS twin vs Rust
- Only TS: `set-wait/escalate/veto/conflict/abandoned/deferred/applied` progress events (`🚦️gate:131-156`; the Rust gate emits none, only the ledger); refusal of fold-held members; lineage-chain relation in the base guard (Rust passes `Relation::Behind`, `sets:38`).
- Only Rust: atomic exchange, half-slice budget + cursor, horizon pre-release without disk reads.
- Both: ledger, gate record, counts, disk-room check, no recovery.

## 4. Is it in the running binaries
- `~/.local/bin/repo` (1.4 MB) is the CLI shim and has no set strings; not the daemon.
- Local daemon pid 47280: `~/Library/Application Support/semio/fleet/entry/native/repo` (sha b39454b6...): contains `set-applying`, `,"set":{"id":"`, `engine_sets::` / `gate_sets` symbols.
- e13d499a is the **source digest** of native build `fb1d489b` (`<store>/v1/native/darwin-aarch64/001797831175781-fb1d489bee6b1ff4/native.json`, promoted): contains the same strings, 76 `engine_sets` symbols. Most origins attest it.
- Linux build `3772087a` (source a895dd8e): has the mark writer `,"set":{"id":"` and `"protocol":4`; ledger strings and symbols not found (grep inconclusive: stripped/inlined); g1-m04 journal shows it emitting marks.
- `publish/🦀️.rs` was edited 12-23 15:47, after these builds; set sources date from 12-20.

## 5. Old engines and unknown marks
Events are shape-checked by exact field count, so a reader older than protocol 4 refuses a marked line: `Error::Corrupt{newer:true}` (`📒️journal/📖️read/🦀️.rs:180-196`), fault `newer-code`, never quarantined, that origin's read stops there until upgrade (`⚙️engine/🦀️.rs:601-606`). Hence the protocol gate. Mixed risk: an origin silent >7 days (m19) is ignored and would stall on return.

## 6. Publishing a group explicitly; staged-put; claims
- **No explicit group publish** (no verb in `repo replica`, `repo land`, MCP). Grouping is only the daemon's publish window. `repo land` applies a staged changeset atomically to the *local* tree; how it reaches peers depends on that window.
- `📥️staged-put` is unrelated: a short cache of verified private temp copies of **inbound** puts, kept when the target rejects the rename (file sharing), bounded 512 files / 16 MiB / 1 MiB each / 120 s (`🔁️replica/📥️staged-put/🔣️.json`, `🦀️.rs`).
- `repo claim add|release|list|who`: claim events shared through the store; first claimer wins, `dir/` covers the subtree, expires after 2 h without refresh. `claim add` refuses a path held by another agent (exit 1); `repo land` and the replica only **warn** (`repo claim --help`, `🔁️replica/🏷️claims/🟦️.ts:18-37`). No write or publish is blocked; unrelated to sets.

## Gaps for reliable change groups
Explicit group id/verb; durable set table plus crash roll-forward; conflict holding the whole set; no silent per-file fallback (300/900 s); group undo; a gate producer; Rust progress events.

# 🧱️ The 8 192 operation-identity limit: proof state and ways out

**Superseded (2026-12-23):** bim-perf wrote the id guard (`history-id-guard-1223.patch`, BIM ticket): edits stop at 7,936, undo and redo keep 256 steps, a gesture that would cross the limit is refused whole, opening still takes 8,192. Its own test joins both sides, so the unmounted Rust test described below stays unmounted. Acceptance scenarios that reach the limit expect a refusal with a message at 7,936.

2026-12-23. Read from source. **The loading failure is not proven by a run**: counting and refusal exist only in Rust, no cargo was run. The Rust law below is written, unmounted and uncompiled.

Paths: `S` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`, `C` = `🧰️framework/🔨️modules/📡️replication/🔗️causal`.

## Where the limit lives

| What | Where |
| --- | --- |
| `MUTATION_DAG_CAPACITY = 8_192` | `C/🦀️.rs:139` |
| Refusal of a live gesture, "original causal seed capacity is exhausted" | `C/🌱️original-seeds/🦀️.rs:33`; operation ids of the new edit seeded at `S/⚙️engine/🧳️bundle/📤️message/🦀️.rs:73-79` |
| Open by replay initializer: seeds every edit id, then every operation id unless it equals the edit id | `S/🏗️initialization/🔁️replay/🦀️.rs:559`; refusal "original causal identity is duplicate or outside its declaration" (the text does not name capacity) |
| Open by construction and `reset`: same set **plus transition ids** (undo, redo, checkpoint) | `S/⚙️engine/📥️lifted/🏪️store/🌱️runtime-seed-construction-and-owned-close/🦀️.rs:17-61`; "runtime causal seed exceeds its exact identity capacity" |
| A one-operation edit is named after its edit (so it counts once) | `S/⚙️engine/🎞️live/📥️lifted/🧾️document/🦀️.rs:27` |

So an edit of n > 1 operations counts n while editing and n + 1 on open. The claim holds in source. Which of the two open paths the shell's reopen takes was not traced; they differ only in transitions.

A second finding, read only: undo/redo at the limit records the transition and moves the state, then returns an error from `seed_applied` without rolling back or announcing it (`S/⚙️engine/📥️lifted/🏪️store/🚦️cursor-admission-dispatch-and-apply-batch/🦀️.rs:196-197` and `:247-251`).

TypeScript has no save/open path for this count: `C/🌱️original-seeds/🟦️.ts` is a SQLite visibility twin, `…/🔗️causal/🧮️backbone/🟦️.ts:8` only bounds one wire batch.

## The test

New files in `S/🧪️tests`:

- `🧫️fixtures/🧫️history-id-limit/🔣️.json`: 7 cases (single-operation edits 8 191 / 8 192 / 8 193; two-operation edits reopening at 8 190 / 8 192 / 8 193; 4 096 two-operation edits, full while editing, 12 288 on open).
- `🧪️history-id-limit/🦀️.rs`: real gesture publication (`publish_queued_gesture`), `print_document_pack`, `parse_document_pack`, `reset` in a fresh store.
- `🧪️history-id-limit/🟦️.ts`: SQLite twin of the arithmetic.

Mount, two lines appended to `S/🧪️tests/🧪️published-reload/🦀️.rs`:

```rust
#[path = "../🧪️history-id-limit/🦀️.rs"]
mod history_id_limit_tests;
```

Then: `repo cargo --lang=en --store=shared --configuration=prototype -- test --locked -p semio-os-store-durable-group history_id_limit`

Expected from reading: `pairs_above` and `pairs_full_while_editing` fail (the defect), the other five pass. `single_above_is_refused_while_editing` expects the live refusal. The test opens through `reset`, not through the replay initializer. 8 192 gestures per case may be slow; not measured.

**What ran:** the twin only, with the cached bun 1.4.2: `1 pass, 0 fail, 7 expect() calls`. It checks the fixture's numbers against the counting rule as transcribed here; it does not touch the store. `rustfmt --check` on the Rust file reported no parse error (it did report formatting differences).

## Does anything reset the count?

Only a new document made from the model's content. Everything that carries the history carries the count.

| Action | Resets? | Source |
| --- | --- | --- |
| Checkpoint (commit) | No. It is itself a transition and takes a place | `S/⚙️engine/🌿️branch/📜️transitions/🦀️.rs:34`; seeding above |
| Publish to the hub / hub checkpoint | No reset found. A bootstrap is `pack` + `spr`, the history. The hub's checkpoint composer was not read | `🧰️framework/🔨️modules/📡️replication/📡️wire/🥾️artifact-bootstrap/🦀️.rs:16-19` |
| "Save a copy" (guest recovery) | No. It encodes the document archive, history included | `…/🏛️ShellHost/🚑️guest-recovery/🪝️hook/🟦️.tsx:207-214` |
| Export document archive, import it | No. Same bytes, opened as a new document with the same history | `…/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx:150-230` |
| `protocol compact` (CLI only) | No. It rewrites every edit and every transition | `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🔌️io/🦀️.rs:309-345`, `…/📡️spr/⌨️cli/🦀️.rs:664` |
| Undo | No. It adds a transition | `C` and cursor dispatch above |
| **Export JSON / epJSON / IDF, open the file** | **Yes.** A new document with an empty history | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔀️file-transfer/🦀️.rs:56-69`; `document-size-limit.md` (import: 0 operations) |

## What a user can do

**At the limit, document still open.** The refused gesture is not recorded. A smaller one still fits if enough places remain. The way on is: export the model (JSON, the native snapshot), open that file, continue in the new document. History, undo, checkpoints and the old document's identity stay behind; collaborators have to move to the new document. Lossless round trip of JSON was not verified, and IDF/epJSON may carry less. Do this **before closing**: a document with multi-operation edits can be over the limit on open while editing still works.

**Once it no longer opens.** No route in the product was found. Export needs an open document, and archive import, compaction and undo keep the history. What remains is an earlier copy of the file that is still under the limit (autosave overwrites the current one), or a code change. The bytes are not destroyed by the refusal. No warning announces any of this beforehand (`document-size-limit.md`, "Against BIM's guard").

The fix belongs to the store: count the same identities live and on open, then lift the limit (g1-m11's stage `atomic-gesture` states it does; not compiled, not in live).

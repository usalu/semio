# History capacity: gesture identity, id index, history fold (2026-12-23)

**State: design for review.** No source edit, nothing compiled or run. Line numbers are of the live tree on 2026-12-23. Marks: (R) read in live, (N) taken from someone's note, not checked, (G) guess.

`F` = `🧰️framework/🔨️modules/📡️replication`, `O` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `C` = `F/🔗️causal`, `S` = `O/🏪️store`, `H` = `O/📡️spr/📜️history`, `X` = ticket `26/12/14/GET-XLSX-PLUGIN-WORKING-END-TO-END`.

## 0. g1-m11's stage `atomic-gesture`

| Question | Evidence |
|---|---|
| In live? | No (R): no `group-refused`, `waiting_gestures`, `DismissConflict` or `gesture-travel`; `MUTATION_DAG_CAPACITY` is still 8,192 (`C/🦀️.rs:139`). |
| Where is the code? | Session scratchpad on g1-m11: `/private/tmp/claude-501/s/738254330466/scratchpad/atomic-gesture` (`X/agent-rules.md:4`, `X/compose-1223.md`). Composed later with other features into `P/final` = `/private/tmp/claude-501/s/120007659144/scratchpad/final` (1,788 files). **Neither path exists on this Mac.** Only the notes are in the ticket. Scratchpads do not survive a reboot (`X/bulk-paste.md:79`). |
| Size | 354 files, 34 new, 7 deleted (N, `X/slice-atomic-gesture.md`). |
| Review verdict | "Ready to compile". Five reviews of disjoint areas, each fixed what it found and lists doubts. The last small fixes of review 5 were not reviewed again. **Nothing compiled, no Rust law run.** Ran: eight Python oracles, some bun tests, `rustfmt` parse (N). |
| Is someone working on it? | g1-m11 is online (fleet status: `free`, 13 GB disk). The XLSX ticket was still being written at 20:45 today. `X/follow-ups-1224.md:13` item 9 lists "atomic gestures (with own-actors-gestures)" under the later stage `xlsx-second` (`second/notes/RESUME.md`, not in the ticket). No claim or session **on this machine** works on it. Claims of g1-m11 may not be visible here. |
| Others waiting | Energy sessions read the note, do not build on it, and write compact mutations. BIM's coordinator told them it owns the capacity work (`bim-perf`). |
| Can it be taken over? | **Not from here, and not by rewriting from the notes.** Possible when g1-m11's worker hands over: confirm that they stop, rebase there, transfer the stage outside the ticket folder (no source copies in tickets), or let them land it. Ask through the coordinator or the user. |

Open doubts of the reviews that matter here (N):
- `MutationDag::clone` copies an unbounded applied log (review 1).
- `MutationDagKeyIndex` hashes with fixed keys; a peer can craft collisions (review 1).
- `forget_applied` shifts every later row (review 1).
- A folder or peer gesture whose rest never arrives is held for ever (review 3).
- The sync actor joins two designs that no law covers together (`X/compose-1223.md`).
- App channel version, MCP schema mirror, 182 lock files at landing.
- An agent's approval for dismissing a conflict is an unanswered product question (`X/compose-1223.md`).

## 1. One gesture = one operation

Three different things get called this. The design needs all three kept apart.

| Level | Today (live) | Stage (N) | Target |
|---|---|---|---|
| Atomicity: applied, refused, undone whole | only on the sender | yes, everywhere (`{edit}#{pos}/{n}`, `mutation.group-refused`) | take the stage |
| Identity: what the DAG and the open path index | n-operation edit costs n+1 | the 8,192 limit is gone, member ids are still one per operation | **one identity per gesture** |
| Payload: what the user's action is written as | n mutations | n mutations; 960 KiB a gesture, 252 KiB an operation, 8,192 target segments | plugins write bulk actions as one parametric mutation where one exists ("move these by v") |

**Identity rule.** A gesture is one causal identity `(gesture id, n)`. A member is `(identity, pos)`. Its text form `{gesture}#{pos}/{n}` stays on the wire and in files, is parsed at the boundary and is **never stored or indexed**. Dependencies, supersede targets and conflict records name a member as `(handle, pos)`. Gestures are already refused and withdrawn whole, so nothing needs a member in the applied set. A single-operation edit is the case n = 1. Undo and redo stay one identity each.

**Payload rule.** Compact mutations are still wanted: they bound bytes. Energy's 500-zone drag is 837 KB (N, computed), close under 960 KiB; at about 600 zones it would be refused. Above the gesture limit: refuse before recording, never split.

## 2. Capacity: 1,000,000 ids, no quadratic step, bounded memory

### 2.1 What 1,000,000 can mean
A history edit is about 250 B (N, computed by the energy port). 1,000,000 edits are about 250 MB. The archive maximum is 80 MiB (16 MiB in m11's stage) and the guest 512 MiB. So:
- **Goal A (this section):** the identity structures take 1,000,000 ids with flat cost per id and at most 80 MB (G).
- **Goal B (section 3):** no open document ever needs that many, because old history folds away. A fold record keeps folded ids, and that set is what really grows towards millions.

### 2.2 One identity table per document
New crate-level module in `C` (working name `🌳️identity`), used by the decoder, the DAG, the seed stage and the edit message ledger.

| Part | Design |
|---|---|
| Handle | `u32`; `u32::MAX` = none. Replaces `u16` slots (`C/🦀️.rs:150-157`) |
| Id bytes | paged arena, 4 KiB pages, length-prefixed; no `String` per id |
| Records | paged `{offset: u32, len: u16, state: u8}` (applied, pending, withdrawn) |
| Index | FNV-1a picks one of 4,096 fixed buckets, each an AVL tree ordered by length then bytes; 12 B a node. No rehash, no resize. At 10⁶ ids about 244 a bucket, about 8 comparisons; crafted collisions cost log n, never n. This is the structure of `history-id-check` (`live-base/`), made growable |
| Order | applied order is a list of handles; "is applied" is a state byte; withdraw marks, never shifts |
| Ready queue | per missing identity a list of waiting envelopes; admitting one id wakes only its waiters |
| Clone | none. Replacement builds beside and swaps; speculative work uses a journal of new handles (the seed stage's private suffix, generalised) |
| Growth | one page per step, quoted and reserved as today (`demands` → `admit`); release one page per step |
| Limit | a byte budget from the guest quota, checked **before** an edit is recorded and at open; no count constant |

Memory per id (G): 40 B text + 8 B record + 12 B node + 4 B order = about 64 B, 64 MB at 10⁶.

**Paging of history.** No contiguous block above 64 KiB anywhere on the open path: transitions, conflicts and the replay lists become paged lists. Keeping old edit bodies outside the guest and reading them on demand is **not** proposed: the fold removes them, which is simpler than a second storage path.

### 2.3 Every square and fixed wall

`A` applied ids, `E` envelopes held, `n` edits.

| # | Place | Cost | Fix | Stage (N) | Index patch (N) |
|---|---|---|---|---|---|
| 1 | `C/🦀️.rs:583,586,589,593` `insert` | A×E per operation (`:589`), plus deps×A | index, state byte, seeded-only counter | likely | - |
| 2 | `C/🦀️.rs:629-634` `validate_seed` | A×E per seed | same | likely | - |
| 3 | `C/🦀️.rs:673-680` `advance_ready_one`, `:606-608` `ready_identity_at` | pending×(E + deps×A) | waiter lists | ? | - |
| 4 | `C/🦀️.rs:612-620` `take_next_applied`, `:293` `get` | walk per step: A² | cursor handle | ? | - |
| 5 | `C/🦀️.rs:635-649,664-668` `seed_applied`, `forget_applied`, `mark_applied` | linear each | index | partly (review 1: rows still shift) | - |
| 6 | `C/🌱️original-seeds/🦀️.rs:33` | census A×E, each candidate against A+E, one turn per comparison | index lookup, one turn a seed | likely | - |
| 7 | `C/🦀️.rs:139,303,590,634`, `🌱️original-seeds:33`, `S/⚙️engine/📥️lifted/🏪️store/🌱️runtime-seed-construction-and-owned-close/🦀️.rs:24`, TS `F/🚪️io/💾️binary/🔗️causal/🧮️backbone/🟦️.ts:8` | wall at 8,192 | remove the constant and its TS twin | yes (TS: ?) | no |
| 8 | `H/🛬️decode/🗂️file/🦀️.rs:68` phase 8 | n²/2 | index | ? | **yes** |
| 9 | `O/🌿️vcs/🗃️history-ledger/🦀️.rs:714` `seek_slot`; caller `…/💧️hydration/…/🔁️replay-and-targets/🦀️.rs:58` | backward reads walk from the front: n²/2 | walk back from the remembered position | ? | **yes** |
| 10 | `…/history-ledger/🦀️.rs:684` `find_near_entry`; users `S/⚙️engine/🧳️bundle/🦀️.rs:700,760` | unknown id scans all edits: merged×n | id → ledger key map beside the ledger | ? | no |
| 11 | `S/⚙️engine/🧳️bundle/🦀️.rs:777` | per dependency a scan of applied edit ids | same map | ? | no |
| 12 | `S/🔁️replay/🔢️prefix-digests-replay-progress-and-edit-replay/🦀️.rs:16-21` `order_ledger_as` | changes² when order differs | map id → position once | ? | no |
| 13 | `S/🚪️io/📝️text/📦️document-spr-pack-and-history-composition/🦀️.rs:128-135` | `.any` over edits per message entry; `holds_committed_edit` unchecked | same map | ? | no |
| 14 | `S/🔁️replay/⏩️replay-owned-state-operations/🦀️.rs:185-187` | `try_reserve_exact(1)`: bytes n²; waits for ever from about 11,900 (N) | paged lists | ? | no |
| 15 | `H/🛬️decode/📋️records/🦀️.rs:24-25` | one doubling block; above 8,192 entries the release exceeds its grant (N) | paged list | ? | no |
| 16 | `F/🔗️causal/🔀️transition/🔁️fold/🦀️.rs:700-702` `fold_commit` | every checkpoint copies its parent's change ids: commits² | parent link, expand on read | no | no |
| 17 | `…/🔁️fold/🦀️.rs:736-737` `fold_repin` | scans all checkpoint ids per repin | reverse index | no | no |
| 18 | `S/📒️ledger/📨️messages/🦀️.rs:10,305-345` | fixed 8,192 table, linear probing: wall and collision square | identity table, key = handle | ? | no |
| 19 | `O/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs:69,330` | head check of the whole history in one turn (N: live scan is also n², patch fixes) | stepped, progress, cancel | no | scan only |
| 20 | saving: whole archive encoded and copied after every edit (N, `large-documents-1223.md`) | edits × size over a session | append only what is new | no | no |
| 21 | `F/🚪️io/💾️binary/🔗️causal/🦀️.rs:153-155` | 8,192 envelopes, dependencies, segments per batch | stays: it bounds one gesture, not a document | stays | - |
| 22 | `H/🛂️identity/🪪️id/🦀️.rs:105` | refuses dictionary reference ≥ 8,192 | **check** whether the open path uses it; if so, a fifth wall | ? | ? |

"?" = only the stage's code can tell. First job after getting it: walk this table against it.

## 3. History fold

Base: `X/design-history-fold.md` including its review amendments. No code exists (R: no `split_history`). It stays event-sourced: a fold is an event, the genesis is derived by replay with the existing load path, nothing is a CRDT or an in-place update.

### 3.1 What folds
The oldest prefix up to a cut; content is unchanged; `(genesis', tail)` must equal `(genesis, log)`. The cut moves back, never forward, before: a gesture or transaction that would be split; anything a commit, branch, checkout or repin names; anything redoable or part of an open conflict; any undo, redo or supersede with targets on both sides; anything not accepted by the orderer. Members (composed children) fold their own log; a parent pin stops the child's cut.

Keep at least the newest 200 edits and each active author's newest 50 (undo stack) (G). Trigger at half of the smaller of the byte limit and the identity budget.

### 3.2 Who decides

| Document | Decides | Rule |
|---|---|---|
| Hub | the hub, alone | it orders a `Fold{cut frontier, folded ids, digest of genesis'}` event; every replica applies it at that position; a replica whose genesis' differs rebootstraps |
| Local, one writer | the writer's store | only when every record is this writer's and the folder holds what was last written; a foreign actor refuses |
| Shared folder or peers without hub | nobody | not folded; the user is told (EN, DE) and can export a condensed **copy** |

### 3.3 Determinism with late operations
Replicas compute the document from the set of events. A late operation older (by clock) than the cut would sort before folded ones on a full replay, but after them on a folded replica. So the order key becomes `(epoch, hlc, id)`, where `epoch` is the number of folds the orderer had placed before the event. All replicas then agree, folded or not.

### 3.4 Late peers
| Case | Result |
|---|---|
| Re-delivery of a folded operation | dropped by **membership** in the fold record, never by a clock rule |
| New operation depending on a folded one | dependency counts as satisfied (membership) |
| Peer behind the fold | rebootstraps from genesis' (the path exists: `require_artifact_rebootstrap`), then resends unsent edits on top; a refused one becomes a conflict record, never a silent drop. Held gesture members must be cleared with it (review 3, doubt 3) |
| Very long offline | same path. Short shortages are inside the tail and see nothing |

### 3.5 Undo
Undo and redo end at the fold, said once when reached (EN, DE, accessible). An arriving undo or supersede that names a folded id is refused with a code and a conflict record. Clock: new operations get `hlc` above the cut.

### 3.6 Execution
Build genesis' and tail in steps with progress and cancel → encode → open the result and compare **exported files** → hold admission (or recheck the log sequence and append what arrived) → one atomic write → switch through the document load path. The folded segment is written beside the document as a cold archive before the switch.

## 4. Order of work

Sizes are guesses (G), production + tests.

| # | Step | Size | Depends on | Effect |
|---|---|---|---|---|
| 0 | Guard: count ids as opening does, warn at 75 %, refuse before recording; store-side, so hub, guest and MCP have it (BIM coordinator announced this) | ~15 files, 600 lines | - | nothing saved that cannot open |
| 1 | Measuring laws on today's code | ~5 files, 500 lines | - | baseline |
| 2 | Land `history-id-check-live-1223.patch` (written, never compiled) | exists | - | rows 8, 9, part of 19 |
| 3 | Take over or land g1-m11's stage | 354 files; mostly compile and law work | hand-over | atomicity; 8,192 gone |
| 4 | Identity table and one identity per gesture | ~40 files, 2,500 lines | 3 | rows 1-7, 18 |
| 5 | Remaining rows 10-17, 19, 22; then append-only saving (20) | ~30 files, 2,000 lines; saving alone as much again | 4 | no square left |
| 6 | Fold, pure part and single writer | ~30 files, 2,500 lines | 5; `actor` identity instead of the constant `local` | growth bounded locally |
| 7 | Fold ordered by the hub, epochs, rebootstrap | ~40 files, 3,000 lines | 6, hub | growth bounded for several users |

If step 3 cannot start (no hand-over), steps 0-2 still go. Do **not** start a second gesture implementation in parallel; step 4 waits.

## 5. Laws

Each is a language-agnostic fixture with a Python oracle.

1. Identity table: insert, find, withdraw, re-admit equal a reference set, under every delivery order and after abandonment at any step.
2. Cost: comparisons per id at 10³, 10⁴, 10⁵, 10⁶ grow no faster than log n; also with ids built to share a bucket.
3. No step exceeds its grant; no allocation above 64 KiB on the open path.
4. Refused before recorded: at the budget the edit is refused, the document still saves and opens.
5. Saved opens: for every history the store accepts, open succeeds (ids, bytes, both together).
6. Gesture: n members cost one identity; partial delivery applies nothing; `(handle, pos)` references equal the text form.
7. Fold: the laws of `design-history-fold.md` (500 histories, content, idempotence, N then M = M), by exported file.
8. Fold with several users: replicas that fold before, after and never, with any arrival order, end equal.
9. Re-delivered folded operation changes nothing; late peer loses no unsent edit; undo across the fold is refused with a message.
10. Crash at every point of a fold leaves one complete document.

## 6. Measurements before any constant is raised

`MUTATION_DAG_CAPACITY` is not raised; it is removed, and only after 1-4. A larger value alone overflows `u16` handles and multiplies rows 1-6.

| # | Measure | At | Gate (G) |
|---|---|---|---|
| 1 | open time per phase, guest turns | 2k, 10k, 20k, 100k ids; 10⁶ for the table alone | time per id flat within 2× |
| 2 | wasm `memory.size` and peak heap per id and per archive byte | same | ≤ 80 B per id in the table; peak under the quota with 25 % headroom |
| 3 | one edit and one remote operation on an open document | 0, 10k, 100k applied | flat within 2×, under 16 ms |
| 4 | hostile file: most tiny records; colliding ids | archive maximum | linear or n log n; cancellable |
| 5 | real BIM house and 500-zone energy model: bytes and ids per gesture | - | sets fold trigger and K |

Native, then the browser guest; no guest route for tests exists yet (`history-id-check-1223.md`, "In the wasm guest").

## 7. Open decisions

| # | Decision | Recommendation |
|---|---|---|
| 1 | Take over, or ask g1-m11 to finish and land | **ask them to land**; take over only with their explicit release and the stage transferred |
| 2 | Members as identities | derived, never stored (section 1) |
| 3 | Reuse the stage's `MutationDagKeyIndex` or the table of 2.2 | the table: one index for decoder, DAG and ledger, no crafted-collision cost |
| 4 | Stage limits 960 KiB / 252 KiB | keep; raise only with measured turns |
| 5 | Fold record: full ids, or 128-bit hash per id | per-id BLAKE3-128, sorted and paged (16 MB at 10⁶, outside the live table); one digest over the set is not enough |
| 6 | Checkpoints stop the cut | accept in the first version; folding checkpoints (a snapshot each) right after, else documents with milestones never shrink |
| 7 | Folded history: keep or drop | keep as a cold archive beside the document; on the hub with a retention setting |
| 8 | Fold automatic or asked | automatic, announced, with a per-document "keep all history" that ends in the refusal of step 0 |
| 9 | Peer-to-peer and shared folders | no fold until there is an orderer |
| 10 | Dismissing a conflict needs human approval (from the stage) | needs the MCP ticket's owner; not a capacity question |

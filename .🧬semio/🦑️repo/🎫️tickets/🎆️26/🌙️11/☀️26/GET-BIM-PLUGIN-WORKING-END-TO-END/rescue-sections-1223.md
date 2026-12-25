# Rescue by replaying in sections (2026-12-23)

**State: by reading only. Nothing compiled or run, no source edit.** Line numbers: live tree, 2026-12-23.

`F` = `🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/🔁️fold/🦀️.rs`, `S` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`, `L` = `S/📒️ledger/🦀️.rs`, `D` = `S/🚪️io/📝️text/📦️document-spr-pack-and-history-composition/🦀️.rs`, `P` = `S/🚪️io/📝️text/🔁️replay-ops-and-document-parsing/🦀️.rs`, `T` = `S/🚪️io/📝️text/🗒️text-files-parsed-document-and-ops-log/🦀️.rs`, `R` = `S/🔁️replay`, `B` = `S/⚙️engine/🧳️bundle/🦀️.rs`.

## Verdict

1. **The proposal as worded is wrong.** The stored order alone does not determine the content. Applying stored edits up to a cut, then forgetting the ids, can give different content or refuse.
2. **The sections are not needed.** The 8,192 limit is in the causal graph that *building a store* seeds. Replay builds no such graph. The ordinary load (`parse_document_pack`) replays any number of ids, already in slices of 64 operations with progress and cancel (`P:7`, `P:279-292`). `history-copy-1223.patch` (not applied to live) already rescues this way (`rescued_history_free_pair`).
3. **What to build** is the rest of that rescue: run it as a stepped job, on every open path, without the one-turn and 8 MiB limits. Do not drop ids during replay.

## 1. What decides the content

The load is: whole history → fold (`project_envelope_history`, `T:169`) → replay the fold's `applied` list from genesis under the fold's supersessions (`T:213`).

| Matter | Does stored order decide it? | Rule and evidence |
|---|---|---|
| Stored order itself | - | Edits are appended as they arrive (`B:915`). The store says so: "the transitions are kept in key order, the edits are not" (`S/⚙️engine/🧱️store-components/📥️lifted/🏪️store/📒️store-log-operations/🦀️.rs:381`). Saved and reread in that order (`D:144`, `D:262`) |
| Several authors | **no** | Applied order is (HLC of first operation, edit id) (`F:789`, `L:699`). A merge sorts a remote batch into the middle of the applied list and appends the records at the end (`B:758`, `B:915`) |
| Causal ordering | **no** | A live merge also respects dependencies (`B:778`). A load sorts by (HLC, id) only. They agree while every dependent has the greater HLC (the clock merges what it sees, `B:724`); not proven for hostile files |
| Undo, redo | **no** | `Revert`/`Reinstate` are separate transitions, sorted with the edits by (HLC, id) (`F:810`, `F:817`). They are per actor; a foreign one is refused (`F:672`); a later edit of the same actor clears their redo (`F:653-664`) |
| Supersede (history edit) | **no, retroactive** | The replacement applies to its target wherever that sits (`F:752`, `R/🧮️effective-operations-and-folds/🦀️.rs:74`). The last one in event order wins. Scoped to a line (`F:744`). A history edit made today changes the replay of the first edit of the document |
| Branch, commit, checkout, viewer head | **no** | They decide which edits are visible at all (`F:758-793`) |
| Conflicts | **no** | Operations of a quarantined conflict that is not accepted are excluded (`L:678`). Degraded edits stay |
| Transactions, gestures | yes | A replay applies operations one by one; a cut inside one does not change the result. An open transaction is not saved (`D:144`) |
| Deferred transitions | yes (absent) | They wait outside the log, "neither recorded nor announced" (`R/⏳pending/🦀️.rs:6-22`), so they are not in the file for any reader |
| Refused operation | yes | It is a recorded no-op (`R/🧮️…:248`) |

**Dropping ids breaks later records.** A later undo, commit or supersede that names a dropped operation makes the fold refuse: "transition references unknown operation" (`F:648`, `F:743`).

**Counter-example.** Ann sets a wall height to 3 m at t=1, Ben to 4 m at t=2, both concurrent. On Ben's replica the file stores Ben's edit, then Ann's. Stored order gives 3 m. Every load gives 4 m.

### Where stored order would be enough
All of: no transition at all; no quarantined conflict that is not accepted; no edit names a line; stored (HLC, id) strictly increasing. That is one writer (or peers whose edits arrived in order) who never undid, checkpointed, branched or edited history. It is cheap to check in one pass. It is not worth a second path: the general one is correct for every document and contains this case.

## 2. Algorithm

"Safe cut" is a non-question once the order is computed first: after the fold, **every operation boundary of the effective order is a safe section end**, because the state there is a pure function of genesis, the operations before it and the supersessions.

| Step | Work | Progress | Cancel | Exists |
|---|---|---|---|---|
| 1 decode history | archive → `HistoryLog` | bytes | yes | retained decoder (`📡️spr/📜️history`, `RetainedHistoryDecode`); the rescue uses the one-turn `decode_history` |
| 2 decode operations | per edit | edits | yes | `D:184` (`PairStage::Edits`) |
| 3 fold | order, visibility, supersessions, over ids, clocks and transitions | work units | yes | `HistoryFoldJob` is stepped (`F`); the load calls the one-turn wrapper `fold_history_for` |
| 4 validate | `validate_durable_history` | - | between steps | one turn, linear |
| 5 replay | 64 operations a slice from genesis | operations | yes | `P:292`, `R/🔢️…` `EditReplay::step_operations` |
| 6 encode | content → pack; `history_free_pair` | - | before publish | patch |
| 7 publish | the reply as a new document; EN/DE notice; the file is only read | bytes, paged | until the switch | patch, but one reply ≤ 8,388,576 B |

Cancel or error at any step: `discard_parsed_envelope` (`P`), nothing published.

**Changes to the patch**
- Steps 1-6 become one job on the paged load (`large-documents-1223.md`), not one `ReadState` turn. Input and output go in pages, so the ~6 MiB in / 8 MiB out limits go.
- Drop the `identities > MUTATION_DAG_CAPACITY` gate as the only entry. Other walls refuse smaller documents (`history-id-guard-1223.md`, "Not covered"), and those get `WithinCapacity` today. Offer the rescue after any refusal that happens at store seeding, not after a content refusal.
- Members: one replay per member, with the member's types, in the same job.

### Memory: not bounded, and sections do not bound it
The whole history is resident: decoded log, typed edits, fold indexes, then inverses and messages from the Report replay. Peak grows with the archive (at most 80 MiB of archive, 512 MiB guest). Not measured. Forgetting ids saves nothing here, because they are in the decoded edits already.

Cheap reductions, in this order, only if the measurement asks: (a) do not decode stored inverses; (b) release each edit after it is folded; (c) use the messageless fold (`fold_effective_edit`, the loop of `fold_recorded`, `R/🧮️…:287`) instead of the Report replay, proven equal by the law below. Truly bounded memory needs a skeleton pass (ids, clocks, actors, lines, transitions, no operations) and random access to edit records in the decoder. That is a new decoder mode; not recommended now.

### Time: squares left on this path
| Place | Cost |
|---|---|
| history id check of the decoder | n²/2 (design row 8; patch `history-id-check` fixes it) |
| `take_loaded_replay`: a linear `find` per rebased inverse (`T:249`) | n²/2; (c) removes it |
| `replay_edit` = `find_near` on the ledger | near-linear when stored order ≈ effective order, up to n² for heavily merged files; build an id → key map once |
| `reserve_output!` `try_reserve_exact(1)` (`R/⏩️replay-owned-state-operations/🦀️.rs:185-187`) | bytes up to n². It waits only under a finite grant; the cold path's grant is unlimited (`:146`), so it finishes |

## 3. Proof law

Full replay below the limit is the reference. Histories are generated from a fixture with a seed; each stays below 8,192 ids.

Must contain: two or three authors merged so that stored order ≠ (HLC, id); undo and redo, also interleaved between actors; a supersede and a withdrawal of an early operation recorded late, also line-scoped; commit, branch, checkout, a viewer head on an old checkpoint; a quarantined conflict (open, accepted, discarded) and a degraded one; a tool transaction and a gesture; a refused operation.

For each history:
1. open A = the document in a fresh store (the replay initializer, not only `parse_document_pack`);
2. open B = the rescue;
3. **every exported file of A and B is byte-equal** (pack, JSON, one lossy format), except the document identity;
4. B has no edit, transition or conflict, and the input bytes are unchanged.

Then:
- the same history repeated past 8,192: A refuses, B opens, and B's content equals the parse of the same pair;
- teeth: a stored-order replay of the merged and superseded cases must **differ**;
- cancel at every step publishes nothing;
- independent twin: order, visibility and supersede rules in Python or TypeScript over the same fixture, on a small toy model.

## 4. Can the same code serve the history fold (design step 6)?

**The replay yes, the cut no.**
- Shared: "content of (genesis, events) = what the load produces". The fold's genesis' is the load of (genesis, head); no second replay (`design-history-fold.md`, "Pure part").
- Not shared: the fold keeps a tail that must go on working, so it needs a cut in **effective** order, moved back for gestures, checkpoints, redoable edits, open conflicts and records with targets on both sides, restricted transitions, and a record of folded ids. The rescue is the case "cut = end", where nothing survives and none of these rules applies.
- Do not build the fold on stored order either.
- Worth writing once: a function `(HistoryLog, progress) → (content, fold)` as a stepped job. The rescue encodes `content`; `split_history` calls it on the head.

## 5. Size (guess)

| Piece | Files | Lines, with tests |
|---|---|---|
| apply the existing copy patch (compile, fix) | 31, written | - |
| stepped job over the paged load, progress, cancel, EN/DE | ~12 | ~900 |
| other open paths (kept document, folder, hub: new identity, never written back) | ~8 | ~500 |
| members | ~5 | ~350 |
| law, fixture, twin | ~5 | ~700 |

## 6. Risks
- The guest's turn and memory budget for a very large history is unmeasured. Measure first (`history-open-measure-1223.md`).
- A stored file whose live state differed from its load (dependency versus HLC order, or a Merge-policy replay) is rescued as the **load** shows it. This is also what reopening it below the limit shows.
- Only the shown line and head survive. Other branches, checkpoints and open conflicts are gone; the notice should say so (EN, DE).
- Several users: the copy is a new document. Others do not follow, and edits they have not sent stay in the old one.
- A saved head may carry a snapshot, but it can be missing or stale; the rescue replays and ignores it.
- The patch's Rust law builds history records by hand and has never run.

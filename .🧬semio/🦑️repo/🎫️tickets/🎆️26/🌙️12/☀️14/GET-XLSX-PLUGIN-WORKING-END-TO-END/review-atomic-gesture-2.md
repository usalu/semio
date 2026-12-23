# Review 2 of the atomic-gesture stage: store engine, one-item, command, composition, vcs, store tests (2026-12-23)

Nothing was compiled. Verified by running: `rustfmt` parses copies of the six edited Rust files (nightly-2026-07-20,
exit 0, `mod` lines commented out in the copies); `.venv/bin/python -I` of `🧪️atomic-gesture/🐍️.py` (256 delivery
orders, 3 undo histories agree) and `🧪️replica-convergence/🐍️.py` (agrees). Everything else is from reading.

Paths are below `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`, in `Z/atomic-gesture/tree`.

## Fixed

| file:line | wrong | fix |
|---|---|---|
| `⚙️engine/📥️lifted/🏪️store/📑️delegating-operations-and-publication/🦀️.rs` (~323) | 34 `ArtifactStore` delegates (`insert_transition`, `reproject`, `tail_step`, `admit_prefix_snapshots`, `commit_open_transaction`, `prospective_fold`, `absorb_merge_report`, `edit_lane`, ...) were gone while their callers stayed. `Z`'s 23:18 backup still had them | restored from live; the file now differs from live only by the intended changes |
| `⚙️engine/🧱️store-components/📥️lifted/🏪️store/📒️store-log-operations/🦀️.rs` `edit_verdict` | scanned all applied ids before looking at messages; a fold that rejudges the history made `settle_conflicts` quadratic (100,000 edits) | messages are checked first |
| `⚙️engine/📥️lifted/🏪️store/🦀️.rs:11` | `HashMap` import unused after `edits_for_ids` left | removed |
| `⚙️engine/🧳️bundle/🦀️.rs` | imports `ActorId`, `ArtifactId`, `SchemaId` unused after the quarantine code left | removed |
| `🔄️sync/🧪️tests/🥧️bin-2/🦀️.rs` | the two new law files were in no crate | staged and registered; `registration.md` updated |
| `🧪️tests/🌈️bin-03/🔬️unit/📚️batch-publication-and-stamped-clock-laws/🦀️.rs:140` | asserted the old member ids `{id}#0`, `{id}#1` | `{id}#0/2`, `{id}#1/2` (file newly staged) |

## The two size checks

They agree and limit different things. `admit_sync` (`🎮️one-item`) is the only decider of what travels
(operation 252 KiB, gesture 960 KiB, 8192 target segments). `CANONICAL_EDIT_MAXIMUM_BYTES` (16 MiB) limits one
recorded edit; `replay_mutations` runs `admit_sync` before live's check and the plugin runs it before a batch, so a
gesture meets the smaller limit first and only a sole asset operation reaches 16 MiB. Both answer `sync.edit-too-large`.

## Doubts (not changed)

| doubt | what would decide it |
|---|---|
| 16 MiB is decided twice for itself: live's estimate in `apply_command` (JSON of forwards and inverses plus 512 per operation) and the canonical seal on the batch route. The estimate can refuse what the seal accepts | one asset edit just below 16 MiB on both routes |
| `commit_ready_remote_batch` scans the history once per released edit (duplicate check, `declare_edit_ids`): fine for one edit, costly when a long waiting chain is released at once | release of thousands of edits into a 100,000-edit document |
| `edit_verdict` stays linear per warned edit | a document with very many warned edits |
| A gesture operation that is not `sync_bounded` and over the 256 KiB payload limit per envelope passes `admit_sync` | hub refusal of such a batch |

## Second pass: built after the review (for the next reviewer)

Laws first, then code. Not compiled.

| item | built | law |
|---|---|---|
| running totals | `ArtifactStoreSyncLoad {operations, bytes, segments}` on `OpenToolTransaction.load`; `admit_sync(transaction, held, recorded, added)` answers the new load and reads `recorded` only for a sole operation it never encoded; a refused tick stores nothing, abort drops it, lift and restore carry it. Undo is refused while a transaction is open, so nothing else shrinks the edit | `🧪️gesture-travel/🦀️.rs` (ticks, abort, "never read again"), corpus `transaction`, TypeScript recount oracle |
| store checks batches | the bundle's `PreflightingCommit` calls `admit_sync` for every batched publication, once (`ArtifactStoreBatchStage.sync_load`), new or amending. The plugin's `for_gesture_iter` keeps its early call of the same function | `bin-03` `…refuses_a_gesture_too_large_to_travel` |
| records at load | `StoreOwners::settle_loaded_conflicts`, called by construction and reload, only for message-bearing edits no saved record names | `atomic-gesture` `a_loaded_log_derives_its_missing_records_and_keeps_dismissed_ones` |
| kind independent of policy | possible without touching the document, because the fold alone says whether an edit was refused: `edit_verdict` is `refuses_successor` over its messages. `MergeReport.accepted` still follows the policy | replica and atomic laws, both Python models; `bin-03` modify-vs-delete and the `spr` testkit law now expect `Quarantined` under `LaissezFaire` |

Judgement calls to check:

- An original-media transaction (`…#original-media`) is exempt inside `admit_sync`: it travels as its own 2 MiB atomic frame, and the store check would otherwise hold it to 960 KiB.
- A record that cannot be built during construction is left out without an error (a failed construction at that point would drop a half-built store). Reload propagates the error.
- Stores adopted from an initialization runtime (`from_initialized_runtime_with_owners`: config hydration, hub GIS inference) derive nothing: that adoption is documented as doing no traversal, and that route already refuses a log with a refused operation.
- Dismissals pruned beyond `RESOLVED_CONFLICT_CAP` (512) would come back as open after a load.
- `close_durable_publication` (testing doubles) allows 1,048,576 steps instead of 4,096, for the 2,000-operation law.
- New manifest edge `semio-os-store-command` → `semio-os-store-one-item` (`Cargo.lock` line in `registration.md`).

## When the 34 methods were lost

Between 22 Dec 23:18 (`ag-backup` has them) and 23 Dec 00:01:35 (the file's write time, already without them;
`ag-backup-2` of 00:03 too). The cause is `P/work/A/f8.py` (00:00:57): it replaced `redo_position` and walked backwards
over every line starting with `///` or `#[` after `rstrip()`, which skips blank lines, so it climbed over all one-line
delegates above. No other script in `P/work` that walks backwards this way hit a store file with adjacent one-line items
(`A/f4.py` removes only doc lines).

Other staged store files against `ag-backup` and `ag-backup-2`: no further loss of this kind. Items and lines that are
gone now were replaced on purpose (conflict verb, journaled causal insert, `held_members` map in folder persistence,
`leading_batch`, fault-to-applied gesture rule). This was judged by item names and changed lines, not by re-reading each.

## Read and not read

Read: every hunk of the stage in `🎮️one-item`, the store root and document facade, bundle and atomic ingest, engine live
and core, engine lifted, ledger, vcs errors, cold apply, command schema, codec, text and receiving cursor, text
validation, conflict records, the three new law files and `bin-2`. Searched for every deleted item (saved repo search).

Not read line by line: the older tests of `bin-03`, `bin-04` and `supersede-replay` as rewritten by part C (searched
only for deleted names and old identities), the initialization and sync crates, `🔁️replay` (not in this area). The law
files were checked against helper names and crate dependencies, not every method signature.

## Compile order

1. `semio-framework-replication-mutation`, `-edit`, `-causal`, `-history`, `-conflict`, `semio-framework-replication`,
   `semio-framework-kernel-history`
2. `semio-os-spr`, `semio-os-vcs`
3. store `ledger`, `replay`, `text-io`, `command`, `one-item`, `paged-one-item`
4. `semio-os-store-engine-core`, `-engine-live`, `-engine-bundle`, `-engine-derived`, `-engine-checkpoint-graph`,
   `-engine`, then initialization and sync
5. testing doubles and prelude, `semio-os-store-sync-tests-2` (new laws), other store test crates
6. db, hub, plugin, mcp, renderer

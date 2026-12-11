# FEM store publication batching: digest and item-close advance per funded window (2026-12-10)

Native only (`C:\t\bq`, `-j 4`, no wasm, no browser).

## Change

`advance_apply_batch` (`🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/🦀️.rs`) spent one host-turn item per canonical seal step (digest) and per Box-close step of the item preparation (item-close). Both now chain steps inside one advance, like the retiring fold cursor already did:
- digest (`PreflightingCommit`): up to `DIGEST_RUN_STEPS` (256) seal steps, each its own exactly quoted window (`with_effect`, wide window, narrow fallback) funded by what the unit has not spent (`unspent`), stops when the digest is ready, a step is unfunded or pays nothing; the unit reports one item and the summed bytes.
- item-close (`Preparing`, `item_closing`): up to `ITEM_CLOSE_RUN_STEPS` calls of `spend_item_close_grant` with the unspent grant, stops on `Complete`, a zero step or a refusal (refusal path unchanged).
- the retiring-cursor loop now shares the `unspent` helper.
Hash exactness is untouched: the same seal steps run in the same order, only the turn that runs them changes.

## Before and after (one-mutation original batch, store level; editors, 3D demo)

| | before | after |
| --- | --- | --- |
| store calls to receipt (1 mutation, 64 item grant, 1 MiB copy) | 292 | 210 |
| `PreflightingCommit` calls | 51 | 7 |
| digest advances (editor addNode) | 51 | 3 |
| item-close advances (editor addNode) | 18 | 2 |
| addNode / patchNode / removeSelection settle turns | 19 | 7 |
| same, host turns | 120 | 72 |
| same, items | 1,005 to 1,045 | 542 |
| same, bytes | 591 to 607 KB | 685 KB |
| setCamera settle turns / host turns / items | 47 / 232 / 4,301 | 17 / 112 / 1,123 |

Bytes rise a little (about 90 KB) because the chained windows now copy within the turn grant what they used to defer; the turn count is what the browser latency follows. A batch of 8 and of 16 mutations spends 3 digest advances (independent of N) and 2 item-close advances per mutation.

## Laws (`🏪️store/🧪️tests/🛑️original-batch-abort/🦀️.rs`, package `semio-os-store-original-batch-abort-tests`, 5 passed)
- `a_batched_digest_equals_the_oracle_digest_of_the_committed_edit`: the committed applied digest equals `CursorRevisionAccumulator::edit_digest` of the committed edit (1 mutation), and a 3-mutation batch commits a non-empty digest. (A cross-run equality of two drives is not a law: edit ids and clocks differ per store.)
- `digest_and_item_close_advance_once_per_funded_window`: 1, 8 and 16 mutation batches: digest advances <= 4 (measured 3), item-close advances <= 2 per mutation (measured 2), calls to receipt for 1 mutation <= 240 (measured 210).
- `one_mutation_original_batch_publication_phase_census` now prints phase calls and the branch table; `census_run` is the shared drive.
- Editors, `command_cost::` (3D and 2D): profile plus 3 laws pass at the existing ceilings (set by a peer to measured +15 percent: setCamera 20 turns / 130 host turns / 1,300 items; edit 8 / 83 / 630), no ceiling lowered. The fifth law in each editor, `an_interaction_verb_answers_in_its_dispatch_turn_without_a_job` (selectAll: 73 host turns vs ceiling 8), belongs to the peer working on inline execution of bounded commands and fails independent of this change.

## Files
- `C:/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/🦀️.rs`
- `C:/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🛑️original-batch-abort/🦀️.rs` and its `📦️packages/🦀️rust/Cargo.toml` (deps `semio-os-store-engine-bundle`, `semio-os-store-ledger`)
- Ticket input: `bq-test.sh`.

## Remaining
Fold (18 advances) and the 166 preparation advances of the store-level census chain the same way and are the next lever; the worker-pool round trips and retirement leaf are the peers' topics.

READY FOR WASM

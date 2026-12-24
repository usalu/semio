# History id check without the square (2026-12-23)

Patches: `history-id-check-frozen-1223.patch` (for `~/.frz/bim`), `history-id-check-live-1223.patch` (for live). O = `🧰️framework/🛍️products/💻️os/🔨️modules`, H = O`/📡️spr/📜️history`.

**State: written by reading. Not compiled, no Rust test has run.** What did run: the Python reference against the fixture (10 cases), a scratch port of the Rust algorithm against that reference and 1,500 random trees with the balance checked, `rustfmt` as a parse check, `git apply --check` (see the end). Marks: (C) calculated from code, (P) computed in Python, (G) guess. Nothing here is measured.

## In short
- Each id is checked against about one earlier id instead of all of them. 20,000 edits: about 3 index steps per edit (P) instead of 10,000 on average.
- A hostile file full of 11-byte records needs about 9.4 index steps per record, the same at 12,500 and at 760,000 records (P).
- **This patch alone does not make 20,000 edits open.** The causal seed holds 8,192 identities and refuses more (C). See "Walls behind this one".
- Two more squares on the opening path are fixed with it: backwards reads of the edit ledger, and in live the scan for the history head.

## Design
New file: H`/🛬️decode/📋️records/🌳️identity/🦀️.rs`, `RetainedHistoryIdentityIndex`. The decoder owns three, one per kind, so an edit and a transition may still share an id.

1. **Buckets.** An FNV-1a digest of the id selects one of 32 buckets per started 16 KiB of history. The number follows from the file size, so there is never a rehash. Buckets are laid down once, one page or block per step, when the first record of that kind arrives.
2. **A balanced tree per bucket** (AVL), ordered by length, then by all bytes. A node is 12 bytes: two links and a lean. Node n is record n, so no id is copied and no key is stored.
3. **One step, one action:** a page, a block, one piece of the digest, one comparison with one earlier record (as many bytes as the grant pays for), or one change of at most four nodes.
4. **Order of refusals is unchanged:** blank id, missing metadata, repeated id ("original History repeats authoritative identity"), then the transition payload.

### Why this and not something else
| Choice | Reason |
| --- | --- |
| Index, not batched comparisons | the review requires it, and 760,000 tiny records would still be 2.9e11 comparisons |
| No keyed hash | the guest has no secret an attacker could not know, and a fixed key is none. So this is the second option of the task: buckets with a fallback. Ids chosen to share a bucket cost the height of that tree, at most 1.44 log2(n): 29 comparisons at 760,000. Without chosen collisions the work is linear; with them it is n log n, never a square |
| Equality | only on all bytes. The digest never decides. The fixture holds a real pair with equal 64-bit FNV-1a digests |
| Not `HistoryFoldIndex` (the fold's AVL) | owns a copy of every key, compares a whole search in one step, about 100 bytes a node |
| Not `RetainedOrderedMap` | dense pages: an insertion in the middle moves everything behind it |
| Not the store's message ledger index | fixed 8,192 slots, linear probing, collisions are a square again |
| `PagedList` reused | pages of 1,536 and 1,024 bytes, reservation and release already funded and receipted |

## Accounting
- Every page is quoted by `demands` and reserved by `reserve_one_funded` in the same step, then answered through receipt, `accept` and `publish`, like the edit list beside it. Largest request: 1,536 bytes; the guest ceiling is 65,536.
- Release: one block or one page per step, in phase 10 before the lists are handed over, and in `close_result` before anything else the decoder owns itself. `children_empty`, `terminal_is_empty` and both Drop asserts include it.
- One step claims one unit of work, the same as its neighbours, so no caller with a small remainder can be refused by it.
- **The cumulative ceiling.** The decode ledger only ever adds up: 16 MiB for an archive, 8 MiB for a member. Without care the index would take room from the records, and a document near that ceiling would stop opening. `retained_history_receiving_ceiling` widens the ceiling by the most the index can request. It is used in `RetainedHistoryDecode::new` and `MemberHistoryReceiving::new`. The window pair has no cumulative ceiling, only per-turn grants.
- Size (native, P): 15.4 bytes per record, buckets included, for the tiniest records. 760,000 records of an 8 MiB file: 11.7 MB, released before the head and the model are read. 20,000 edits of 500 bytes: about 0.4 MB.

## Further squares and scans on the opening path
| Place | Growth | Effect | Here |
| --- | --- | --- | --- |
| O`/🌿️vcs/🗃️history-ledger`, `seek_slot`: a read before the remembered position walked from the front. `step_adopt_inverse` reads backwards | replayed edits² / 2 links | 2e8 links at 20,000, not charged to any turn | **fixed**: walks back from the remembered position |
| Live only: `HeadScan::of` hashed the whole chain again for every edit | 16 bytes × edits² | 6.4 GB of BLAKE3 at 20,000 edits in one step | **fixed**: keeps the links, hashes one prefix when a head asks |
| `MutationDag::validate_seed` (F`/📡️replication/🔗️causal`): compares with every applied id | ids², capped at 8,192 | up to 3.3e7 string compares, called twice per id in the store replacement | list: needs an index in the DAG |
| `🔁️replay/⏩️replay-owned-state-operations`, `reserve_output!`: grows three lists by one entry each time | edits² bytes | about 160 bytes × n² / 2 copied natively: 32 GB at 20,000 where the allocator must move | list: needs paged lists |
| `fold_commit`: every checkpoint copies all change ids of its parent | commits² | time and memory; small with few commits | list |
| `fold_repin`: scans every checkpoint id | repins × commits | small | list |
| Transition payload, `Supersede`: each target against earlier ones of the same payload | targets², at most 128 | bounded, harmless | none needed |
| `RetainedHistoryRecords` (transitions, conflicts): one contiguous, doubling list | linear, but one block | above 64 KiB once it grows past 256 records; see walls | list: `HistoryLog` stores `Vec` |
| `commit_ready_remote_batch`, `ingest`: `find_near` for an unknown id scans all edits | merged × known edits | pair merge and hub batches, not a plain open | list |
| `order_ledger_as` | changes² when the order differs | reprojection, not a plain open | list |
| `print_document_spr`: `.any` over all edits per message entry | entries × edits | saving. The line below it answers the same question | list |

Read and found linear or logarithmic: `prior` in the edit and conflict decoders (one ranked read per reference), frame verification, dictionary, edit, change and mutation lookups of the hydration, the fold's own lookups, `decode_history`.

## Walls behind this one (C, to be confirmed by the measurement)
1. **8,192 identities:** `MUTATION_DAG_CAPACITY`. The store replacement seeds every edit id and every operation id that differs from it. Beyond that the open is refused ("original causal identity is duplicate or outside its declaration"). An edit with one operation shares its id with it (`stamp_primary_operation_identity`), so it counts once; an edit with n > 1 operations counts n + 1 times.
   - **It also stops editing** (read in code, not run): `prepare_original_outgoing` seeds the operation ids of every new edit into the same set, and nothing but a withdrawn operation (`forget_applied`) leaves it. The 8,193rd operation of a document is refused with "original causal seed capacity is exhausted". Undo does not free a place.
   - **Opening can fail before editing does:** opening counts edit ids and operation ids, editing only operation ids. A document with many gestures of several operations can be saved and then not opened. The save guard measures bytes and does not see this.
   - The constant is the same in the sealed state and in live. **The stage `Z/atomic-gesture` of g1-m11 (XLSX ticket 26/12/14, not compiled) says it removes the limit.** Use that; no second solution here. A larger constant alone is no way out: slots are numbered in 16 bits and each seed is compared with all earlier ones.
2. **Replay lists** (members and the store target): one entry of `rebased_inverse` is about 88 bytes natively. From about 11,900 replayed edits a step needs more than the 1 MiB copy grant and the replay waits for ever.
3. **Transitions:** the list doubles in one block. When it grows past 8,192 entries, releasing the old block needs more than the 1 MiB release grant, and the decode waits for ever.

## The head in one turn (`verified_history_head`, live only)
Not changed here, measured as three phases. A stepped version needs:
1. **No copy.** `HeadScan` reads frames through `RetainedWireByteSource` with a cursor (offset, open frame, incremental hasher) instead of a contiguous slice.
2. **State that survives turns:** links and prefixes in paged lists, with quotes, receipts, close and cancel. They are 32 bytes per frame. Better: the head sits near the end and names the number of edits it covers, so a first pass finds it and a second pass keeps one running hash and needs no lists at all.
3. **Or reuse the decoder.** It already reads every frame. It could hand out the chain hash at each edit, and the separate scan disappears.
4. **The snapshot** decoded by the stepped Pack receiver that the parent pack uses, not by `decode_pack`.
5. A phase of its own in the archive load, so progress, cancel and the document check apply. Any refusal falls back to replay, as today.

## Tests
| Law | Where |
| --- | --- |
| actions, comparisons, pages, repeated positions equal the reference; every axis denied; closed at any action | `🌳️identity/🧪️tests/🦀️.rs`, fixture `🧫️fixtures/🔣️.json`, reference `🐍️.py` |
| 12,500 to 100,000 tiny records: at most 12 actions and 18 bytes a record, doubling costs at most 2.1 times | same; ignored test for the 8 and 32 MiB maximum (760,000 and 3,050,000) |
| steps for 500, 1,000, 2,000, 4,000 records of each kind; same value as encoded; repeated at first, middle, last; equal digests; kinds apart; abandoned at 40 places | H`/🧪️tests/🔬️unit/🌳️identity-index/🦀️.rs` |
| ledger reads in every direction | O`/🌿️vcs/🗃️history-ledger/seek-tests.rs` |

The existing fixtures (sample log, corpus with `duplicate-edit`, head records) stay as they are and cover "same history, same value".

## Commands
Run from the root of the patched tree.

```
python3 -I "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/📋️records/🌳️identity/🧪️tests/🐍️.py"
repo cargo --lang=en --store=shared --configuration=prototype -- test --locked -p semio-os-history-record-decode-tests -p semio-os-history-file-decode-tests -p semio-os-history -p semio-os-vcs
repo cargo --lang=en --store=shared --configuration=prototype -- test --locked -p semio-plugin-tests-11-2 a_childless_whole_document_archive
```
Measurements (ignored tests):
```
repo cargo --lang=en --store=shared --configuration=prototype -- test --locked -p semio-os-history-record-decode-tests identity_index_measures -- --ignored --nocapture
repo cargo --lang=en --store=shared --configuration=prototype -- test --locked -p semio-os-history retained_history_decode_measures -- --ignored --nocapture
repo cargo --lang=en --store=shared --configuration=prototype -- test --locked -p semio-plugin-tests-11-2 a_long_history_opens -- --ignored --nocapture --test-threads=1
```

### Reading the measurement
- The second prints steps, time and heap for frames and digests, edit decode, id text, id check, transitions and publication. The id check should stay near 3 steps an edit at all three sizes.
- The third opens the pair through the real paged load: receive, admission, history, every hydration phase by name, store replacement; in live also `head: collect`, `head: scan and bind`, `head: decode the snapshot`.
- Each row ends with **bytes per archive byte**: the most heap above the start during that phase. The largest row is the factor for the check at `Begin`, for native. The guest differs: 32-bit pointers, and `memory.size` never shrinks.
- 10,000 and 20,000 edits are expected to end in a refusal (wall 1). The rows before it are printed and valid. The numbers come from an unoptimised build: compare them with each other, not with the product.

### In the wasm guest
No route exists that runs these tests in a guest. What exists: a plugin guest prints `guest linear memory turn=… bytes=…` once a turn when `SEMIO_RUNTIME_DIAGNOSTICS=1` is set in its environment. With the built BIM guest and a long BIM document that gives memory and time per turn, not per phase.
The smallest route for the same test: the `semio-os-history` test has no host needs, so build it for `wasm32-wasip2` and run it with a WASI runner set as `CARGO_TARGET_WASM32_WASIP2_RUNNER`. Both measuring tests already print `memory.size` when compiled for wasm. No runner is installed on this machine and I have not checked that the test dependencies build for that target.

## Checks of the patches
- Frozen: applies to `~/.frz/bim`. Also applied last and first in a rebuilt state before 0a, with 0a to 0e and 1 to 6 in order. No file is shared with them.
- Live: applies to `~/.frz/live-1223` and to `/Users/ueli/Documents/semio`.
- The two differ in the head scan, the head phase of the measuring test and context lines.
- No dependency, lock file or grant constant changes.

## Look at these first when it is compiled
1. `effect.nested(child)` and the grant in the receipt: `accept` refuses a receipt whose grant is not exactly `child`. Written like the edit list next to it.
2. `original_history_source_native_assembles_…` in `semio-os-history-file-decode-tests`: it denies every axis of every step and compares real allocations with receipts. It is the best single check of the accounting.
3. `retained_history_decode_owns_nothing_…` compares requested with released bytes of the whole thread. A lazily filled cache elsewhere would fail it without a fault in the index.

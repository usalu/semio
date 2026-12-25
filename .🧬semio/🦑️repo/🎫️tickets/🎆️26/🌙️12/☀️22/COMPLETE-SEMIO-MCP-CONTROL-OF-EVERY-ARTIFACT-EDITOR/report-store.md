## State and next step (2026-12-23 23:35)

**Nothing of the changes below is compiled or run.** The paths are relative to the repo; `$T` is this ticket folder.

### `.cache/native-mcp/store-combined` (candidate for the second plugin build)
Source of the night's build plus, in any order, each with `--root <tree>` and `--check`:
1. `$T/decode-batch/apply.py`: `DecodeParent` steps the history decoder in batches (maintenance ladder, fixture `history-decode-batch.json`, four laws).
2. `$T/runtime-ledger/apply.py` (runtime agent).
3. `$T/runtime-batch/apply.py` (runtime agent).

### Check requests (`$T/🗑️generated/editors/check-request/`, run by the integrator in the gaps of the plugin build; results in `wave-status.txt`)
- `10` check `semio-plugin`; `11` test filter `history_decode_batch`; `12` test `semio-plugin-ownership`; `13` test `semio-framework-job-return-budget` with manifest `<clone>/🧰️framework/Cargo.toml` (that crate belongs to the framework workspace only).

### When they come back
- **Red:** fix in `store-combined` AND in the script that made the change (`decode-batch/apply.py`, `law.rs`; runtime parts: send the errors to agent a0e1a022340d7aec3), then write the request file again with the same number.
- **Green:** tell the coordinator. Into the second build: apply the three scripts to the live tree (`--root /Users/ueli/Documents/semio`, the default for decode-batch; `--check` first), then the integrator syncs live to the build source. Then rebuild note and open the documents with 0, 1, 6 and 7 edits: same content, compare load units and seconds.
- A first compile error to expect: paths used by the law module (`protocol::…`, `serde_json`).

### `.cache/native-mcp/store-b` (design B, not for tonight)
- `$T/head-v2/apply.py`: head state v2 (revision chain of a 16-edit horizon, fold version 2), law.
- `$T/sparse-window/apply.py`: history window in the spr history crate: load input, fetch, save from a sparse owner, `history.edit-damaged` / `history.moved`, law.

### Applied to the live tree tonight (parse-checked only, for gateway builds)
`head-reload-fix.py`, `head-on-load-apply.py`, `head-on-load-laws.py`, `load-line.py`.

# 🏪️ Store failures and the load history

`S/` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`. Every change below is in the live tree and in the build copy.

## Store tests (`semio-os-store-tests-03`, unit binary, 63 tests, each run alone with a 30 s limit)

| State | Pass | Fail | Hang |
|---|---|---|---|
| Start of this work (`invoked_turn` fixes never compiled) | 46 | 13 | 4 |
| Build 4 (first fixes) | 52 | 7 | 4 |
| After the last edits | not compiled | | |

`batch_receipt` (1 test) passed.

## Root causes

The suspicion about retiring a folded batch item (`⚙️engine/🧳️bundle/🦀️.rs`) was wrong: that loop progresses.

1. **Endless loops (4 hangs, also the latest-wins failure).** A preparation frame needs 14992 bytes of capacity for its birth, the tests grant 4096, and the store answered `Blocked` forever. Product bug: a demand above the turn ceiling is now a typed `PreparationRefused` (capacity, and birth copy bytes).
2. **200-mutation gesture never published.** The fold reserved one diagnostic row per admitted item (200 × 1528 = 305600 bytes) even without a single message; the same turn grant may release only 262144, so the empty backing could never be freed. Product bug: rows are reserved only when there are messages, and a reservation the release grant cannot return is refused with `TooLarge`.
3. **`blocked_here` reported its own line**, not the caller's (`Location::caller()` inside a closure). Product fix in the diagnostics.
4. **Outdated test code.**
   - `invoked_turn`: the authoring wallet widens `maximum_items: 0` to 1; the helper now narrows items back.
   - `close_durable_publication` closed with 4096 copy bytes a publication that needs 7744 and was driven with 16384.
   - Transient publications now read their base through a tracked lease, so the store's returned reads must be pumped before the displaced root is gone and before the store drops. Three tests did not.
   - The ephemeral close helper stopped after 64 turns; closing the displaced owned root takes about 100. It now allows 4096 and asserts that every funded turn advances.
5. **Inline 4096-byte capacity grants** in five tests (single retry, three stamped-clock laws, digest helper) cannot birth the frame. They now use the shared `batch_turn_grant()`. None of these tests asserts anything about the budget; their loops now panic on a refusal instead of spinning.

## Open product bug: preparation frames above the declared turn grants

Measured from the constants the compiled `begin_demand` returns (build 4 unit binary, `otool`):

| Preparation | Frame bytes | Declared grant (copy / capacity) |
|---|---|---|
| `RetainedClonePreparation` (production), demo snapshot | 20064 | lifecycle fixture: 4096 / 65536 |
| `RetainedClonePreparation` (production), retained text | 20176 | same |
| `DemoOneItemPreparation` (test double) | 14992 | latest-wins fixture: 4096 / 4096 |

The double is not larger than production, so this is a product bug, and the fixtures are unchanged. It is **not fixed**. A birth costs `request + frame` copy bytes because the frame is built by value. Boxing the whole state once and building it in place would fit the lifecycle fixture (20 KB capacity is below 65536), but not the 4096-byte capacity of latest-wins; that one needs the frame's parts (source and mutation admissions, the controlled retirements, the factory authority) boxed separately, each with its own capacity receipt and release on close. That changes the exact allocation accounting that the lifecycle laws observe, so it was not written without a compiler in reach. `store-run.sh` prints the field sizes of the frames (`store-run-type-sizes.txt`) as the basis. The four laws stay failing with the typed refusal.

## Load history (staged steps 1-4)

- Applied to the live tree (`apply.py`) and the copy (`apply-copy.py`); every file checks "applied".
- It was first copied into the build copy while another build was compiling and broke that build once.
- Python oracles (`history-transition`, `kept-document`): exit 0.
- TypeScript: transition payload law 1/1 (`repo test-file`); replication in-source Vitest in the copy 20/22. The two failures are envelope trailing-flag laws (`document-backbone-envelope-batch`, `transaction-ref`), in code the load change does not touch; not run against the previous state.
- `history-load` and `history-transition` TypeScript files have no `repo test-file` runner of their own; they run through the replication Vitest above.

### Documents with child artifacts

New law `an_undone_load_restores_member_and_checkpoints_of_a_composed_document` (`plugin-tests-16`, part 3, fixture `🔣️.json` beside it): parent and one member, checkpoint, further edits, load a childless document, undo, check out the checkpoint from before the load; parent and member are asserted at each end. Not run yet.

A member export that suspends still refuses the load with `document.load.history-suspended`. The message now names the member (identity and kind) and says to let it finish or close it and load again, in English and German (`kept_document_suspended_message`, law in the `kept-document` tests). No member store in the tree suspends today, so only the message is tested, not the refusal path itself.

### The two failing replication envelope laws

An unfinished change of machine `g1-m18`: it added `references` as trailing flag bit 3 to the envelope codec (`🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🟦️.ts` at 1797967892876 and its Rust twin) but the neutral laws still use flag 8 as the unknown one, so the decoder now reads a string there and reports `truncated`. Stale places: `🧪️tests/🧪️transaction-ref/🟦️.ts`, `🔗️causal/🧪️tests/🧫️fixtures/🧮️document-backbone-batch-v1/🔣️.json` row `trailing-flags-invalid`, and `🔗️causal/🧪️tests/🔬️unit/public.rs` line 215. The first unassigned flag is now 16. Not edited.

## Last build

**Not run.** The last compiled state is build 4 (52 / 7 / 4). After it came: the lazy diagnostic reservation, the ephemeral helper bound (the transient pumping was already in build 4), the grant and refusal changes of the five batch tests, and load-history steps 1-4 with their `kept-document` test.

Partial compile evidence for the load history, from another run (`native-gateway-tests.log`, 04:50): replication, store text IO, `semio-plugin-instance-{children,typed-ops,members,app}`, `semio-plugin` (lib), `semio-os-mcp-workspace` and `semio-os-mcp` (lib and lib test, which holds the new history law) compiled without errors. That run stopped on test errors in `semio-os-mcp-http-transport`, so no test ran. The store tests, the `kept-document` test, `semio-plugin-tests-11-2`, `-14-2`, the remodel editor test and the MCP history law have not run.

Queued as one turn, `store-run.sh` (replaces the earlier queued build): it builds `semio-os-store-tests-03`, the replication history and history decode tests, `semio-plugin-tests-11-2`, `-16` and `semio-os-mcp`, then runs the store tests and the load-history laws each under a 60 s limit into `🗑️generated/shared/store-run-tests.txt`, and prints the frame sizes. Not run by it: `semio-plugin-tests-14-2` and the remodel editor test of step 3.

```sh
NATIVE_FIRST=1 NATIVE_MEMORY=2600 sh "$T/native-cargo.sh" --hold sh "$T/store-run.sh"
```

A hang or a failure beyond the four frame-size laws is new.

## Files

- `S/⚙️engine/🧳️bundle/🦀️.rs`
- `S/⚙️engine/🧱️store-components/📥️lifted/🏪️store/📬️store-owners-batch-fold-and-history/🦀️.rs`
- `S/🧪️testing/🎭️doubles/🗄️store/🦀️.rs`
- `S/🧪️tests/🌈️bin-03/🔬️unit/{♻️retained-clone-preparation-lifecycle-laws, 📚️batch-publication-and-stamped-clock-laws, 💨️ephemeral-one-item-publication-laws}/🦀️.rs`
- The files of staged steps 1-4 (`staged-load-history/steps.json`)
- `S/🚪️io/📝️text/{🦀️.rs, 📥️kept-document/🦀️.rs}`, `S/🧪️tests/🌈️bin-03/🧪️tests/📥️kept-document/🦀️.rs`
- `🔌️plugin/🧵️instance/🪆️children/📥️staging/🧵️instance-root/🦀️.rs`, `🔌️plugin/🧪️tests/…part-3/🧷️composed-checkpoint-commit/{🦀️.rs, 🔣️.json}`
- Ticket: `store-run.sh`, `store-run-tests.py`
- The temporary probes are removed from the copy.

## Gateway retention failures (six, handed over later)

Not one cause. Three are fixed in the live tree, none of them compiled or run; `store-run.sh` applies them to the copy at its queue turn (`store-apply-1.py`, `-2.py`) and tests them.

| Test | Cause | State |
|---|---|---|
| `past_reads_report_progress_and_stop_when_cancelled` | `HistoryLog::fold` quoted capacity, release and depth for retiring its fold owners but granted a fixed 4096 copy bytes, so a larger owner was denied forever. A user reading a past version hits this. It now grants the quoted copy demand. | fixed |
| `canonical_pair_validation_matches_independent_json_oracle` | `parse_decoded_document_spr_observed` decoded the genesis pack after building the edit ledger; an invalid pack dropped the ledger unretired. The pack is decoded first. | fixed |
| `actual_probe_cursor_matches_json_oracle…` | `ProbeReceivingRetirement` quoted one unit of work, but a close turn spends one itself and then needs its child's, so the child was never funded. It quotes both. | fixed |
| `original_probe_pack_receiving_retains_every_cancelled_owner…` | `original failure storage exceeds its retirement grant` (`🌱️value/🛬️decode/♻️retirement`): demand and granted capacity are not printed. | open |
| `…guest_input_slot_canceled_body_retains_receiving_owner` | `encoder retirement exceeds original physical grant` against the fixture's cumulative close stock (1024 items, 256 KiB copy); which amount falls short is not known. | open |
| `elapsed_projection_fence_keeps_owned_output_for_paid_retirement` | the caller's close is blocked on a shared cancel-token alias that is never returned. | open |

The three open ones look unrelated to each other and to the guest pump's `cleanup items exceed operation currency`. Capacity-overflow exits of `parse_decoded_document_spr_observed` (history longer than the ledger) still drop the other ledger unretired.

### The three open ones: can a user reach them?

| Test | Reachable by a user? | Finding |
|---|---|---|
| `elapsed_projection_fence_keeps_owned_output_for_paid_retirement` | no | The law itself holds a clone of its caller's cancel token when it retires the caller. It now hands the clone back with `return_alias` (`store-apply-4.py`, live and at queue turn). Not run. |
| `original_probe_pack_receiving_retains_every_cancelled_owner…` | only through probe documents (the diagnostic kind); the failure-node refill that refuses is shared decode retirement, so other kinds are not ruled out | amounts unknown until the probe print below |
| `…guest_input_slot_canceled_body_retains_receiving_owner` | yes in principle: cancelling a SQLite import of a plugin document goes through `guest_sqlite_import`; whether the production close grant is large enough is not known | amounts unknown until the probe print below |

No fixture was changed. For the last two, `store-run.sh` adds a temporary print of the demanded and granted amounts to the build copy (`store-apply-3.py add`), runs the two tests, and removes it again. Only after that can "fixture too small" be told apart from a product fault.

## Head snapshot in the saved pair (step 0 and draft of step 1)

- Fold path read: the semantic fold indexes with AVL trees; no pass is quadratic by reading. Its cost per edit is many cooperative actions, and with the law's one-item grant each action is one unit. Two repeated passes removed (live only, parse-checked, not compiled): the history fold runner built an operation→edit index even with no quarantined conflict; the causal fold kept edit ids twice (`identities` and `edit_lookup`). Linearity is asserted by `load_units_per_phase_of_a_saved_pair` (`foldPerEditGrowthBound`), not yet run in this form.
- Draft of the head record: `📡️spr/📜️history/🧬️schema/📇️head/🔣️.json` (carries history hash, cursor, snapshot, fold), rows in `🧪️tests/🧫️fixtures/📇️head-record/🔣️.json` (no reader of either yet).
- Failing law: `opening_a_saved_pair_costs_nearly_the_same_for_any_history_length` (live only).

## Item grant of the opening path (read, not measured)

- Guest: `MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance` grants 4,096 items (`🔌️plugin/🏇️mounted-owner/🦀️.rs:59`). The ladder unit step clamps ordinary units to 1 item (`…/🏁️close-maintenance/🪜️maintenance-ladder/🦀️.rs:219`) but hands stages 0, 7, 14 and 24 (24 = document load) the pass loan unclamped; `original_composed_lifecycle_step` forwards it to `hydration.step`.
- Limits: pass slice 8 ms with 64 assured items (`🚦️archive-stall-policy/🦀️.rs:10,14`), 16 MiB capacity, 1 MiB release, cancellation and yield checked every step.
- One ladder unit is not one host turn; a pass repeats units until the slice or grant ends. Only the Fold phase batches actions inside one step (up to 1,024). No grant change made.
- Native `store_from_pair` uses the cold parse path, without this grant.
- The load-units law now measures `oneItem` and `production` grants.

## Head record, binding layer (step 1a; live only, parse-checked, not compiled)

- `REC_HEAD` 0x46 (non-critical; the retained decoder skips it): `format | history hash | state hash | state`. The history hash is the chain hash a commit would carry at that point, so it covers every earlier byte.
- `encode_history_sealed`, `HistoryAppender::append_head` (the append-only save), `history_head` → `Absent | Stale | Corrupt | Current(state)`, `SprWriter::pending_chain_hash`.
- Law `a_history_head_is_current_only_for_the_exact_records_it_was_made_from`, rows in `🧫️fixtures/📇️head-record`.
- Missing: the store's `state` encoding (snapshot, cursor, fold), writing it on save, opening from it with full replay as fallback, the property test, the TypeScript twin. The draft JSON schema under `🧬️schema/📇️head` describes that state.

## Head snapshot, step 1 (live only)

Written: (1) state = `position JSON (cursor, changes, checkpoints, alternatives) + snapshot pack` (`🚪️io/📝️text/📇️head`); (2) `ArtifactStore::snapshot_pack`, the codec-factory applies/replays and the plugin's `document_pack`/files save seal it; no head with an open transaction, a pending re-projection or any supersession; a head that cannot be made is left out; (3) `store_from_pair` opens by a current head (`parse_decoded_document_spr_headed`, `ArtifactStore::open_settled`): no fold, no replay; absent, stale, corrupt or unreadable: replay, log line only for corrupt/unreadable; (4) property test `opening_by_head_equals_opening_by_replay_for_random_histories`; (5) TypeScript reader `📜️history/📇️head/🟦️.ts`, its law 9/9 passed (`repo test-file`, @noble/hashes BLAKE3). Rust: parse-checked only; one `check` turn queued (`head-check.sh`).

What an opening by head loads later: nothing. Every edit is still decoded at open (forwards, persisted inverses, metadata), so undo, redo, checkout and past reads work at their usual cost.

Not covered:
- The guest/plugin open (`RetainedPersistedDocumentHydration`) does not read the head yet; it skips the record. This is the path of the 40 s load.
- Decoding per edit is not skipped (lazy history, the earlier "step 3").
- A torn or appended tail leaves the head stale, so that open replays.
- No Rust-written golden bytes shared with the TypeScript reader yet.
- Callers printing from a bare envelope (no live store) write no head.

## Head format revised: written at points, later events allowed

- Payload: `1 | edits u64 LE | transitions u64 LE | binding | state hash | state`; binding = BLAKE3 over the chain hash after the last covered edit record, the covered transition payload hashes and every composition/conflict/viewer payload hash (`head_binding`).
- `history_head` → `Current { state, edits, transitions, later_edits, later_transitions }`; `encode_history_sealed` takes a `HistorySeal`; `HistoryAppender::append_head`.
- Store: new head after a transition or `HISTORY_HEAD_EVERY_EDITS` = 64 edits, else the kept one is re-emitted (`ArtifactStore::head`). Opening replays only later plain edits from the head snapshot; later transitions replay everything.
- Not done: bytes-since-head trigger, forced head on close, size/time numbers (size is the snapshot pack, so it grows with the document).
- TypeScript twin updated, 10/10.

## Policy bound and guest hydration (live only, parse-checked)

- `HISTORY_HEAD_MAXIMUM_LATER_EDITS = 4`; law: no saved pair leaves more than 4 edits and no transition to replay; `ArtifactStore::settled_snapshot_pack` leaves none (no close or idle caller wired yet). The measured two-input rule (replay cost per edit, encode cost) is not implemented; the constant stands until numbers exist.
- `append_history_events_to_spr` now carries a current head over (it dropped it before).
- Guest hydration: `open_from_head(HydrationHead)` and phase `SeedHead` replace the fold; the Store target replays only later edits on the head snapshot; law `hydration_by_head_equals_hydration_by_replay_for_fewer_units`.
- Finding: the plugin document load hydrates to an *envelope*; its replay happens afterwards in the store replacement (`ArtifactStoreInitializationRuntime`, fold from genesis). So the guest gains only the fold until the replacement takes the head snapshot and pushes covered edits without folding them. The plugin does not read the head yet.
- Decision A measurements (binding check, snapshot decode at 100 KB / 1 MB / 10 MB, genesis decode) not made.
- Save paths: every `print_document_pack`/`spr` rewrites the whole file (plugin document/files/ops/config/draft, gateway probe documents, window config, codec factory); the folder actor's append helper re-encodes the whole log too. No production path uses `HistoryAppender::append_head`. Frequency in normal editing not measured. Undo cost case not measured: each transition makes a new head.

## Whole load path by head (live only, parse-checked)

- The load reads the head against the saved parent history bytes and decodes its snapshot (one step each, `verified_history_head`), offers the position to hydration and the snapshot to the store replacement. `ArtifactStoreReplayInitializer::open_from_head` starts from that snapshot and commits covered edits without folding them; other initializer authorities ignore the offer and fold. Members of a composed document still replay.
- Law `a_saved_pair_loads_by_its_head_as_it_loads_by_replay` (4 and 500 edits, plugin part-3). Its unit bound is expected to fail at 500: every edit is still decoded.
- `settled_snapshot_pack` has no caller: the gateway persists only inside each command, before the acknowledgement, and no clean-close or idle persistence point was found. It needs that point first.
- Transitions after the head still force a full replay (kept; numbers to follow the check).

## Paths that write a whole document on an edit (for append-only saving)

Bytes per edit for a document whose snapshot is about 1 MB: estimated from the format, not measured. Pack (genesis, about its size) + history (all edits) + head (the snapshot, about 1 MB, re-emitted even when kept).

| Path | Writes per edit |
| --- | --- |
| gateway probe command with a folder: `commit_probe_command` (`🌉️mcp/🏠️workspace/🛂️gateway-backend/🔬️probe-documents/🦀️.rs`), before the ack; it also prints a baseline pair first | pack + about 1 MB head + all history, written once; encoded twice |
| folder actor: `append_history_events_to_spr` (`🏪️store/🔄️sync/🖥️native/🎭️actor/📁️actor-folder-persistence-and-watcher/🦀️.rs`) | decodes and re-encodes the whole log; head carried over, about 1 MB + all history |
| plugin `document_pack`, `files`, config and draft state parts (`🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs`), window config (`🪟️window/🎚️config/🗄️store-owners`) | full print whenever the host asks |
| codec factory apply and ledger replay (`🏪️store/📦️codec/🏭️factory`) | full print per apply |

No production path calls `HistoryAppender::append_head`.

## Step 3 design: edits decoded on first use (not written)

- The history codec already keeps operations as raw payload bytes (`HistoryEdit.ops` / `inverse`); the typed decode happens in the store (`parse_decoded_document_spr_headed`, hydration `DecodeForward`/`DecodeInverse`/`DecodeMetadata`). So opening keeps the `HistoryEdit` records and only builds the index.
- `Edit<Mutation>.forwards` / `inverse` become one cell: `Raw(Vec<OpPayload>) | Decoded(Vec<Mutation>)`. Id, actor, line, verb, timestamps, operation count and mutation ids stay outside it (history listing, cursor, undo targets, revision).
- Access is fallible: `edit.forwards()? -> &[Mutation]`, error `HistoryEditDecodeError { edit_id, operation }`. No accessor returns an empty list for a failed decode. Printing writes `Raw` cells back unchanged, so a save never shortens a history.
- Dropping: a decoded cell may return to `Raw` while it still holds its bytes (inverses rebased by a supersession are kept decoded).
- Order of work, compiler-driven: (1) the cell type and accessor in `🌿️vcs`, fix every use the compiler names (about 270 `vcs.edits` uses in about 70 files); (2) parse and hydration leave cells `Raw` for edits a head covers; (3) revision: the accumulator hashes payload bytes, which must equal today's digest of the typed operations, or the head must carry the revision; (4) law: decoded-edit count after open, typed error on a corrupted payload with a valid hash, undo/redo/checkout/past read equality.
- Open point to settle in (3) before code: whether the head must carry the revision chain. That would change the head state.

## Members that still replay

Editor kinds with owned members (`genesis_child_pack`): writer, equation, flow, gismap, presentation, sequence, program, process3d, wires, forms, cad, din18599, playbook, procedure, rewriting, jack, dag, puzzle 5d, curation. Member saves already carry a head (`envelope_pack_bytes` uses `snapshot_pack`). Missing: the member open reads neither the head nor its snapshot; `open_from_head` has to be called where each member hydration or initializer is made.

## Format revision 2 and requests of the performance agent (live only, parse-checked; TypeScript law 10/10)

- State: `through u64 | revision [32] | position length | position JSON (except, then, redo, checkpoint, alternative, ledgers) | snapshot`. A linear history's head is as large at 10,000 edits as at 10 (law). The revision is stored; no opening compares it yet.
- `history_head_tail(spr, next)` appends next's head re-bound; `compacted_history(spr)` rewrites once heads outweigh the edit records plus two heads (law over 40 appends). The interval does not yet grow with the snapshot size: replay cost per edit is unmeasured, so the 4-edit constant decides alone.
- `history_tail(spr, next)`, `text_format::print_history_records_from(envelope, edits, transitions)` for append-only saving.

## Sliced snapshot coder (B): stopped at the coordinator's condition, no code written

Exists: `ResumableDocumentEncoder` (`🎒️pack/🌱️value/⏳️resumable-document`): `RecordValue` + `RecordSpec` to bytes in bounded steps, unused outside its tests. Does not exist: a resumable decoder.
Does not exist through a derive: each artifact implements `ArtifactPack` by hand and converts snapshot to record and back by hand (counts in `✏️s`: 220 `ArtifactPack` impls, 96 of them in snapshot folders; 290 `from_snapshot`/`into_snapshot` functions). Those conversions are one unbounded step each, in both directions, and no framework code can slice them.

## Coder B stopped; decisions (coordinator)

None of the options now; no artifact changes before the wave. Options: (1) slice record ↔ bytes only (change the 80 implementations that share the encoder call); (2) slice the conversions too, in every artifact; (3) head snapshot through the derived value conversion (does not help genesis, conversion stays one step). Counts in `✏️s`: 96 snapshot `ArtifactPack` impls, 220 impls in all, 290 `from_snapshot`/`into_snapshot` functions, 80 on the shared encoder.

Owed after a green check, measured in the guest at 100 KB, 1 MB, 10 MB, each alone: snapshot→record, record→bytes, bytes→record, record→snapshot.

The head decode at opening is its own load phase `DecodeHead` (before the document is open; a cancel takes effect on the turn after it).

## Members open by their head (handed to the integrator, not compiled, not in live)

- `members-apply.py` (source: `scratch-members/`): member open reads and verifies the head of the member's saved bytes, decodes its snapshot and offers both to its hydration, which replays only later edits. Law `members_of_a_saved_document_open_by_their_heads` (part-3): 3 and 50 edits, one undone; by head, with one unreadable head, by replay. Red without the change: the unit ordering `headed < damaged < replayed`. The state equalities only guard against breaking.
- Not asserted: units independent of the edit count (every edit is still decoded at open).
- Derived inverses: law and design only (`scratch-inverse/`); own build turns from tomorrow.

## Design B: open in constant time (2026-12-23, before any code)

**Idea.** A document with a head is handed to the guest as a *sparse history*: head, the records after it, and the composition,
conflict and viewer records. Old edit bodies and headers stay with the host, which owns the whole log.

**Head state v2** (replaces v1; no compatibility): `fold version | covered edits | covered transitions | revision |
revision chain state (the running applied and redo digests, not one value per edit) | horizon: the headers of the last K=16
applied edits {id, actor, line, verb, times, op count, mutation ids, record digest, byte offset, length, chain before} |
record chain over all covered edit records | ledgers (checkpoints, changes as position ranges, alternatives) | snapshot`.
Size independent of the number of edits for a linear history.

**Guest load.** Snapshot, chain and horizon seed the store; the tail records are decoded and replayed. No unit depends on the
covered edits. Store counts and ids of covered edits exist only for the horizon.

**Fetch on demand** (guest asks, host answers): one record by offset and length (undo/redo inside the horizon); a page of
headers (history list); the whole history (revert, checkout, alternative switch, supersede, history detail beyond the
horizon, undo past K): the guest then does today's full load once and the operation runs as today.

1. **First undo:** one record fetched and one edit decoded (forward, inverse). That is today's per-edit decode, about 6,600
   units; at tonight's 6.5 ms per unit about 40 s. The 3 s target needs about 15 times cheaper units, or fewer of them; the
   measured split decides between derived inverses (saves the inverse decode) and the decoder itself.
2. **Integrity:** the host checks the head's binding against the full log before using it. Every fetched record is checked
   against the digest in its header; a damaged one answers `history.edit-damaged {edit}`; snapshot and document stay usable,
   nothing is written over the log.
3. **Save:** append-only as now (records path). The next head is built from snapshot, chain, horizon and ledgers; no old body
   is needed. A full print is never made from a sparse document; it loads everything first.
4. **Text form:** the history text and the pair stay the host's print of the full log, byte for byte.

**Where the guest's format changes** (one channel version): (a) head state v2; (b) sparse history as load input; (c) a
guest-to-host fetch for records and header pages; (d) seeding the revision accumulator from the chain; (e) records saved from
a sparse document; (f) errors `history.edit-damaged`, `history.moved` for a fetch against a changed log.

**Laws first** (`sparse-open/law.json`): load units at 0, 10, 100, 1,000 edits within 10 %; same state, history list, undo
and redo across the horizon and beyond it, after a restart; same text byte for byte; a damaged old record; a pair without head.

**Open risk.** Changes and checkpoints name edit ids, so a history with many commits still grows the head; ranges bound that
only for contiguous commits.

## Full load inside history_get (2026-12-23 22:00)

Cause: the gateway reseeded a guest when the stored pair differed by bytes from the pair it had seeded. An appended save and a written head both change the bytes of the stored log, not its history; every history call re-reads the folder pair. Fixed in live (`head-reload-fix.py`): `FolderEventLogStorage::same_history` / `same_members` decide the reseed. Law `a_stored_head_or_an_appended_save_reloads_nothing`. Parse-checked only; not compiled, not run.

## Gateway laws of the head after a load

`head-on-load-laws.py` (applied): `a_document_without_a_head_gets_one_after_its_first_load`, `a_read_only_folder_gets_no_head` (unix), `an_open_transaction_postpones_the_head_of_a_load`. Parse-checked only.

## One addBlock in stored bytes (read from measured pairs)

About 1,080 bytes added to the log; edit record about 450 (forward about 240, metadata about 100, inverse a DeleteBlock by id). Neither carries the document. About 6 load units per stored byte: step granularity, not data. The split by phase is not measured (no worker took the run).

## Not done

B (load independent of the number of edits): design and `sparse-open/law.json` only; no code in live, so that the night's gateway builds do not meet a half-changed format.

## Design B, addition: a load unit is a whole record

Today a unit is one decoder or hydration step (one field or less), about 6 units per stored byte, and the archive phase `DecodeParent` calls the history decoder once per ladder visit (only the parent hydration batches).

- A record is an edit, a transition, a conflict, a dictionary page or a node with its fields; a page is at most 4 KiB of one larger record.
- One unit = one record. The owner of a phase takes its steps in a loop while the next step's quoted demand fits what is left of the grant, and reports 1 when the record boundary is passed. Boundaries: decoder back in its frame phase with the record appended; hydration back in `BeginEdit`.
- A grant too small for the rest of a record stops inside it: the next turn resumes at the same step and reports the unit only at the boundary. No unit is counted twice, so the total is the number of records, whatever the grants are.
- Yield, cancel and the time slice are checked between steps as today; cancellation is observed at the latest at the next record boundary.
- Target: one `addBlock` edit of about 450 bytes is 1 to 10 units.
- Laws: the same pair under the minimum and the production grant reports the same total; total = record count of the log (+ pages); a cancel between records leaves the previous document.

Derived inverses are not part of B.

## DecodeParent in batches (not applied: `decode-batch/apply.py`, `--check`, `--root`)

`history_decode_batch` in the maintenance ladder steps the history decoder until it is ready, a step gets nowhere, the next quote or work no longer fits, the 8 ms slice is spent, or the turn yields or is cancelled; one summed receipt, so unit totals stay. Laws in `decode-batch/law.rs` (batches of 1..64, damaged record, cuts). Parse-checked in a mirror; never compiled or run. Open: how many items the ladder's grant holds per visit; whether several steps per turn pass the work loan and receipt.

## Gateway load line (`load-line.py`, applied, parse-checked)

## Design B, written in clone `store-b` (parse-checked only)

- `head-v2/apply.py`: head state with the revision chain of a 16-edit horizon (fold version 2), writer and decoder, law.
- `sparse-window/apply.py`: `history_window` (load input), `history_window_edits` (fetch), `history_window_tail` (save from a sparse owner), `history.edit-damaged` / `history.moved`, law. A damaged record fails the whole-log decode, so it is not yet "open succeeds, use fails".
- Not written: the guest side (hydration from window and head: `through` minus omitted, chain seeding of the revision accumulator), the channel request for the fetch, the gateway wiring.

## Combined state

`.cache/native-mcp/store-combined` = source of the night + decode-batch + runtime-ledger + runtime-batch, budget crate added as workspace member. One fleet request at a time: `combined/run.sh`.

## Design B, guest side: what the code asks for (read 2026-12-23 23:40, not written)

- **Chain seeding.** `CursorRevisionAccumulator` (store ledger) starts the applied chain at `identity_digest` and counts `applied.len()` into `revision()`. A windowed store needs `applied_seed` (= `horizon.before`) and `applied_omitted`: used by `reconcile_stack` for an empty applied stack, by `revision()`, and by the head writer when the horizon starts at position 0.
- **Places that build a fresh accumulator and would have to carry the two values:** `initialization/runtime` (2), `engine/stage/durable-group`, `engine/close`, `engine/bundle` and `engine/bundle/metadata`, `ledger/publication/metadata`, `derived-replay/history-preview`, the retirement field list, one test. Each silently dropping them would change the content revision, so this needs a compile loop and a law "revision of a windowed store equals the full store's after apply, undo, redo, group commit".
- **Then:** hydration from window + head (`through` and `except` minus the omitted count; `HydrationHead` carries the horizon); fetch as a channel request answered by the host with `history_window_edits`; gateway load passes window + head to the guest and appends the guest's records with `history_window_tail`. None of the three is written.

## Design B: a damaged old record (decided 2026-12-23, option 1 plus a background check; not written)

- **Binding.** The head is bound to the chain hashes already stored in the log's COMMIT records, not to hashes recomputed over every frame at open. Opening by head does not read old records.
- **On use.** A fetched record is checked against its commit chain; a mismatch or a record that does not decode refuses with `history.edit-damaged`.
- **Background check.** After opening, the host (no guest units) verifies the whole chain, gives way to every request, is cancellable, and runs once per file content (keyed by the content stamp).
- **Damage is a state of the document**, not a failed open: it names the first damaged edit and that everything from there on is affected. The document stays open and editable. Undo, revert and checkout across the damaged place are refused with that reason.
- **No head over a broken chain:** the head courier and the save path write no head for a content whose check failed; a head is also not written while no check of the covered range has passed in this process if that range was never verified (to be confirmed when written).
- **Laws.** Open succeeds with a damaged old record; editing and saving work; the state appears after the background check and names the edit; undo across it is refused; a fetch refuses; no head is appended afterwards; a request arriving during the check is not delayed; an unchanged file is checked once.

## 2026-12-24 05:50: take-over and native law

- Native per-phase law green with the decoder admitted: by replay 596 / 1,574 / 6,846 units at 0/1/7 edits (about 875 per edit), by head 272 / 562 / 2,236 (about 280 per edit). Fixture gains a per-edit bound (replay 1,200, head 400); the replacement phase has no native harness in this law.
- Live split (editors agent): decoder 285 + hydration 30 + store replacement 8,252 per edit: the second replay is the cost. Take-over written by the jobs agent; my list of checks only the second replay makes was sent to them.

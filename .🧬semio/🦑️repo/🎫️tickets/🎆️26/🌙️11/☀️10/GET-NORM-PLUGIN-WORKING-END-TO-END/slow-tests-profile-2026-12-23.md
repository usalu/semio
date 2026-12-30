# The two slow norm tests: profile, patches, estimates (twinJ, 2026-12-23)

Measured on copies of the p871e8 binaries (prototype profile). Nothing was built, applied or run from the patches.

## 1. unit_tests::quick::history_edits_end_to_end (EN 1996: 452 s, 449 s CPU)

Shared law `history_edit_acceptance_law!` (14 of 16 norm artifact folders). It sweeps every editable leaf (EN 1996: 129 of 144 exercised); per scenario about 5 fresh instances and 3 history sessions; histories hold 1 to 3 edits. About 3.1 s per leaf, so linear in leaves (cross-check: the EN 1995 editor integration binary, 209 leaves, took 679.65 s). Growth with history length or document size is not measured. Call counts per step are not measured (lldb exceeds the 1,000 MB booking while loading the binary).

| Share of CPU samples | by phase |
|---|---|
| 39 % | save and reload check |
| 30 % | closing instances |
| 18 % | open, load, seed edit |
| 11 % | history verbs and replay (what a user does) |

Innermost: retirement/close 49 %, store/history 29 %, archive 8 %, encoding 6 %, JSON 4 %, render 2 %, hashing 1 %, arena 0.1 %, evaluation 0 %.
52 % lies inside `maintenance_step` while an archive load settles: unit step 24 %, demand quotes 10 %, `advance_document_archive_load` 5 %, unit lookup 4 %, pending check 2 %, the rest ladder bookkeeping.

Latency: the ladder is the production path of every document open, but only the prototype build was measured. `latency_bench` in release remains the measure; nothing here shows whether release opening is over budget.

## 2. incremental::tests::every_unit_declares_all_it_reads (EN 1995: 781.6 s)

The law is shared (`compliance` crate, `incremental_laws!`, used by all 15 norms), not EN 1995's own test. For every document, unit and undeclared leaf it rebuilt the whole changed document: documents x units x leaves x document size, so cubic in the row count.
Samples of the first two minutes: rebuilding the changed document 68 %, perturbing 18 %, running the unit 12 %.
A single tracked pass would need every unit to read through a recording accessor (units read typed fields), so it is not proposed.

Patch `incremental-audit-once.patch`: each changed document is built once and shared by all units that do not declare the leaf. Same pairs compared, so same coverage; the existing leaky-unit proof stays and is extended to many units; a new test pins the number of rebuilt documents as independent of the number of units.
Expectation (not measured): 781 s to about 110 to 130 s.

## 3. Sweep shards

Patch `history-sweep-shards.patch`: 4 tests `history_edits_end_to_end_shard_0..3`, leaf index modulo 4, a test proves the union; the representative search runs in shard 0; a control kind a shard offers but cannot prove is tried on the other leaves before it counts as a gap. Every leaf still runs at least one scenario; which control kind it drafts can differ from the unsharded sweep, and a few scenarios are added. The inventory fixture and the FEM 3d test list carry the new names. `assert_history_edits_end_to_end` keeps its signature (CAD, curation).
Only with a process-splitting runner do the shards run in parallel: each holds the per-process UI arena. The runner already splits editor integration binaries and puts the 4 consecutive names into 4 processes.

EN 1993 (701 leaves), extrapolated from EN 1996 and assuming equal cost per leaf: today about 36 minutes; with shards and runner on 4 free cores about 10 minutes.

## 4. Ladder: no patch yet

Every archive step rescans the 42 positions from the start. Readiness markers would be needed from each of the 27 stages; the smaller step is to run the archive unit again, without a rescan, while the same pass slice and grant allow it. The fairness and budget laws must judge that, and I cannot build or run them now. From the samples the gain is at most about a quarter of the test's time, not the 52 %.
Count pin to add with it: ladder positions visited per completed load.
rustB has no open change in the ladder files or in the acceptance law.

## Not verified
Both patches pass `git apply --check`; the Rust is neither compiled nor run (only rustfmt parsed it).

## 5. Addendum: input-kind rule, crate closure, state of the two patches

### Which input kind a leaf is edited with
Before: a leaf drafted the kinds it offered that no earlier leaf had proven, else the first offered one. That depends on the leaves swept before it in the same process, so it changed with the number of shards.
Now (`history-sweep-shards.patch`):
- Leaf rule: the leaf at position p of the editable descriptor list tries the offered kinds O (declared order) as O[(p+i) mod |O|] until one passes. Pure function `acceptance_kind_order`, with its own test.
- Kind law: the witness of kind k is the first case that offers k and passes, cases of the sweep (first three per leaf) in descriptor order, then the further ones. Shard k mod n runs the search for kind k. `ACCEPTANCE_KIND_ATTEMPTS` is gone.
- Consequence: the scenarios drafted are the same for every n. A kind that no case offers costs one editor opening per case in its shard (estimate from the profile, about 44 s at worst, not measured).

### Rebuilt crates per norm (closure over en1996's Cargo.lock, upper bound)
| patch | rebuilt | own en1996 crates | shared crates |
| --- | --- | --- | --- |
| incremental-audit-once (compliance) | 69 | 51 | 18 |
| history-sweep-shards (acceptance) | 69 | 51 | 18 (includes `semio-plugin`, via its feature `artifact-app-testing`) |
| both | 74 | 51 | 23 |

Neither is confined to testkit crates of the editor tests. Both exceed the limit of about 40, so neither was applied to the live or the frozen tree. The shared crates rebuild once for all norms; an own crate of a norm not yet built compiles anyway.

### State
Both patches apply to live (`git apply --check`) and to the current frozen files (in memory, `patch -F0`). Rust neither compiled nor run; rustfmt parsed it. `norm-frozen-apply-twinJ.py [--check|--restore]` applies both to the frozen tree, saves the old files in `~/norm-frozen-backup-twinJ`, refuses while the tree is in use.

### Proof run and move into live (23 December, morning)
`en1996 test-large` against the frozen tree with both patches: 200 / 0 / 1 (`en1996-test-large-2.txt`), baseline run `20261223T043858301Z-92197-iqoz0s` 197 / 0 / 1. Test names are the same except `history_edits_end_to_end`, now `_shard_0` to `_shard_3`.
| | baseline | with patches |
| --- | --- | --- |
| editor integration binary | 450.95 s (60 tests) | 250.71 s (63 tests, 4 processes) |
| editor library tests (39) | 60.21 s | 112.19 s |
| sum of all test binaries | 523.3 s | 377.5 s |
| compile (`Finished`) | 13 min 37 s | 19 min 22 s (85 crates against 65) |
| run from start to end | 22.6 min | 26.0 min (07:18:25 to 07:44:28) |

The library binary's extra 52 s were load on the machine: the same binary alone took 65.6 s, see `compile-and-library-time-2026-12-23.md`.
Live: both applied 07:47:51, line endings kept, files equal to the frozen ones. The compliance unit tests have not run.

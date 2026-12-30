# 🪜️ Disk stages: landing order (28 December, about 22:45)

Stages lie below `~/.local/share/semio/`; names without `-stage`. Nothing was landed by remote-cache-exec, no collector ran for real. Tool files land only in the windows 22:20, 00:30 and 06:30.

**Types: unchecked for every stage here** (no result seen; the type check goes through the main session's slot step).

## Fixed landing list for 06:30 (29 December, 01:10; this replaces the order below)

`overlay-collector` (lean-builds), `hub-keeps-more-free-r2`, `removal-stops-at-mounts-r3`, `disk-recovery-unknown-stays-r4`, `give-back-meagre`, `clean-up-says-what-it-won-r2`; then the slow-answer and scheduler stages. A day later together: `gc-steps-stand-alone-r2`, `clean-up-counts-everything-r2`, `clean-up-names-its-waits-r1`, `store-cap-counts-the-store-r3`. The compiler stage stays on hold.

`disk-recovery-unknown-stays-r4` is r3 rebuilt on the `disk-recovery/🔌️real` text of `overlay-collector` (merged without conflict, same hunks); its other 5 files equal r3. `landing-order.py` on the six: 65 files, every stage follows, exit 0.

### The six together in one complete copy

Own tests, each file alone, all exit 0: overlay-collector stages 1/0, orphans 4/0, idle 1/0; hub keep-free 4/0, cas 78/0, blob-bound 8/0, held 3/0; removal-mounts 13/0; disk-recovery unknown-stays 2/0, worktree-cache 8/0; give-back 16/0; says cache-images 12/0, own-count 6/0.

| Beside live | Stages (pass/fail), exit | Live, exit | Files that do not load, stages / live |
|---|---|---|---|
| `cache-gc` (57 files) | 245/26, 1 | 233/33, 1 | 2 / 2 (runner test, superseded); plus one stray error in `🧶️units`, see below |
| fleet-collect (16 files) | 119/2, 1 | 112/2, 1 | 0 / 0 |
| disk recovery (32 files) | 157/4, 1 | 155/4, 1 | 0 / 0 |

No test is red only with the stages: two reds of `🧶️units` and its stray error came in a run across the hub's restarts (00:35 to 00:40); a second run of that file gave 5/1 on both sides (the oracle case over 150 directories). The `🧪️tests/🎭️stage-overlays` reds exist on live only; `overlay-collector` deletes that file.

Not run: `🪣️stage-sweep/🧪️tests/🟦️.ts` (banned list; it is overlay-collector's own test).

### Two tests that stay as they are (no stage)

- `🪢️superseded`: the feature (older builds of one set go at once) was built on 4 December (`☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/lane-growth-eviction.md`) and lost before landing; `☀️17/…/lost-exports-2026-12-26.md` names a copy in unpublished edits of g1-m03. Git has only the test. Nothing on live removes older builds of a set.
- `pressure-adoption`: under physical disk pressure a full `cache gc` still adopts and may deduplicate before it frees; the three tests expect a pressure argument that live's functions do not have. The other command cases fail because a dynamic import is resolved from the test helper's folder.

## Order

`image-give-back-call-back-r1` is live (byte-equal). Then, as corrected on 29 December, 00:05, after a run in complete copies:

| # | Stage | Files, after | Own test on the stages (pass/fail, exit) | Red only with the stage | Frees on a worker under 24 GiB |
|---|---|---|---|---|---|
| 1 | `hub-keeps-more-free-r2` | 27, none | keep-free 4/0, held 3/0, blob-bound 8/0; exit 0 | 0 | 0 on workers; hub up to about 10.7 GiB (inferred). Needs the Cargo check |
| 2 | `store-cap-counts-the-store-r3` | 9, after 1 | store-cap 2/0; exit 0 | 0 | 0; keeps up to the store's size (2.9 GiB measured on m20) |
| 3 | `removal-stops-at-mounts-r2` | 4, none | removal-mounts 8/0; exit 0 | 0 | 0, protective (inferred) |
| 4 | `disk-recovery-unknown-stays-r3` | 6, none | unknown-stays 2/0; exit 0 | 0 | 0, removes less (inferred) |
| 5 | `give-back-meagre` | 5, none | give-back 16/0; exit 0 | 0 | about 0 (inferred) |
| 6 | `gc-steps-stand-alone-r2` | 4, after 2 and 3 | steps-stand-alone 7/0; exit 0. **First run of this test ever**: it had not loaded in any earlier copy | 0 | only when a step fails (not measured) |
| 7 | `clean-up-says-what-it-won-r2` | 7, after 4 | own-count 6/0; exit 0 | 0 | 0, reporting |
| 8 | `clean-up-counts-everything-r2` | 6, after 6 and 7 | account 6/0; exit 0 | 0 | 0, reporting |
| hold | `compiler-volume-reborn-when-idle-r2` | 12, none | carried 9/0; exit 0 | **4**: 2 in `ensure.test.ts` (see `compiler-ensure-test-note.md`), 2 in the ledger model test (machine default and the guide's "default … GiB" do not follow the raised total) | 0 (inferred) |

Already live, byte-equal: `give-back-learns`, `tests-keep-out-of-home`.

## Whole runs in complete copies (all of `🧰️framework`, stages against live's text)

| Part | Stages (pass/fail), exit | Live, exit | Files that do not load, stages / live | Red only with stages |
|---|---|---|---|---|
| remote cache | 107/5, 1 | 105/7, 1 | 0 / 0 | 0 |
| store (`cas`) | 262/6, 1 | 253/6, 1 | 0 / 0 | 0 |
| `cache-gc` | 187/31, 1 | 165/31, 1 | the same 3 load errors on both | 0 |
| fleet-collect, disk recovery, rest | 177/1, 1 | 168/1, 1 | 0 / 0 | 0 |
| compiler and ledger (compiler stage alone) | 128/9, 1 | 121/7, 1 | 3 / 3, run again below | 2 |
| the 3 ledger law and model files, with the root files and the checkout's index | 11/5, 1 | 13/3, 1 | 0 / 0 | 2 |

The load errors that stay are red on live too: `🧪️tests/native-undeclared.test.ts` (export `nativeUndeclaredHolderV1` missing), `🧪️tests/🪢️superseded/🟦️.ts` (export `readCacheSupersedeManifestV1` missing), and one import in `pressure-adoption.test.ts` of a path that does not exist in the checkout. The ledger law files ran with `GIT_DIR` on the checkout and the copy as work tree (`git grep` only, no locks).

## Files that had not loaded in earlier copies

| Earlier run | Stage it was about | Files |
|---|---|---|
| first store-cap run (both sides) | store-cap | busy-image, tool-pins, rust-image (they loaded in the repeat) |
| combined r1 copy (both sides) | removal, gc-steps | runner test, native-undeclared, superseded; **steps-stand-alone (gc-steps' own, stages side only)** |
| removal r1 alone (both sides) | removal | runner test, native-undeclared, superseded |
| stages 6 to 8 parts | gc-steps, says, counts | launch, units, superseded, native-undeclared; **steps-stand-alone** |
| compiler runs (both sides) | compiler | orchestrator, ledger law (2), ledger model |
| disk-recovery r2 with unresolved conflict markers (replaced by r3) | disk recovery | volume-floor, staging, image-launch, content-store |

Some earlier logs were overwritten by later runs of the same copy and could not be checked.

## Another agent's stage

`clean-up-names-its-waits-r1` (8 files, after `clean-up-counts-everything-r1`). Overlaps, nothing changed by me:

| File | Also in |
|---|---|
| `🧹️cache-gc/⌨️command/🟦️.ts` | 2, 6, 8 |
| `🧺️fleet-collect/🖼️cache-images/🟦️.ts` | 7, 8 |
| `🧺️fleet-collect/🧬️schema/🔣️.json` | 4, 7, 8 |

Its bases for these three equal the trees of stage 8 (`clean-up-counts-everything-r2`, the same text as r1 there), so it goes after 8; its `after` still names r1. Its other 5 files are new (`🧹️cache-gc/⏳️waits/`). No stage folder touching `cache-gc/🚰️drain` was found.

`overlay-collector` (lean-builds) also edits `cache-gc/⌨️command`.

## Not run

Types; Cargo check; `fleet-status` tests and `cache-gc/🧪️tests/🟦️.ts` (banned list); leaked-process tests; tests that can create real disk images.

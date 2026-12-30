# Commit 95907161be5 (17 Dec 04:24): what it took away / was er entfernt hat

Good / gut: `53df9fd9c7c`. Read-only; nothing restored / nichts wiederhergestellt. Pool (`🧵️lane/🏊️pool/**`, `🍎️image/🚰️drain/**`) is ad7a's and left out. `T/lost-sweep.md` covers `.cache/f/lost` since 20 Dec and does not overlap.

## Result
- 2,994 changed or deleted files. By content: 32 exact returns to an older blob, 66 near, 29 partial, 11 deletions, 908 "developed" with dropped lines.
- **Most of the large removals are deliberate**: the commit ended the mounted disk-image era (plain directory partitions). `short-root-rust-verify.md`, `unit-cache-ledger-round7.md` (17 Dec) and `OPTIMIZE-WORK-FLEET…/summary.md` (20 Dec 19:41, "replaced on purpose on 12-16") say so. That covers 📦️budget, 🗄️cas/🧊️volume (incl. deleted 🗜️compact and 🚪️gate), 🧹️gc/🏦️headroom, disk-watermark, cache-gc, doctor probes, reset targets, image exports. **Do not restore.**
- **The real losses are 15 Dec work that the commit overwrote with the 14 Dec or older state** (WFC above all), where the dropped lines exist in no version before `53df`.
- Already repaired by others: replica boot program, watchdog, headroom callers, `imageShards` policy, WFC change-solver registration.

## Lost or partly lost, by damage
Route `3w`: `git merge-file <today> <lossy blob> <good blob>` on copies (conflict count given).

| # | File (tail) | Today | Verdict | Route / proposal |
| --- | --- | --- | --- | --- |
| 1 | `wfc/🧱️grid3d/…/✏️edit/🛠️tools/🪣️fill/🦀️.rs` | 119 lines, 8 definitions (`Grid3dFillLedger`, `…Fold`, `…Lane`, `stage_live`) absent | lost: schema still declares `delta`/keyframe and fixture `🎞️partial-tick.json` has no reader | 3w, 3 conflicts (the 3d fill kept its deltas and is the template) |
| 2 | `wfc/🔲️grid2d/…/🛠️tools/🪣fill/🦀️.rs` | 88 lines, 8 definitions absent | lost, same | 3w, 3 conflicts |
| 3 | `wfc/🔲️grid2d/…/✏️editor/📌️panels/🗿️artifact/🦀️.rs` | `WFC_GRID2D_TREE_SOLVER`, `solver_values` absent | lost: its unit test still uses them, so that test target cannot compile | hand-port the solver rows from the good blob |
| 4 | `wfc/🧊️3d/…/🪟️windows/🕸️graph/🦀️.rs` | `keep_z_arg`, `keep_depth_arg` absent; `move-slot`/`resize-slot` now use `z_arg()`/`depth_arg()` with defaults 0.0/1.0 | lost; by reading, a move without z resets elevation (not run) | 3w, 1 conflict |
| 5 | `wfc/🧊️3d/…/🧬️mutations/🟦️.ts`, the four `📝️text`/`💾️binary` mutation files, grid3d `📸️snapshot/🦀️.rs` | change-solver is registered again; TS validation (`parseChangeSolver`, `restartRow`, `hasBase`, `hasFactor`) and some spelled-out rows absent | partly, newer form in place | compare per artifact against its mutation tests before porting; 3w, 1–8 conflicts |
| 6 | `🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-retirement/🦀️.rs` | SQL work accounting of 15 Dec absent (returns to `actual_work()` difference) | lost | 3w, clean |
| 7 | `✏️s/…/📕️xlsx/…/🧱️base/📦️packages/🦀️rust/Cargo.toml` | dependencies on `range-cache` and `anchor-revision`, test target `range_cache_laws` absent; crates and test file exist | probably lost | 3w, clean; needs a Cargo check |
| 8 | `📥️inference/🔎️owner-discovery/🏭️farm/👷️deriver/🟨️.mjs` | phase profile not wired; `farm/📊️phases` module and its test exist, nothing else imports it | lost wiring | 3w, clean. Runs inside graph derivation: live code |
| 9 | `🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx` | idle presentation no longer excludes refusal, `file`, `color`; focus handling differs | unsure (good state is 12 Dec) | ask the owner of the input views |
| 10 | `⚡️caching/📋️project.json` | targets `test-cache-reset`, `test-nx-bounded-image`, `test-repository-exact-cargo` absent; their scripts exist | unsure; suites rows were removed with them (image tests) | restore only `test-repository-exact-cargo` after one run of it |

## Tests that lag behind
| Test | State | Proposal |
| --- | --- | --- |
| `unit-cache/🛰️fleet/📤️uploader/🧪️tests` | idle/parent drain cases absent, **and so is the behaviour** (correction of the first version of this table) | not restored: the source lost `parent`/`clock` in `a4148354808` (17 Dec 21:11), which also added `🔒️ownership`, `🛡️image`, `📌️lifetime`, `🚧️gate`; the test would fail to load. Owner of the uploader decides |
| `📁️filesystem/🧾️observation/🔁️churn/🔒️sealed/🧪️tests` | imports `enterSealedPhaseV1`, which no longer exists | stale test (replaced by `runSealedPhaseV1`): update |
| WFC mutation and `mutate-*` Python tests (grid2d, grid3d, 1d host) | change-solver cases absent | port with row 5 |
| `🔌️plugin/🖥️host/🔁️poll`, `🏡️resident/…/slice-worker-scope`, `signed-fleet`, `sidecar` | clean merges | run first; several touch image-era behaviour |
| `🧊️volume/{🗜️compact,🚪️gate}/🧪️tests` | deleted with their sources | leave deleted |

## Checked and not lost
- Staffage catalogue JSON: "unavailable" → "authored" is newer work.
- Turn-result lanes: today (17/19) is newer than the good state (16).
- Fleet-status findings, `🛰️remote-operation/🎯️placement`, `🪓️termination`, replica `reassert`: replaced by newer code.

## Patches (`lost-95907161/patches`, apply with `patch -p1`)
All apply to today's tree (`git apply --check`), none compiled or run. Apply one, compile, then the next; claim the files first.

| Patch | Note |
| --- | --- |
| `1-fill-grid3d`, `1-fill-grid2d` | fill, its tests, preview consumer and its tests; producer and consumer only together |
| `2-panel-grid2d` | clean |
| `3-graph-3d` | today's `solver_args()` kept |
| `5-native-retirement` | clean |
| `6-xlsx-range-cache-test` | only the test target: anchor-revision is now a module of the reference-work crate |
| `7-deriver-phases` | clean; live code on save |

Left out: row 4 (change-solver is registered again in a newer form; porting needs its mutation tests per artifact), row 9 (unsure which focus handling is intended; good state is older than the commit's neighbour), row 10 (targets left with their image-test suite rows; unsure).

`today.py` counts a line as present when it exists in any file, so its "missing" numbers are lower bounds.

## Neighbouring commits and re-added files
- Same pattern earlier: `31ba7e90684` (12 Dec) returned 1,154 files to older blobs (32 still those bytes today), `934560b5ec9` (14 Dec) 857 (**393 still those bytes today, not judged**). Later commits: 29, 11, 15, 20, 8.
- 95907161 re-added 73 previously deleted files, all present: 66 deleted on 1 Oct and 8 Nov (procedural/norm; `✂️disconnect-synapse` is referenced again), 7 deleted on 15 Dec: staffage oracle scripts and `🔁️replica/⚙️engine/🧯️gate/🦀️.rs`, which no `.rs` in the module names. Proposal: owners delete the orphans.

## Limits
- Judged by hand: the files above and the image-era groups by their lost names. The long tail of "developed" files with small removals and no caller (hub original upload, commit metrics, dashboard, tickets index, replica held, post-turn relay) is **not** judged one by one; nothing shows they are losses, nothing proves they are not.
- Nothing was built or run.

## Scripts
`lost-95907161/`: `history.py <out>`, `content.py <out> [--all]`, `today.py <out>`, `reasons.py <out>`, `route.py <out> <m01-burst.md>`, `fresh.py <out>`, run in this order.

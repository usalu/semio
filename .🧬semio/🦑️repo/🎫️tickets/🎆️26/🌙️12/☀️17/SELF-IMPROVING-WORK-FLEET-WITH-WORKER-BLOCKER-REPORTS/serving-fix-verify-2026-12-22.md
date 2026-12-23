# Serving fix F1-F3: verification before landing (2026-12-22)

Nothing was landed and no file of the live worktree was written, except this report's copy in the ticket folder. Files of the fix: `~/.local/share/semio/serving-fix/`. All 25 bases matched the live tree at 16:07.

## Status

A, B (two entries) and D are done. Pending, paused for a landing since 18:25: the cost of one proof over all 10 entries, C (typecheck base against fixed), and which threads of E are in no role's watch.

## A. A worker does NOT apply a landing atomically

- `repo land` renames the files one by one (`🚉️land/🟦️.ts` `landApplyV1`, order of `landApplyOrderV1`); on the hub the roles can see that.
- The hub's replica publishes what one publisher round found. Only the events of one round form a change set (`markSetsV1`, Rust `mark_sets` in `📮️publish/🦀️.rs`; 2 to 256 files, 64 MiB), and only a set is applied all-or-nothing by a worker (`commit_set`, gate `🛬️engine-follow/🧳️sets`). Sets are in use (all live origins advertise protocol 4; the hub's set ledger shows them being applied).
- Nothing ties a landing to one round: the publisher does not read the landing lock or generation. Renames that straddle a round, or new files found by a later tier than changed ones, give two or more sets (or unmarked singles), applied in separate steps. Publish latency on the hub now: p50 56 s, p95 57 s; apply latency on workers p50 11-48 s, p95 71-137 s.

Restart quiet time of the agent role (`sidecarRestartPolicyForV1("agent")`): quiet 120 s for its own files (all of `/🌐️remote-execution/`), 300 s for foreign ones (`🏛️sealed`), maximum deferral 540 s / 1800 s counted from the FIRST change, minimum interval 300 s / 900 s. It does not reliably cover the arrival:

- a gap of more than 120 s between two publication units lets the quiet time expire on a partial set;
- if an earlier landing already started the clock, the 540 s maximum can expire at any moment of the arrival (window: the whole arrival);
- a crash, hand-over or daemon restart inside the arrival loads the partial tree regardless.

`verify` (bundle of the role entry, `sidecarCodeLoadsV1`) refuses a partial set with a missing module or export. It cannot see a missing JSON key.

### Mixed states, by pair

| Mixed state | Effect |
|---|---|
| new checkout `👷️worker`, old `🍽️serves` schema | bundles, then fails (`PortTexts` missing, proof policy keys undefined). The only silent break |
| new workers, missing `🛫️flight`, `🪓️deadline`, `🛫️run` | bundle refuses, old code keeps running |
| new code, missing `🧵️thread`, `live-exact/🟦️.ts`, or old `📌️retention` | proof `unavailable`, falls back to promotion (as today) |
| old checkout worker, new `🍽️serves` schema | harmless (keys only added) |
| new remote-execution `👷️worker` with old checkout worker, or the reverse | harmless (`subscribe?.` optional) |
| new remote-operation `👷️worker`, old checkout port | fails safe: a floor request may be refused `implementation-stale` until both arrived |
| old remote-operation `👷️worker`, new checkout port | works (proves, then promotes) |

### Smallest clean guard: two landings, no compatibility code

1. **Landing 1, one file:** `🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🍽️serves/🧬️schema/🔣️.json`. Additive, one file is atomic by itself.
2. Wait until every active worker has applied it (its `attest.json` cursor for `g1-server` past the event of that file; read-only).
3. **Landing 2, the other 24 files.** Every remaining mixed state is refused by the bundle check, falls back to promotion, or is harmless.

Do not move `🛫️flight` into landing 1: it imports types that only the new checkout worker exports, so the typecheck of that state fails.

Not proposed: relying on the quiet time, or a longer quiet time (the 540 s maximum still cuts it).

A general fix for later (not part of this): `repo land` should hand its file list to the publisher so a landing is one change set.

## D. `Duplicate key "scopeRefused"`

`🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🧬️schema/🔣️.json` declares `Messages.const.scopeRefused` twice (lines 23 and 43). `JSON.parse` takes the second; the bundler refuses the file, so the cache role watches its whole static closure. The release test `💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/🟦️.ts:389` expects the text of the FIRST, so it should fail today (not run). Fix: delete the second block. Prepared, not landed: `serving-verify/dupkey-manifest.json` with the file under `serving-verify/dupkey-files/` (base `4813f1a0...`, new `9170fe28...`).

## B. Sealed proof on production entries

Setup: private file-by-file copy of the needed files at `~/.sx` with the 25 files applied (base and new hashes checked). Entries promoted with `promoteLiveTreeV1` and the group published with `acquirePartitionGroupV1`, as the fix's own sealed test does; the `repo` binary was not used. Entries: the door `🏛️sealed/🚪️entry` (120 files) and the large kernel `⌨️command/⚙️runtime` (4983 files).

| Step | Result | Wall | CPU |
|---|---|---|---|
| exact tree, run 1 (cold) | exact | 6.33 s | 1.28 s |
| run 2 | exact | 2.57 s | 0.98 s |
| runs 3 to 5 | exact | 0.87 to 1.10 s | 0.73 to 0.77 s |
| flight on the unchanged tree | ready, **0 promotions** | 2.23 s | 1.04 s |
| one export appended to `⌨️command/⚙️runtime/🟦️.ts` | **not exact** (`source`, names that file) | 0.41 s | 0.28 s |
| flight on it | **1 promotion follows** (30.7 s), ready | | |
| after the promotion | exact | 11.3 s | 1.22 s |
| edit reverted | not exact again (`source`) | 2.29 s | 0.52 s |

Cost per job start (from the code): a job on a cut already proven costs one proof (the one in `certify`); the first job after the cut moved costs two (`judge` runs the flight, which proves, then `certify` proves again).

Promotion time on the loaded hub: the large kernel 806 s cold (114 s CPU), 28 s after a one-file edit. `promotionLimitMilliseconds` is 300 s (the limit of today's code too).

Findings from the setup:

- A checkout root as long as the scratchpad path cannot be promoted: `Authorizer materialized source path exceeds 256 characters`.
- The LIVE tree could not be captured for a while: `🌐️browser-bundle/🎯️action-handoff/🟦️.ts` (changed 17:08) imports `./natural-source.ts`, which did not exist at 18:25. The promoter waits for it, so no kernel can be promoted while that lasts. A stub was written in the copy only.
- Risk of the fix itself (from the code): a job starts only when the tree is exact at that moment. Under frequent edits of a closure the worker promotes up to 3 times and then refuses the job (`unproven`); today it starts the job after one promotion.

## E. Threads started by path (`new Worker`), non-test code of the repo product

Paths below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`.

| Start | Thread entry |
|---|---|
| `🏗️build/🌐️remote-execution/🛰️sidecar/🪓️deadline/🟦️.ts:8` | `🧵️thread/🟦️.ts` |
| `🏗️build/🌐️remote-execution/🛰️sidecar/📈️metrics/🟦️.ts:98` | `🧵️thread/🟦️.ts` |
| `🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/💓️beat/🟦️.ts:55` | `🧵️thread/🟦️.ts` |
| `🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/📌️pins/🧮️closure/🟦️.ts:86` | `🧵️.ts` |
| `🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️native-source/🎯️selection/🧵️.ts:15` | `🧵️worker.ts` (default, line 12) |
| `🏗️build/🧵️workers/🟨️.mjs:46` | `👷️worker/🟨️.mjs` (line 7) |
| `🏗️build/🧭️invocation/🗓️schedule/🦀️fingerprint/🟦️.ts:14` | `👷️worker.ts` |
| `🧹️normalization/🧮️reference-digests/🟦️.ts:108` | `../🧵️digests/🟦️.ts` |
| `🏗️build/🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🧒️child/🟨️.mjs:55` | `../🐕️watchdog/🟨️.mjs` |
| `🏗️build/🏛️sealed/🪞️live-exact/🛫️run/🟦️.ts` (new in the fix) | `🧵️thread/🟦️.ts`, declared for the agent |

Not a gap (the thread runs the starting file or inline code): `🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🧵️signature-pool/🟦️.ts:71`, `🤝️shared-worktree/🔁️replica/🛟️supervisor/🟦️.ts:298`, `🤝️shared-worktree/👷️worker-status/💽️storage/🟨️.mjs:155` and `:341`, `🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs:713`, `🏗️build/🕸️graph/📥️inference/📦️project-nodes/🏊️project-farm/🐕️watchdog/🟨️.mjs:10`.


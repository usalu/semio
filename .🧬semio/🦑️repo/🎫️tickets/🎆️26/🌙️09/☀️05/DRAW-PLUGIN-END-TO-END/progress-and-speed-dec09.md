# Progress and Speed — Dec 09, 12:50

## Progress against the definition of done

| Item | State |
|---|---|
| Draw crates check native + wasm32-wasip2 | Earlier direct `repo cargo` wasm build: no compile errors; the activation built 26 of 30 tasks on Dec 08 (editor/surface/node-graph wasm, descriptors check, plugin-describe…). |
| Draw hub component + descriptor accepted | Not yet: the component task is the last activation step and has not passed since Dec 08 because of repeated infra failures (below). |
| `@semio-tech/draw-js` tests | Not yet run to completion: every attempt died in infrastructure (storage refusal, journal schema, disk headroom), never in a draw test. |
| Dev server on 6064 + browser verification (draw, colour, undo/redo, en/de) | Blocked behind the above; the serve path now gets as far as rebuilding the draw components itself. |

Honest summary: no draw-specific defect is open; all blocking issues for 30+ hours have been shared build infrastructure that peers change continuously.

## Problems fixed since Dec 08 evening

1. Peer half-edit `type type type` in `🏗️native-build/💾️storage/🟦️.ts` (parse error for every run).
2. Native storage sibling-layout refusal: non-sibling journal rows now count as "no funded child" (`readNativeStorageMountedChildV1`); two orphan legacy child mounts detached. See `native-storage-child-refusal.md`.
3. Stale nx store journal (109 retired `namespace-created` events): disposable store `.cache/b/n` rebuilt rather than adding a compat reader.
4. `repo clean` crash (missing script invocation envelope) → `🧼️workspace-cleanup/📜️script.ts` uses `runRepoScriptMain`. See `repo-clean-invocation.md`.
5. Stray untracked partial copy `🌡️host-capacity-ab` duplicated a Cargo member and broke all wasm builds → moved out of the shared tree.
6. Disk below reserve: removed stale undeclared machine state `~/Library/Caches/semio/state/3f08bbea` (+10 GiB), ran `repo cache gc` and `cache cas gc`.
7. Dev serve crash `preparePlaygroundModels is not a function`: serve called a private, since-changed function; now calls the exported `preparePlaygroundModelPassesV1` (captures its own run source).
8. Stale installed native `repo` (missing `cache cargo-unit-hashes-lease`) → native CLI rebuild started.
9. Root cause of the current slowness found: **`fseventsd` holds 15 GB (13 GB compressed), swap 14.2/15.4 GB used**. Added `.fseventsd/no_log` to `~/.lv` and every build image volume so snapshot/cache churn stops feeding it.

## What I anticipate

- The native CLI rebuild has waited >2 h in the capacity gate ("not enough free memory") because `fseventsd` pins the memory; it will not get admitted until `fseventsd` is restarted. **This needs one human action: `sudo killall fseventsd` (or a reboot).** No agent can do it (no passwordless sudo).
- After that: rebuild CLI (~10–20 min) → activation (~1–2 h, dominated by graph planning) → draw-js tests + dev serve → browser check. Realistic finish: 3–4 h after memory is freed, assuming peers do not break the shared build paths again (they have every 1–3 h so far).

## Resource use (honest)

- 10 CPUs, 16 GB RAM, 18 GiB free disk. CPU is mostly idle; memory and the single graph-slice worker are the bottlenecks, not agent count.
- Sonnet agents were used for the two storage investigations and the `repo clean` fix; Haiku audits earlier found no draw blockers. More agents would not help: every path serializes on the one graph service and the memory gate, and parallel `repo run`s only compete for the same graph slot and memory.

## Clean long-term speed-ups

1. **Bound FSEvents load by design**: every image the storage layer mounts should be created with `.fseventsd/no_log` (and `.metadata_never_index`), and snapshot captures should use clonefile into a no_log volume. Root cause of today's swap exhaustion.
2. **Self-updating native CLI**: the TS side must declare the native subcommands it needs; `repo` should detect a stale binary at startup and rebuild/hand over automatically instead of failing mid-build with "Unknown subcommand".
3. **Graph planning budget**: 1–2 h per plan on one slice worker with restarts on every peer edit is the dominant cost. Plan from a sealed snapshot and never restart on unrelated edits; publish/reuse fleet-sealed graphs across machines (single-flight was unreachable all night).
4. **Atomic multi-file peer edits**: half-written files (`type type type`, a workspace member listed before its `Cargo.toml` existed, partial directory copies) break every machine for minutes. Edits touching manifests or imports should land via `repo land` (scratch overlay check, atomic apply) only.
5. **Persisted state versioning instead of crashes**: journals/stores should carry a schema version; on mismatch the owner retires the disposable store itself (no compat reader, no manual `rm`).
6. **Fail-fast surfacing**: the run summary "the cause is in the output above" should name the first failing task and its first error line; I spent much time grepping 400 KB logs.
7. **Stable public seams**: cross-product calls (os dev serve → repo playground) must go through exported, tested functions; a type check of the serve module in CI would have caught the private-function call.
8. **Disk reserve owner**: one collector that can compact the >32 GiB images when no compiler is active and that also owns `~/.lv`, instead of agents hunting undeclared stores.

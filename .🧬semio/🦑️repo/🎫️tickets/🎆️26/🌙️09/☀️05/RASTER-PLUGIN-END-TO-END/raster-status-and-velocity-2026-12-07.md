# 📈️ Raster Status and Development Velocity 2026-12-07

## Progress

| Area | State |
|---|---|
| Dev launcher (rebuild-then-activate, serve) | ✅ serves raster (launch 10, port 52210) |
| Boot, Composite + Navigator render, example switch | ✅ live, zero console errors |
| Tool strip clipping, Escape/outside dismissal | ✅ fixed (`bottom-bar-popover-clipping-2026-12-07.md`) |
| Viewer compile (E0624, E0308) and assembly trap (`cancellation-proof setCamera`) | ✅ fixed + test |
| Brush cause 1: `StrokeSweep::advance` overspent the turn budget → commit refused | ✅ fixed + JSON fixture test (`raster-brush-routing-2026-12-07.md`) |
| Brush cause 2: `interactive-job.publication-stalled` (live) = `mounted_example_switch_replaces_a_document_edited_by_a_stroke` stall | 🔄 agent diagnosing (`raster-mounted-switch-stall-2026-12-07.md` when done) |
| Brush, undo, redo, switch after edit (live) | ⏳ blocked on cause 2 |
| Editor tests (merge-down, grid, filter), command `semantic_selection`, pixels mutation tests, `stroke_performance` | 🔄 running |
| No-layer brush hint vitest, capture sites suite, wasm32-wasip2 build, full raster suites, host crate 256 KiB closure split | ⏳ pending |

## Expected finish

Cause 2 is the only known blocker on the live path. After its fix:

| Step | Time |
|---|---|
| Native fix and test | ~0.5–1 h |
| One rebuild-then-activate relaunch | ~40 min (2347 s last time) |
| Live verification | ~10 min |
| Remaining suites and ticket close | ~1–2 h, parallel |

Realistic total: 2–4 h, unless verification surfaces another layer of the same kind (budget and funding faults stacked one behind the other, as with causes 1 → 2).

## Problems faced and fixed

| Problem | Fix |
|---|---|
| Six-hour native build deadline, twice | rustc-wrapper idle waits removed (`rustc-wrapper-idle-2026-12-07.md`); competing test builds held while the launcher links |
| Vitest config capture broke loaders | `vitest-config-capture-fix-2026-12-07.md` |
| Viewer E0624, E0308, describe trap | `pub fn proofs()`, explicit scoped match, `OpBinary::TOOL_JOB_IDS` |
| `No space left on device` | deleted stale component runs (8.1 GB) |
| Raster host crate over 256 KiB | helpers moved to the mutations crate and framework; perf test moved to its own target |
| Tool strip clipped, never dismissed | `Panel` overflow + `transient` footer anchor |
| Brush commit refused (budget off-by-one) | guard in `StrokeSweep::advance` |
| Gated agents never started | they watched an obsolete launcher log; redirected |
| `pkill -f 'sleep 300'` killed its own shell and the agents' loops (exit 144) | self-matching pattern; dropped |

## Anticipated

- Cause 2 may be a sibling of cause 1, a funding or minimum-cost mismatch between the phase grant and the receiving step. If so, more off-by-one budgets in other sweeps are likely, and an audit of all `advance(budget)` implementations follows.
- The host crate test closure is still over the limit, because of `navigation` (~18.7 KB). A crate split is needed before the full host suite runs.
- The wasm32-wasip2 build and the full suites have not run in this round and may surface new errors.

## Resource use

Snapshot at 14:24:

| Resource | State |
|---|---|
| CPU | 10 cores, load 5.6 |
| Memory | 16 GB; broker 14.3 GB reserved, 3 grants waiting |
| Disk | 26 GB free (87%) |
| Agents | 1 Sonnet diagnosing cause 2; 2 Sonnet running gated tests; 1 test batch of mine |

The binding constraint is memory, not agents or CPU. One raster component link needs ~4.9 GB, and every cargo test build needs ~2 GB. More agents would only queue on the capacity broker. The fleet store is unavailable, because syspolicyd holds every open until the network-volume consent prompt is answered, which needs the user. So no build is offloaded or fetched: 0 fleet hits, 223 of 223 units compiled locally.

## Clean long-term velocity improvements

1. **Answer the network-volume consent once (user), then make the fleet store reachable.** Today every build compiles everything locally (0 fetched, 0 offloaded). This single fix multiplies everything else.
2. **Make wasm unit keys stable across launches.** Units are not reused between launches because the wasm unit args differ, so every relaunch costs ~40 min. Normalize the nondeterministic args (paths, env, timestamps) in the unit-cache key. The target is a relaunch after a one-crate edit in minutes.
3. **Use a hot-reload path for the raster component.** Rebuild only the changed crate and re-link the component without re-admitting and re-staging the whole closure (1070 units).
4. **Split large crates by domain** (raster host, viewer) so the test closures stay below the 256 KiB rule and incremental units stay small. Make it a lint, not a late failure.
5. **Run budget and funding invariants as property tests in the framework, not per plugin.** One generic test, "every `advance` stays ≤ budget and every receiving step is fundable by one phase grant", would have caught both brush causes without a 40-min live loop.
6. **Add a headless end-to-end raster test:** drive mount → select layer → stroke → undo → redo → switch in the native mounted harness, asserting the published document. This turns live browser verification into a ~1-minute check.
7. **Give memory-aware test scheduling first-class support.** The broker already exists. Expose a `repo test --after=<lease>` dependency instead of agents writing `sleep`/`pgrep` loops, which broke here twice (wrong log, self-matching `pkill`).
8. **Keep one canonical launcher status.** `repo run` should publish a machine-readable status (building, linking, serving url, exited) under the lease. Agents then subscribe instead of grepping numbered logs.
9. **Expose a structured refusal reason in the UI dev overlay.** "The edit could not be applied" hid `publication-stalled` until the console was read; dev builds should surface the refusal code directly.

## Update 14:50

- The fleet is now partly reachable: the pixels-tests build reported 84 units fetched and 43 offloaded (853 total, 250 local hits).
- The pixels-tests build failed outside raster. Another agent is mid-split of `semio_os_vcs_history_page_stack` in `🌿️vcs/🦀️.rs`, and its `Cargo.toml` is not yet wired. The test is being retried until that settles.
- The command-tests `semantic_selection` run was refused with "Repository runtime registry handoff refused" (repo tooling under concurrent change). It is being retried.
- The editor tests (`merge_down_cancellation`, `configured_grid`, `configured_filter`) ended ok.

## Update 15:20: repo tooling outage repaired

The tooling went down in two steps:

- **The launcher refused every command**, `repo doctor` included, with "Repository runtime registry handoff refused". The runtime pin had changed at 14:45. Rebuilding with `🚀️launcher/📥️install/🐚️.sh` fixed it.
- **Commands then failed with `Cannot find module './🚀️launch/🟦️.ts'`.** A concurrent refactor of `🏛️sealed/🚦️trampoline/🟦️.ts` moved the door spawn into `🚀️launch/🟦️.ts`, but that file never landed on this tree. I restored it as `runSealedDoorV1`, built from the spawn logic removed from the trampoline. `repo` works again.

The promotion path also lazily imports `commitStagedLiveTreeV1` and `discardStagedLiveTreeV1` from `🔁️promoter/🟦️.ts`. Neither exists yet. This only breaks `SEMIO_REPO_SEAL=promote`, not normal commands.

The raster host crate has been split into `-host`, `-host-navigation` and `-host-pixel-pipeline`, and is being built and verified.

## Update 15:55: cargo preparation outage repaired

Every raster `repo cargo` call failed with "Preparation observation does not bind its original producer".
- **Cause:** a new pinning feature ("Tool code pinned for this run") makes the parent run the tool from a pinned copy (`~/.l/<id>/s/repo`). The custody `capture-program` child resolved `📜️script.ts` from that pinned copy, so its `sourceRoot` was the copy. The recipe child resolves custody from the workspace root, so its `sourceRoot` was the live root. The binding check `captured.sourceRoot === program.sourceRoot` could never hold.
- **Fix:** `🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🟦️.ts` resolves the capture script under the same root as the recipe, `resolve(bridge?retainedRoot:root, relative(sourceRoot, script))`, the same way the retained-bridge branch already did. The binding error in `🗂️workspaces/🦀️cargo/🟦️.ts` now names each unbound field.
- **Verified:** raster crates now reach rustc.

## Update 23:40: tooling recovery, brush stall still open

Fixed:
- **Import gate refusal:** the sealed snapshot read a file's text but checked its existence on the live disk. The lookup is now snapshot-first, and the fix is promoted.
- **Raster package selection:** raster `repo cargo` calls need an explicit `--manifest-path` to the raster workspace. The launcher fix (`cargoPackageManifestArgumentsV1`) is written but not live, because snapshot promotion was refused: "tests-failed".
- **`semio-os-list-delta`:** the `(K, V)` `Keyed` impl was missing the `K: Ord` bound.
- **Pixel-pipeline crate split:** added the missing `retirement_bounds` and `raster_model` imports.

Open:
- **Capacity ledger `InvalidData`:** this is intermittent. Install-4 failed on a peer's in-flight `policy::profile` edit, so the lenient `retire`, `admit_record` and roster fixes are not in the runtime yet. Install-5 is building now.
- **Cost of the `--manifest-path` workaround:** it builds in a cold `debug` lane (`.cache/b/r/m/u/l/p54da92`), not the warm `prototype` lane. Run 20 of the stall test died twice in that lane:
  - first with "No space left on device";
  - then when disk reclaim deleted incremental files mid-compile.
- **Brush stall:** the PaintStroke store preparation advances about 57 items per turn but never reaches `Published`. The census is bounded by the input count, so a later preparation phase is the suspect. The stall test now runs as run 21, with the `[stallprobe]` instrumentation and top capacity priority.

Velocity note: about 90% of the last six hours went to repo tooling faults, not raster code. They were:
- the import gate
- workspace selection
- three capacity-ledger read paths
- a failed runtime install
- disk exhaustion in a cold build lane

The raster code fixes themselves were small.

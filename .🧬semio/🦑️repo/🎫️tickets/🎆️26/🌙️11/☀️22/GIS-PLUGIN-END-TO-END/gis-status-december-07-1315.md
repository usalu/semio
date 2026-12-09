# GIS Status on December 7 at 13:15 CET

## Progress

The standalone GIS2D dev map was verified on December 6: a WebGPU frame with 49 real tiles. The remaining work is the signed path: native release Hub, then the s shell, then the `shell-first`, `shell` and `shell-index` browser acceptance stages (Terrain and Map editor/viewer, history, overlays, Space index). `supervisor.mjs` runs that whole chain unattended.

The current signed run started at 12:20 CET on a fresh cut. At 13:14 it had compiled 841 of about 2,145 units, with no compile errors and no churn restarts.

## Time to Finish

| Step | Estimate |
|---|---|
| Remaining native compile, about 1,300 units | 2–3 h; heavy Stdio crates compile one at a time under the memory gate |
| Final `os-hub` link (lto=off, 8 codegen units) | about 10 min, never measured in this configuration |
| Hub readiness, signed catalog publication, s shell playground start | 30–60 min; the shell builds its own WASM and components, partly cached |
| Three browser acceptance stages | 30–60 min |

The earliest realistic end-to-end acceptance is about 17:00–18:00 CET. This assumes no new peer breakage. Every attempt since yesterday has surfaced a different blocker after hours of compiling, so I can't promise that time.

## Problems Found and Fixed

| # | Problem | Fix |
|---|---|---|
| 1 | XLSX base editor: E0609 `action_refs`, E0061 arity | Fixed live by peers; verified in the cut |
| 2 | `[DIAG-UNIT]` heap diagnostic left in production code; it used a dev-only crate (E0433) | Restored the production call |
| 3 | Root router: loaders for `os`, `semio`, `cpp` removed from the registry but not from the script; then `commit` and `micro-commit` loaders accidentally dropped | Router made consistent; the commit skills still work |
| 4 | `repo cargo` broken for everyone: stale sealed kernels, snapshot-versus-origin root split in five preparation scripts | Snapshots promoted; preparation follows the issuing root; tests added |
| 5 | Final link failed: `cargo rustc -- -C lto=off` while Cargo planned the dependencies with `lto=thin` (bitcode only), so LLVM 22 bitcode reached Apple `ld` | Policy-level `nativeReleaseLtoOffOwners`; the hack is removed; a link test was added |
| 6 | Unit cache and compiler broker used different memory ceilings ("carries it" versus "refused"), so a unit could be compiled nowhere | One forecast predicate plus an `alone` admission flag (Rust wrapper rebuilt) |
| 7 | SQLite storage refactor left half-done by a peer (private `stages`, wrong error conversion) | Fixed; focused release check green |
| 8 | Release Hub build killed after 4 h by the non-renewable `native-child` loan | `native-release` class, sized by unit count, renewable, 24 h ceiling |
| 9 | `semio_hub_vcs` at 10.4 GB with `codegen-units=1` once lto=off moved all codegen into the crate | Codegen override to 8 units |
| 10 | Retained-cut build restarted forever: the rustc scheduler was prepared from the origin's `🧰️framework/Cargo.toml` | `schedulerSourceRootV1`: snapshot-only builds use the snapshot |
| 11 | Relaunches used fresh cuts, so peer edits invalidated most of the unit cache (about 4 h each time) | The loop reuses the cut after tooling failures; the cut holder renews it |

Detailed notes: [repo-pinned-partition-race.md](repo-pinned-partition-race.md), [rlib-canonical-member-names.md](rlib-canonical-member-names.md), [carry-ceiling-consistency.md](carry-ceiling-consistency.md), [release-deadline.md](release-deadline.md), [acceptance-selector-drift-audit-2026-12-06.md](acceptance-selector-drift-audit-2026-12-06.md), [gis-status-december-06-1530.md](gis-status-december-06-1530.md).

## Anticipated Risks

- More half-finished peer edits in the roughly 2,100-crate Hub graph. These surface as compile errors one at a time, hours apart.
- Other heavy crates over the 9,830 MB unit cap at `codegen-units=1` with lto=off. The binary IO registry is forecast at 10.8 GB and was admitted "alone".
- The final link and Hub startup have never completed in the lto=off configuration. The trusted-catalog publication and the private broker link have not been exercised since December 5.
- The s shell playground with `--source-cut=gis@<digest>` has its own native and WASM build.
- Browser acceptance: one audited selector drift (`data-map-renderer`), which only matters with `--expect-renderer`.
- Disk: 23 GiB free, below the 25 GiB soft watermark and above the 13.5 GiB hard floor.

## Resource Use

The machine is not saturated, and this is a deliberate trade-off. The Hub build compiles mostly one crate at a time because the scheduler gates by memory: heavy Stdio and Hub crates need 3–10 GB each on a 16 GB host. Load is about 2.5–3.7 of 10 cores, and memory is about 67% free between heavy units. Running a parallel whole-Hub `check --keep-going` starved the signed run of its 4,096 MB grant for 27 minutes, so the critical path now runs alone.

Agents: Sonnet workers fixed blockers 4–6 and 8–10 in parallel with the build, and a Haiku worker audited the acceptance selectors. Running agents that need no compiler alongside the build is cheap; parallel compilers are not (see the memory rule for this Mac). The fleet's unit cache served only a few remote hits, and no larger fleet machine claimed the oversized units.

## Long-Term Speed Improvements

1. **Hermetic, retained cuts end to end.** A cut-based build should read only its snapshot: scheduler, preparation, observation and admission. Items 4 and 10 were both root-split bugs. A single law test should assert that no file outside the snapshot is observed during a snapshot-only build.
2. **Keyed cache reuse across cuts.** Rebuilding everything because of an unrelated edit to a low-level crate dominates the turnaround (4 h per attempt). Per-crate public-API fingerprints, rather than full dependency source hashes, would let most dependents restore from cache.
3. **A cheap whole-graph gate before expensive builds.** One `check --keep-going` over the release graph finds every compile error in one pass. It should run on the fleet (or here, before the build starts) and block the signed build until it is green. That removes the "one error per 2–4 h cycle" pattern.
4. **A consistent release profile.** lto=off with `codegen-units=1` pushes heavy crates over 9.8 GB. Derive per-crate codegen units from measured peaks (the warden already records them) instead of hand-written overrides, and fail the plan early when a unit's forecast exceeds every reachable machine.
5. **Distribute heavy units for real.** The fleet should advertise a larger-memory worker class so that 6–11 GB units leave 16 GB Macs. Without it, the build is serial and memory-bound.
6. **Edit atomicity for shared refactors.** Peers left the registry, router, SQLite storage and diagnostic code half-done in the live tree. A pre-landing check (the crate compiles and the router loads) for multi-file refactors, or staged landings through the replica daemon, would stop broken intermediate states from reaching 50 machines.
7. **A first-class GIS acceptance target.** One `repo run @semio-tech/gis-plugin:acceptance-signed` operation should own cut capture, cut retention, relaunch on tooling failure, deadline class, and the browser stages. The relaunch and resume shell drivers in this ticket emulate it and should be promoted into the repository tooling.
8. **Structured failure reasons.** The 4 h cancellations surfaced as plain "build cancelled" with the cause buried in the stack. Every terminal state should print one typed cause line (deadline, warden, churn, compile) that drivers can act on without parsing logs.

## 18:10 Update

- The fresh-cut run passed the old 4 h mark without being killed, so the renewable `native-release` deadline works in a real run.
- `semio-hub-gis-gismap-viewer` is forecast at 10,708 MB with `codegen-units=1`, above the 9,830 MB per-unit cap. I added a pre-emptive 8-unit override (profile tests pass 22 of 22, not promoted mid-run) so a relaunch picks it up if the warden kills that unit.
- **Throughput finding:** after lto=off, the release-native profile still uses `codegen-units=1`. Every heavy Stdio member crate therefore runs single-threaded opt-level-3 codegen for 3–8 min at 5–8 GB while the other cores idle; the tail runs at 2–5 units per 10 min. The clean fix: when lto is off, release-native should use the Cargo default of 16 codegen units. That cuts both wall time and per-unit peak memory, and the per-crate overrides become unnecessary. I'll apply it after this run, since mid-run it would invalidate the cached units a relaunch depends on.

## 19:30 Update

- The fresh-cut run f348beb672ca compiled all 2,149 Hub units. It then failed in retained font preparation with a refusal that named no cause. `🔤️fonts/📸️prepared/🔏️retained.ts` now names the failing condition: root, manifest, packages, lock path or lock digest. Font tests pass.
- Promoting that change also promoted the snapshot-only law, which immediately refused the scheduler manifest. `schedulerCargoSelectionV1` derives the manifest from the tooling's `import.meta.url` (the origin checkout), while `schedulerSourceRootV1` had moved only the cwd to the snapshot. `schedulerSelectionInV1` now moves the scheduler manifest into the snapshot, so a snapshot-only build compiles its cut's scheduler and observes nothing of the origin. Helper tests pass 14 of 14; promoted.
- Relaunched on the same cut at about 19:35; the Hub units should restore from cache.

## 20:25 Update

- Building the scheduler from the cut was reverted. The scheduler is a host tool that belongs to the pinned tooling, so the snapshot-only law covers the scheduler cwd but not its manifest. Tests pass 13 of 13.
- The earlier units of cut f348beb672ca were not restored: lane `q074eaa` had been reclaimed under disk pressure (24 GiB free, below the 25 GiB soft watermark). `repo cache gc --reclaim=12GiB` brought the disk to 27 GiB free.
- The supervisor now accepts 1 to 4 jobs with at least 3,072 MiB per job (SQLite oracle updated, 6 of 6 tests pass). The signed build runs with 2 Cargo jobs and 6,144 MiB, and the broker still admits heavy units alone.

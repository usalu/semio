# Design: Sharing Work Between Concurrent `repo cargo` Requests

## 1. Diagnosis (measured on this host, 2026-12-05)

Input: the unit-cache lookup log of the shared store (`.cache/b/r/m/u/y/lookups*.jsonl`, 4224 lookups, 2117 misses, 8 lanes, 1.5 h of real multi-agent traffic). Script: `duplicate-units.py`.

| Finding | Number |
|---|---|
| Same unit key missed in more than one lane | **0** |
| Crates (crate, target, crate type) missed under more than one key | 366 (860 extra keys) |
| Cross-lane pairs of the same crate under different keys within 20 min | 460 |

So the existing per-unit single-flight claim in the rustc wrapper (`⚡️caching/🦀️cargo/🗃️unit-cache/🔒️lock`) already shares every *identical* unit in flight. Duplicate compiles come only from **key divergence**. Root causes of the 460 concurrent divergent pairs, with `extern:*` propagation and `CARGO_PKG_*` excluded:

| Root cause | Pairs | Who can fix it |
|---|---|---|
| Different Cargo profile (`debuginfo=2 split-debuginfo=unpacked` vs `codegen-units=256 strip=debuginfo` vs `lto=off`) plus the workspace frame (`--remap-path-prefix=.` vs `/semio/workspace`, `roots`, recorded name) | ~220 | Profile and frame policy (`🎚️mode/🦀️profile`, snapshot frame). Not mergeable: different outputs. Follow-up. |
| Only dependency keys differ (`extern`), propagated from a divergent dependency | 86 | Follows whichever root cause the dependency has |
| Feature unification (`args.features`, `args.cfg`), because `-p A` and `-p B` resolve features differently | ~40 | **Merging into one invocation**: one resolution for all parts |
| Build scripts (`RUSTC_WRAPPER`, `DEBUG`, `CARGO_CFG_*`) | ~30 | Profile policy |

Conclusion: merging requests into one Cargo invocation removes the feature-divergence duplicates and, more importantly, the *second concurrent Cargo process* (lane, jobserver, dependency graph, snapshot, restores, test binary link) that each overlapping request starts today. Under memory pressure that second process is what pushes the guard to critical. Profile divergence is the larger share. It needs a separate policy change (one profile per operation across producers) and is listed as a follow-up.

## 2. Merge groups in the scheduler (generic, event-sourced)

- `JobRequestV1.merge = {group, part}`. `group` names requests that one invocation can serve together. `part` is this request's contribution, opaque to the scheduler.
- `decideSubmitV1`: the exact key still dedupes first. Otherwise, if a **queued** job of the same group exists with fewer than `policy.maxMergedParts` parts, the request is attached to it with its part (outcome `merged`). The job's reservation grows to the largest part estimate.
- `started` closes the group: a running invocation has fixed arguments, so a later request opens a new job.
- The runner's work gets `parts` (ticket → part) at start and may return per-ticket exits. `completed.parts` records them, and the ticket state reports the part exit instead of the job exit.
- The part exit `split` means "this merged run did not decide your part". That ticket (runner or watcher) asks again alone, without `merge`, so a broken neighbour never fails a request and the diagnostics of a failure are always its own.
- Snapshot generation: the door snapshots **after admission**, so all parts of a merged job compile one snapshot taken after every part was submitted. That is the "same generation" condition, by construction.

## 3. `repo test-rust <crate>::<path>::<test>`

- Resolves the smallest selection: the crate name (`semio_x` or `semio-x`) gives the package from the Rust graph. When the second segment names an integration test target (`tests/<name>.rs` or `[[test]]`), the target is `--test <name>`; otherwise it is `--lib`. The rest of the path is the libtest filter, run with `--exact`.
- Runs `repo cargo --store=shared --configuration=prototype -- test -p <pkg> <target> --no-fail-fast -- <filters…> --exact` as a nested `repo` call inside its scheduled job, so the door snapshot, the capacity grant, the lanes and the unit cache apply unchanged.
- Merge group: workspace, configuration, store, target selector and the Cargo environment stamp. Part: `{package, target, filter}`. A merged run uses one `cargo test` with every package (`-p A -p B`) and every filter (libtest accepts several). Per-part verdicts are parsed from libtest output per test binary: `ok` when the part's test ran and passed, `failed` when it ran and failed, `split` when it did not run (compile error of a neighbour, no such test). The runner writes each part's output to `<scheduler dir>/merged/<jobId>/<ticket>.log`, and a watcher prints its own file.
- `--no-merge` turns merging off, for measurement and for exact single-request semantics.

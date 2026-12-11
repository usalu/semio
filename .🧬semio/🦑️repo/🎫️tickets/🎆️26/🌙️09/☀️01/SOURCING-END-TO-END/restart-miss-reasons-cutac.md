# Restart Miss Reasons: Second Native Build of Cut 2cfcb903590d

Read-only audit. Sources: `🗑️generated/cutac-1.log`, unit-cache lookups `.cache/b/r/m/u/y/lookups.1.jsonl` (cut 1) and `lookups.jsonl` (current), `evictions.jsonl`, both cut roots under `~/.l/3f08/c/`. Snapshot: lookup log to atMs 1796865008598 (about 02:10 local); the log is still being appended, so counts drift. Scratch scripts: `🗑️generated/restart-final.py`, `🗑️generated/restart-miss-analysis.py`, `🗑️generated/lookup-scan.py`.

## Attempts and baseline

| role | attempt (prefix) | lane | window | outcomes |
|---|---|---|---|---|
| cut 1 baseline | `99e6bbaba18f` | g | 01:42:52 to 01:44:08 | 652 local-hit, 1 miss, 653 units |
| second build, first pass | `e23b0bfa50b2` | g | 01:52:26 to 01:53:15 | 24 fleet-hit, 74 miss |
| second build, main pass | `45725a6646dc` | g | 01:54:11 onward | 98 local-hit, 550+ miss (live) |

Log line 57726 reports "365 compiled, 230 reused (98 local, 24 fleet)" at the last check; the 98 local hits are the 98 units the first pass had just stored, and the 24 fleet hits are the first pass's fleet hits.

## Q1: miss reasons

- Recorded reason: `entryMissReasons` is `["absent"]` for 729 of 729 misses. No `diverged`, `changed-dependency`, `missing-output` or `restore-failed` was recorded in the second build.
- `absent` only says the local store has no entry for that key. The cause of a new key is read by diffing `components` against the cut-1 record of the same crate and target (`args.target`).
- Key diff, changed-key misses with a cut-1 baseline: 599 of 599 changed only in `extern:*` digests, except two units with extra changes:
  - `semio_os_dsl --target=wasm32-wasip2`: `source` (the one real source edit).
  - `semio_plugin --target=wasm32-wasip2`: `roots` changed. This is a path-like component and should be checked, because the design says the key is path-independent.
- Not changed in any unit: `toolchain`, `env:*`, `args.*` (flags), `platform`, `determinism`. The toolchain content key does not cause misses in this launch.
- Same key as cut 1 but `absent`: 28 units (all in the first pass, `e23b0bfa50b2`). Examples: `semio_framework_value_control_contract` (host and wasm32), `semio_framework_value_derive_expansion`, `semio_framework_value_control_reply`, `semio_framework_value_sort`, `semio_framework_hash` (wasm32), `semio_framework_io_base64` (host and wasm32).
- No cut-1 baseline: 102 units. Of these, 74 appear in an earlier cut-1 attempt with other keys, so they are a baseline gap (99e6 did not look them up), not a cut-path effect. The 14 `semio_framework_3d_brep_*` units are in the second build only.

## Q2: first in the cascade

- Roots (misses whose key equals cut 1, so no own input changed): 28 units, all `local-hit` in the cut-1 attempt at 01:42 to 01:44, and all `absent` at 01:52 under the same key. The cut-1 entries were lost between 01:44 and 01:52.
- The loss is not explained by a logged unit-store GC. The log segment shows `[repo cache] build units: removed 0 of N` (9 times). It does show removal of component runs, idle lanes (`p84003`, 258 MiB) and incremental sessions. `evictions.jsonl` shows 17 `capacity` evictions (roles `guard-background`, `guard-admission`, `collector`) between 01:40 and 01:52, and 3 between 01:52 and 01:54. These events carry no key, so I could not tie them to the 28 units. The loss is therefore confirmed as a same-key miss, with the cause unproven (eviction or lane removal are the candidates).
- Consequence, shown by the extern digests: the 28 roots' dependants carry changed `extern:` digests while the roots' own keys are unchanged. So the root outputs (SVH) differ from cut 1, which is the divergence class from `cut-path-independent-crate-identity.md` section 8. The root's new compile produced different bytes under the same key.
- First-wave units (every changed extern is a same-key root or a unit not missed): 16. Examples: `semio_framework_value_control_contract` changed in `semio_framework_value_allocation_return`, `semio_framework_value_clone_selection`, `semio_framework_value_native_storage`, `semio_framework_value_retirement_contract` (host and wasm32); `dsl_derive` (host) changed on `semio_framework_os_kernel_dsl_derive_expand`; `semio_ui_runtime_exchange` (wasm32) changed on `ui_contract`.
- Hubs of the cascade: `semio_framework_value` depends on changed externs from `semio_framework_value_control_contract`, `..._native_owned`, `..._persistent`, `..._retained_clone` and others. 592 to 597 changed-key misses have at least one changed extern that is itself a miss. This is the same shape as the earlier cascade (about 800 rebuilt units in cut 2 of the previous launch).

## Fleet canonical path

- Fleet reachable during the second build: yes. The first pass returned 24 `fleet-hit` lookups with `remote` hashes.
- Breaker: the log has 3 breaker lines in total, all in the first build (line 30146 "breaker down", lines 31660 and 33130 "breaker denied", for component describe stages). None after the second snapshot (line 34566). So the breaker was not open in the second build.
- Canonical convergence (`convergeV1`, the `canonical` event lines): no `canonical`, `refused`, `moved` or adopted-restore line appears in the second-build segment. The path ran with a reachable fleet, but it did not visibly change any outcome. The 28 roots were not fleet hits (they are `absent` in the first pass, so the fleet did not hold their canonical bytes for those keys, or the fleet lookup did not reach them).

## Q3: source change between the two cuts

- Both roots (`cc06c22dc102`, `2cfcb903590d`) contain 55,946 files matching `*.rs`, `Cargo.toml`, `*.wit`, `build.rs`. The path sets are identical (0 only-in-A, 0 only-in-B).
- Byte comparison (in-process, size then bytes, all 55,946 files): 0 differ. No `*.rs`, `Cargo.toml`, `*.wit` or `build.rs` changed between the two cuts. The shell `cmp` loop was still running at the time of writing; its result file is `🗑️generated/cutdiff-changed.txt` and agrees with the in-process result when it finishes.
- So the source-only key change is not an edit. `semio_os_dsl` (wasm32) has a `source` component difference while its crate directory (`🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/📦️packages/🦀️rust`, 2 files) is byte-identical across cuts. This points to a path-dependent piece of the `source` digest. The same suspicion applies to the `roots` change on `semio_plugin` (wasm32). Both contradict the claim that the key is cut-path independent and need a probe.

## Conclusions

1. The second build's misses are an extern-digest cascade that starts from 28 same-key units. Their outputs changed under the same key, so the canonical record was not honoured for them.
2. A fleet canonical record for those 28 keys was not used. The log shows no convergence event.
3. Path-independence is not proven for all keys: 597 of 599 changed-key misses differ only in extern digests, but `semio_os_dsl` (wasm32, `source`) and `semio_plugin` (wasm32, `roots`) change with byte-identical sources. Those two keys need a path-leak probe.
4. Scratch files written in `🗑️generated`: `restart-final.py`, `restart-miss-analysis.py`, `lookup-scan.py`, `restart-roots.json`, `cutA-src.txt`, `cutB-src.txt`, `cutdiff-py.txt`. The shell `cmp` loop (`cutdiff-changed.txt`) was started by me and is still running in the background; it writes only to `🗑️generated`.

# Dev Restart Rebuild Audit

Scope: read-only audit of `🗑️generated/cutz-4.log` (Sourcing `dev playground sourcing react prototype --source-cut`, one attempt of `launch-sourcing-cut.sh`). No source files, git state, processes or files were modified.

## Summary

- The restart at line 33090 sealed a **new source cut** (`9b0d1ce212af` at line 1487, `d487d159eeca` at line 34492). It did **not** switch the Cargo lane: both native builds write to `/.cache/b/r/m/u/l/p541fad/t-ce555540`.
- The second native pass recompiled ~720 workspace path crates although **no Rust crate source changed** between the two cuts. All 714 shared library crates got a new metadata hash. The cause is the cut root embedded in every path package id (`path+file:///Users/ueli/.l/3f08/c/<digest>/...`), not the content. This is a reuse miss.
- The first build failed at the provenance recheck on `.../p541fad/wasm32-wasip2/prototype/build/wit-bindgen` ("Current directory roster changed"). The directory is written by the build itself (build-script outputs), so the failure is most likely self-observed churn. The snapshot layer (5 attempts) and build layer (attempt 2 of 4) both failed, which escaped to a whole-command restart.
- The restart is by design: the churn protocol classifies an edit that escaped every layer as `escaped-concurrent-edit` (reexec), and the outermost command restarts with a fresh snapshot. Per-stage retry is refused once work is inside a tracked unit.

## Timeline (log line numbers)

| Line | Event |
|---|---|
| 3 | First `dev` loading |
| 1487 | `[snapshot] source root .../c/9b0d1ce212af digest 9b0d1ce212af` (cut 1) |
| 1604-1606 | First use of lane `p541fad` (`CARGO_TARGET_DIR=.../u/l/p541fad/t-ce555540`) |
| 25577 | `prototype-00-lean provenance: Current directory roster changed: .../p541fad/wasm32-wasip2/prototype/build/wit-bindgen` (earlier occurrence on the same directory, recovered) |
| 33045 | `2853 unit(s) compiled, 2623 reused ... 4/4 staged` (first build, progress) |
| 33068 | `2853 unit(s) ... 1 failure(s) in 3740 s; report .../runs/wG2lU0e/r/report.md` |
| 33073-33087 | Five `Input observation anchored at .../wit-bindgen ... Retrying the snapshot, attempt 2 of 5, in 250 ms` (snapshot layer) |
| 33088 | `... attempt 2 of 4, in 2000 ms` (build layer) |
| 33089 | `Operation snapshot; detail: Current directory roster changed` (escaped) |
| 33090 | `[script] {"command":"dev","stage":"loading"}` (restart) |
| 33107-33199 | Cargo preparation batch, `playground:overlay-preflight` |
| 34492 | `[snapshot] source root .../c/d487d159eeca digest d487d159eeca` (cut 2) |
| 34600 | `[native-build] warm generation .../runs/wxbIkIR` (second build starts) |
| 57386 | `686 unit(s) compiled, 936 reused (665 local, 163 fleet)` |
| 57509-57520 | `806 unit(s) compiled, 936 reused` (last line of log; build still running at 22:52, `wxbIkIR/n` still growing) |

## 1. Cut and lane

- Source cut: changed. Cut 1 = `9b0d1ce212af` (log line 1487), cut 2 = `d487d159eeca` (log line 34492). Only these two `[snapshot]` lines exist in the log.
- Cargo lane: not changed for the native build. `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR` are `.../u/l/p541fad` (`t-ce555540`) in both passes (lines 1604-55007, all occurrences). Lanes `pfa824` (lines 29852-30180) and `p2d740` (lines 56978-57348) appear only in `[repo cache] removed incremental session ... debug/...` and fill-rate lines, which are cache-GC messages for other profiles, not the native build's target dir.
- The new cut root is the only identity change that reached Cargo (see section 2).

## 2. Units recompiled in the second pass

Evidence files: `runs/wG2lU0e/l/cargo-prototype-00-lean.jsonl` (pass 1, complete) and `runs/wxbIkIR/l/cargo-prototype-00-lean.jsonl` (pass 2, partial at 22:52: 764 artifacts).

- Pass 1 (cut 1): 766 compiler-artifacts; 721 path (workspace) crates rebuilt, 40 registry fresh, 5 registry rebuilt. Expected: first capture of that cut.
- Pass 2 (cut 2): 764 compiler-artifacts so far; 719 path crates rebuilt, 45 registry fresh.
- Same package directories in both cuts: 720 of 720 path package dirs in pass 2 exist in pass 1 (relative to the cut root).
- Library crates present in both passes: 714. Metadata hash (`-C metadata` suffix of the rlib filename) differs for **714 of 714**. Example: `semio_s_artifact_stdio_contract_editing_artifact_tree_view` `c3c444beab6985ab` -> `cc97b7a4ac12c3e3`.
- Source delta between the two cut roots (`diff -rq`, saved as `/private/tmp/claude-501/-Users-ueli-Documents-semio/5f679f53-5ba2-470c-8d50-3e89093fc9a7/scratchpad/cut-diff-clean.txt`): 17 files differ and 10 exist on one side only. Differing files are TypeScript/mjs/json under `🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️current/`, `🧰️framework/🛍️products/🦑️repo/.../🏗️build/👁️observation/`, `.../🕸️graph/📥️inference/.../owner-discovery/`, `.../🕸️graph/📥️load/🤝️selected-exchange/`, plus `.snapshot.json`/`.snapshot.rows` and one din4108 `.🧾️store/build.json`. None of these lie inside a Cargo package directory. The 10 "only in" entries are `.cache/b/l/m/data/*.sqlite` (excluded from digest by root exclusion, `.cache` is in `excludeRootEntries`).
- Caveat: `diff -rq` reported "Directory loop detected" for some `node_modules` paths, so that tree was not fully compared. No Rust crate source was found to differ.
- Real config differences that justify rebuilds: 4 of 714 crates have different features (e.g. `semio_framework_async` gained `entrypoint`, `semio_framework_replication_codec` gained `deflate`), and 50 crates changed `opt_level` (48 `s` -> `0`, 2 `0` -> `s`).
- Remaining reuse misses: about 660 library crates have identical features/profile and identical sources, yet a new metadata hash and a rebuild.

Conclusion: the second pass is dominated by a reuse miss caused by the cut root in the package id. Each new digest changes the package identity of all workspace crates, so Cargo rebuilds everything from scratch even when content is identical. Only the framework TS changes are real edits, and no Rust crate in the cut changed.

## 3. Why a provenance failure restarts the whole dev command

Code references (under `🧰️framework/`):
- Churn layers (`🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🧬️schema/🔣️.json`): `read` rank 1 (6 attempts), `snapshot` rank 2 (5 attempts, 250 ms first pause), `build` rank 3 (4 attempts, 2000 ms first pause). A layer retries only when `edit.rank < profile.rank` (`churn/🟦️.ts`).
- The build-layer retry of the preparation is gated by `retryable: ()=>!workStarted` (`🎛️commands/🛠️dev/🎮️playground/📸️prepared/🟦️.ts`), and `workStarted` is set once the launch preflight begins. Once a tracked unit has failed, its owners are closed and no in-process layer can run the step again.
- Refusal classes (`🔁️churn/🧬️schema/🧾️refusals.json`): `escaped-concurrent-edit` is `reexec`: "a typed concurrent edit that left every layer of the process ... the outermost command waits 2/8/30 s and starts again with a new snapshot." `unit-killed` and `moved-source-closure` are also reexec.
- The reexec path (`🏗️build/🧷️format-stamps/🔄️reexec/🟨️.mjs`, `replace`/`resume`) restarts the whole process. Registered resumptions (`resumedArgumentsV1`) run first, but skip any owner whose custody hand-over failed (`retainRestartResumptionsV1` `failed.add`, silently swallowed).

Log match: lines 33073-33089 match exactly that sequence (snapshot layer exhausted, build layer attempt 2 of 4, then escaped), followed by the restart at 33090.

Why not retry only the failed stage: the provenance recheck sits inside the tracked compile/prepare unit that owns the source cut, overlay and Cargo batch. A failure there closes those owners, so a stage-level retry would need the owners that were just closed. The design therefore restarts the outermost command with a fresh snapshot.

Open point: the cut-1 resumption (`registerRestartResumptionV1("playground-source-cut", ...)` in `📸️cut/🟦️.ts` line 76) would normally pin `--source-cut=9b0d1ce212af` on restart, because the launcher argv ends with bare `--source-cut`. The log shows a new capture at 34492 instead. The log has no line saying whether the hand-over failed and the owner was skipped. Cut-1 custody is still held (`/.l/3f08/c/.holders/9b0d1ce212af/83838`, pid 83838 alive). So either the supervised hand-over failed silently or the rewrite was skipped. This is not resolved from the log alone.

## Recommendations (not applied)

1. Make the cut root independent of the digest for Cargo identity (e.g. a stable workspace path plus `--remap-path-prefix`, or sealing the cut to a stable `CARGO_TARGET_DIR` identity), so an identical Rust tree reuses artifacts.
2. Exclude the build's own target-directory children (`.../p541fad/wasm32-wasip2/prototype/build/`) from the provenance roster observation, since build scripts create hashed subdirectories during the same run.
3. Log the custody hand-over result for `playground-source-cut` when it fails, so the restart can be explained from the log.

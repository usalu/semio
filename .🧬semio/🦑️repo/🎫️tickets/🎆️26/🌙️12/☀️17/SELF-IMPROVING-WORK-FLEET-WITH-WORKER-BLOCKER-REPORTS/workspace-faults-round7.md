# Workspace stage faults, round 7

## 1. `manifest path .cache/w/<hash>/🧰️framework/📦️packages/🦀️rust/Cargo.toml does not exist` (m07, m15)
- Producer: `materializeClosedWorkspaceV1` (`📚️library/🏗️build/🦀️cargo-closure/🟦️.ts`), the closed Cargo workspace mirror `<checkout>/.cache/w/<10 hex>`; used by the planning capture of `generate:prototype`. The manifest exists in the live tree; only the mirror was gone.
- Cause: the cache ledger area `cargo-closure` (`⚡️caching/💾️storage/🧾️ledger/🔣️policy.json`, `w`, unusedAge 1 h) judges the mirror directory and its `<hash>.complete` marker as separate units. Reuse only refreshed the marker, and the mirror holds symlinks plus two generated files, so the directory looked unused after 1 h and was collected while the marker stayed.
- Already in tree (04:50, after the m07 04:34 / m15 04:00 failures): `mirrorIntactV1` rebuilds a mirror whose marker survived. New: reuse now also refreshes the mtime of the mirror directory so a used mirror is not collected. Test extended (aged directory and marker are refreshed on reuse); cargo-closure 14/0.
- Open: if the ledger measures recency from entries inside the tree rather than the directory, a mirror older than 1 h that is in use could still be collected; the intact check then heals at the next materialisation.

## 2. `snapshot-changed ... descriptor 3 ... writerAlive:true` (m11)
- Producer: the captured loader (`🏗️build/📥️source/🔏️closure/🍞️bun/🟦️.ts`, `changedFile('digest')` on the non-file stream branch of descriptor 3). `writerAlive` only means the parent pid is alive, so it does not show a race with a live writer. The log of that run was overwritten, no reproduction here.
- Existing remedy `withRecapturedSnapshotV1` (rerun from a fresh capture) was wired into the captured launchers but not into the sealed execution path (`🏗️build/🏛️sealed/📥️execution/🟦️.ts`), the entry of workers running sealed code. It is now wrapped there. Recapture test 2/0.
- Not proven: the exact reason for a different digest of 65 MB on the pipe; the owned auxiliary writer already fixed a partial-write duplication earlier.

## 3. m14 `Case-sensitive host filesystem required` and stack-only summaries
- No current log of m14 carries the refusal (last: native stage, Dec 18 15:28); the 06:15 lane-birth fix covers it, m14 workspace is ready. Making the funded case-sensitive lane a tools-stage precondition was not changed here (needs the lane owner).
- Stack-only summaries (`at async <anonymous> (...)`, `at async run`, `Recommendation: Increase parallelism ...`, `graph: ...`, `no output carries this task's header`): the emitting side appended `Cause: <last non-noise line>`, and stack frames, source excerpts, Nx performance report lines and graph notices were not declared noise; ANSI colour codes also defeated every pattern. Fix in `📣️blocker-report/🧬️schema/🔣️.json`: `ansi` strip (cause matching and summary rule), cause patterns `error: ...` and `*Error|*Failure: ...`, noise patterns for stack frames, bun source excerpts and carets, Nx report lines, `graph:`, unattributed notice, property dump lines. TS (`🟦️.ts`) and Python oracle (`🐍️.py`) updated, 5 vectors added; suite 15/0 (the peer-reported `snapshot-changed` vector passes).

## Blockers resolved
g1-m14-73, g1-m15-115, g1-m07-268, g1-m11-245, g1-m07-270, g1-m11-243, g1-m15-116, g1-m11-244.

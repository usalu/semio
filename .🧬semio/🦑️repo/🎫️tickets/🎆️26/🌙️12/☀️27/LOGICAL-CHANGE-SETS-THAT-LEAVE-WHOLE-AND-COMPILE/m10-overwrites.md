# ↩️ g1-m10, 27 December: overwrites and missing new files

Two stages, nothing landed. TypeScript only in `m10-overwrites-stage`; `m10-created-stage` also holds Rust that is **not compiled**.

## Cause
One publish pass of g1-m10 lasted about 17 minutes (04:12 to 04:29, 1,109 changes). During it the daemon took in nothing. g1-m21 (9 files) and g1-m16 (2 files) published in that time; m10 wrote over them, on the version before. Then g1-m21 saved four of its files again and dropped m10's lines. The daemon (sources e13d499a) also does not publish new files.

## 1. `m10-overwrites-stage` (11 files, both sides merged onto live of 04:54)

| File | Lines missing on live: others / m10 | Back after the merge | Decision |
|---|---|---|---|
| `input-funnel` | 1 / 30 | all of m10 except one combined import | 5 conflicts by hand, see below |
| `ShellHelpers/tree-windows` | 4 / 0 | 4 | accident: m10 changed other functions |
| `Window` | 1 / 0 | 1 | accident |
| `Window/tests/component` | 34 / 0 | 33, one import combined | accident: a whole test of g1-m16 |
| `World3dHost/scene-lanes` | 5 / 0 | 5 | accident: live called `selection.get()`, which `ShellScope` no longer has |
| `dispatch-target-and-view-state` | 0 / 11 | 11 | accident |
| `window-panes/staged-args` | 20 / 0 | 19, one import combined | accident |
| `tests/staged-arg-controls` | 13 / 2 | 13 | m10's 2 lines were replaced by m10 itself at 04:35: left out |
| `utility-and-tool-activation` | 1 / 6 | 6 | g1-m21's line was replaced by g1-m21 itself: left out |
| `Canvas2dHost/scene` | 1 / 0 | 1 | accident, same reason as `scene-lanes` |
| `ui/ShellScope` | 0 / 34 | 34 | accident: the callers on live already pass the new arguments of `useShellKeydown` |

`input-funnel`, by hand:
- Dropped files: m10's list instead of one file, inside g1-m21's new window lookup.
- Load gate: m10 removed the cancelling of passive camera loads on purpose (its `documentLoadWaitPolicyV1` on live already takes the origin). g1-m21 had only renamed a variable in that block. **m10's removal is kept; this is the one judgement to look at.**
- `declaredKind` of g1-m21 is kept everywhere.

False alarms of my first list: 6 files (reclaim, its test, `limits/crates`, `reactor/jobs`, `entry/tests`, draw `Cargo.toml`). m10 wrote on the current version there.

## 2. `m10-created-stage` (150 new files)
142 from g1-m10, 8 from g1-m21, checksums verified, list in `m10-created-files.tsv`. No open reference (import, export from, `mod`, `#[path]`, `include_str!`, manifest paths); files opened only at run time would not show. The main session put 3 more files live itself (`ui/retained/.../content`).

Found nowhere: `surface/paint/document` and `surface/paint/stroke` (10 machines did not answer; no Rust file under `surface/paint` uses them, so the manifest of g1-m07, `e9d72cb1d0…`, is proposed), `native-open-identity.json` (one native test), `received-pool.ts` (g1-m16), `semio-framework-jobs.js` (type import of a test, not checked).

## Order
`m10-created-stage`, then `m10-overwrites-stage`. No file of either is in `5a8-1-stage`, `common-batch-7-stage` or `crates-day-stage`. `m10-check-stage` is both together for the type check; never land it.

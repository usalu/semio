# Cargo member settle: a command waits only for the Cargo closure it needs

Paths relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/` (M). L = `M/📚️library`, B = `L/🏗️build`.

## 1. Root cause

Three waiters read the Cargo state of the whole checkout, whatever the command:

1. `B/📸️snapshot/🧱️module-cut/🟦️.ts` `settleModuleCutV1` called `missingCargoMembersOfCutV1` on every command (also `typecheck`, `test-file`). One missing concrete member in the root or framework workspace gave a row `cargo-member`, the settle re-captured every 2 s up to `maximumWaitMilliseconds` (120 s) and then refused with `BUILD_SNAPSHOT_MODULE_UNSETTLED` (the 122 to 134 s).
2. `L/⚡️caching/🦀️cargo/🚧️manifest-gate/🟦️.ts` ran `cargo metadata` over every workspace of the whole checkout for each `run`, `run-many`, `affected`, and refused all of them on the first bad manifest, wherever it was (the `use super::` crate root of `🏭️reserved` was one such case).
3. Same class, third layer: the edit-health wait (`M/🤝️shared-worktree/🔁️replica/🚒️edit-health`) waited for a broken Rust lane of a peer for `typecheck` (no scope) and for `test-file` (scope without a Rust row: "a lane without a row always waits").

## 2. Fix

New shared leaf `L/⚡️caching/🦀️cargo/🎯️need/` (schema-first: `🧬️schema/🔣️.json`):
- `cargoNeedV1` derives from the command words alone what Cargo coherence it needs: `none` (typecheck, test-file, every other command, and a `run` of a project with no crate and no declared crate root), `crates` (closure roots: `cargo` selection through an injected port = `snapshotCargoSelectionV1`; `run`: the crate the owner in `📋️build-owners.json` owns plus every crate folder its target declares as `root`), `workspace` (`run-many`, `affected`, a `cargo` or unknown project that cannot say: the old behavior).
- `cargoCoherenceV1` splits gaps into `blocking` and `held`. `none` reads nothing. `crates` derives the closure only when a member is missing: closure not derivable = blocking, derivable = every missing member is outside it = held. `cargoHeldNoticeV1` is the short en / de notice.
- Settle (`module-cut`): `settleModuleCutV1` takes a required `cargo` need (no default, no compat), `snapshotRunV1` (`B/📸️snapshot/🟦️.ts`) computes it from `request.operation`. Held members produce one notice, never a row. New reason text `cargo-closure`; `cargoWorkspaces` moved to the need policy.
- Manifest gate: need `none` is `skipped` (no TOML read, no Cargo); `crates` reads the package closure (keys the stamp per need), runs the `use super::` boundary check only on closure crates, runs `cargo metadata` and holds back a refusal whose offender manifest lies outside the closure (`outcome.held`, notice line). Offender detection now also reads `failed to load manifest for workspace member `<dir>``. A crate outside the closure with a `use super::` root is therefore held, not refused; a command that needs it is refused naming its manifest.
- Edit health: `snapshotEditHealthScopeV1` gives `typecheck` a new proof `typescript-only` (rust lane reads nothing, TypeScript lane still waits) and gives the named-test scope the same empty Rust row (schema enum, both types, fixtures, Python oracle updated).

Held crates are excluded from the command's coherence view and reported, not rewritten in the cut: no bytes are held back or rewritten (that would make the used-file verdict void for the workspace manifest). See residual 1.

## 3. Files

Created: `L/⚡️caching/🦀️cargo/🎯️need/{🟦️.ts,🧬️schema/🔣️.json,🧪️tests/🟦️.ts,🧪️tests/🧫️fixtures/🔣️cases.json}`; `L/⚡️caching/🦀️cargo/🚧️manifest-gate/🧪️tests/🧫️fixtures/🔣️scoped.json`.
Edited: `L/⚡️caching/🦀️cargo/🚧️manifest-gate/{🟦️.ts,🧪️tests/🟦️.ts}`; `B/📸️snapshot/🟦️.ts`; `B/📸️snapshot/🧱️module-cut/{🟦️.ts,🧬️schema/🔣️.json,🧪️tests/🟦️.ts}`; `B/📸️snapshot/🧊️frozen/📋️used/{🟦️.ts,🧪️tests/🟦️.ts}`; `M/🤝️shared-worktree/🔁️replica/🚒️edit-health/{🟦️.ts,🎯️scope/🟦️.ts,🧬️schema/🔣️.json,🧪️tests/🧫️fixtures/🔣️.json,🧪️tests/🐍️.py}`.
Input script (ticket): `🗑️generated/cargo-member-settle/live.ts`.

## 4. Tests and evidence

| Test | Proves | Result |
|---|---|---|
| need `🧪️tests/🟦️.ts` + `cases.json` (12 cases) | need and blocking/held per command; oracle: real `cargo metadata` accepts the tree without the held members exactly when nothing blocks | 25 pass |
| gate `🧪️tests/🟦️.ts` + `scoped.json` (10 cases) | TS-only target with a broken crate and a missing member: `skipped`, Cargo never asked; crate outside the broken one: `passed` + `held` + en/de notice; broken crate itself, declaring target, `run-many`, missing path dependency: `failed` naming the manifest; `use super::` crate outside / inside the closure: held / refused; Cargo oracle on the reduced tree | 23 pass |
| module-cut `🧪️tests/🟦️.ts` (14) | TS-only command on a cut with a missing member: returns at once, 0 reacquires, 0 sleeps, no notice; Cargo command outside the closure: at once, one notice; workspace need and incomplete closure: still refused after the bound | 14 pass |
| edit-health + Python oracle | typescript-only and named-test scopes drop a broken Rust lane and keep a TypeScript lane; `🐍️.py`: 0 mismatches | all pass except the capacity-admission test below |
| `📸️snapshot/🧪️tests/🟦️.ts` | wiring in `snapshotRunV1` (first run caught a wrong import path, fixed) | 50 pass |

Live harness (`live.ts`, real checkout, real registry): `typecheck`/`test-file` need `none` (0.1 ms); `run @semio-tech/semio-tech-play:build` need `crates` (9 declared Rust job roots, closure 1220 crates), coherence 0 blocking; gate `passed`, then `unchanged` on stamp. On a mirror of the real tree whose framework workspace lists a missing member: TypeScript-only settle 0 sleeps, 0 notices; `cargo --manifest-path <canvas crate>` settle 0 sleeps with the held notice; `run-many` blocks (workspace need, as designed).

Not verified live with the installed `repo`: `repo typecheck --local <file>` ran (80 s, correct result: my need-test type errors found and fixed) and `repo run @semio-tech/semio-tech-play:build --dry-run` stops at `Case-sensitive host filesystem required for a directory partition` on this machine, before and independent of this change. Both commands run the sealed implementation, which does not contain this change until it is promoted ("11 change(s) not promoted" notice), so the live commands cannot show the new behavior yet. The tree had no broken member at test time, and the shared tree must not be broken on purpose.

Failures not caused by this work: edit-health `the TypeScript compiler inherits the one retained edit-health admission` (`Edit health capacity admission failed`, host capacity); `used`/`snapshot` tests `pulls no test runner` (closure contains `vitest` through `testFileVitestDeclarationsV1`; my diff of `used/🟦️.ts` adds no import).

## 5. Residual risks

1. A Cargo command in a workspace with a missing member outside its closure now passes the settle and the gate, but Cargo itself loads the whole workspace and refuses at execution. Making it run needs the closed workspace of `B/🦀️cargo-closure` (`closedWorkspaceV1`, exists, unwired) behind `repo cargo`. Not done.
2. `run` of a TypeScript project whose graph `dependsOn` Cargo targets of other projects declares no crate root: the need is `none`; the Cargo step refuses on its own when it runs.
3. The closure of a large orchestrator (play: 1220 crates) costs 1 to 8 s under load; it is computed only when a member is missing (settle) or once per changed manifest set (gate stamp).
4. The sealed project graph read may still fail on a broken manifest; not checked.
5. Edit-health: a Rust lane truncated at its cap (20 files) is still waited for (conservative, bounded, only while its files were written within 60 s).

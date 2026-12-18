# Cargo closed workspace 2: the remaining whole-workspace paths run against their closure

Follow-up of `cargo-closed-workspace.md` section 6. L = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, C = `L/🏗️build/🦀️cargo-closure`, F = `🧰️framework/🔨️modules/🏃️process`, W = `L/🗂️workspaces/🦀️cargo`.

## 1. Verdict

All four paths now close to the path-dependency closure of the selected crates, with the unit identities and cache keys of the predecessor (its 13 oracle tests still pass, 392 expectations). Evidence is real cargo on scratch workspaces with a broken and a missing member, and one run on a scratch mirror of the real 961-member checkout. Not done: the g1-server run (section 5).

## 2. What was wired

| # | Path | Change |
|---|---|---|
| 1a | `-p` discovery of `repo cargo` (`W/📤️arguments/🟦️.ts`) | names are looked up first member by member in the members of the scope manifest (`packageDirectoriesV1`, tolerant of broken and missing members, testing collections excluded); only a name not found there takes the whole-repository discovery (which still refuses on a broken member and still reports unknown names) |
| 1b | owner preparation (`W/🛠️preparation/🟦️.ts`, new `C/🛠️preparation/🟦️.ts` `closePreparationV1`) | after the recipes of the selected packages ran, the preparation closes the selection; when closed it skips membership publication and the whole-workspace roster, binds the receipt to the closure (roster = closure manifests, `closure` digest in the hash), runs no `update --workspace` and runs `fetch --locked` through the closed manifest. The lock settle is offline first, then online once (`online` option of `closeCargoInvocationV1`), `lockWithinV1` holds in both. A stale lock refuses closing and the whole `update` path runs as before |
| 1c | relay-side preparation (`W/🟦️.ts` `prepareCargoWorkspaceInvocation`) | membership heal and lock refresh (both whole-workspace) are skipped when the preparation closes |
| 1d | `repo cargo` command (`W/🏃️command/🟦️.ts`) | closing now happens after preparation, so recipes that generate crates are inside the closure; `W/🟦️.ts`: a `presence` probe below a missing directory answers false instead of throwing, and `declaredPlan` skips an unparsable candidate manifest (both were refusals caused by a missing/broken literal member) |
| 2 | `runCmd`/`runCmdStatus("cargo")` relay (`L/🏃️process/🟦️.ts`) | compile commands close through `closePlanningV1`; the closing is handed to the plan (`closing` of the planning request), spawn args and rebased stdout/stderr come from it; lease and provenance keep the original arguments. Retained snapshot checks stay whole |
| 3 | play component passes (`F/🏗️native-build/🧩️component-pass/🟦️.ts`, `🏗️native-build/🟦️.ts`, `🕸️units/📥️capture/🟦️.ts`; new `C/🕸️planning/🟦️.ts`) | the plan (`metadata` of the closure, unit graph), the lock currency step and the compile spawn of a pass run closed; closed plans equal the whole plan (unit graph byte-identical). `settleHubLock` and pinned-lock plans stay whole by design (lock authority) |
| 4 | snapshot lock settle, `rust-warnings`, direct spawns, broken sweep (new `C/🧰️direct/🟦️.ts`) | lock settle tolerates broken members (current lock stays, faulty members named; refresh refuses fast and names them); the broken sweep checks the loadable crates by `-p` and files the broken member as a `broken` row; `rust-warnings` with explicit `-p` does no member scan; `guest-framework-check` and the owner wire law close their invocation (`rewrite` option of `runOwnedCommand`) |

Duplicate cleanup: two parallel planning modules existed (`🔭️planning`, `🕸️planning`); the first was removed, the relay now uses `closePlanningV1`, and the redundant `lockSettled` flag was replaced by the `closing` field of the request.

## 3. Tests (all green)

| Suite | Result |
|---|---|
| `C/🧪️tests/🟦️.ts` (predecessor oracle: lock, metadata, units, keys) | 13 pass |
| `C/🕸️planning/🧪️tests` (swap cases JSON + Python, closed plan equals whole plan, handed closing, real closed compile prints checkout paths only) | 8 pass |
| `C/🧪️tests/🧰️direct` (JSON + Python model, broken member) | 12 pass |
| `W/🛠️preparation/🧪️tests/🧰️closed` (new; closure rosters JSON, independent Python 3.12 model, real `cargo fetch --locked` on the closed workspace, whole refuses) | 6 pass |
| `W/🛠️preparation/🧪️tests/🔒️closed-receipt` (new; through `repo test`, real `withPreparedCargoDependencyPairV1`, real cargo, broken and missing member: runs only `fetch` of the generated manifest, lock bytes unchanged, receipt current again, unrelated source change keeps it, closure manifest change renews it, whole workspace runs `update` + `fetch`) | 1 pass, 8 expectations |
| `W/📤️arguments/🧪️tests` (+ named package past broken and missing member, unknown name still refuses) | 7 pass |
| `W/🏃️command/🧪️tests` (real owner, real cargo) | 5 pass |
| capture tests | 6 pass (per fork) |

## 4. Live evidence on a scratch mirror of the real tree (`closed-live-2.ts`)

Root `Cargo.toml` with `does/not/exist` added to `members`; target `semio-framework-pack-json-source` (160 closure crates).

- `-p` selection: 0.02 s, manifest resolved.
- Closed preparation: 1.2 s, kind closed, roster 160 manifests; closed `cargo fetch --locked --offline`: 0.25 s, status 0.
- Whole `cargo fetch`: status 101, `failed to load manifest for workspace member`.
- Passes fork (`passes-closed-live.ts`, hub workspace, 5049 packages): whole plan 30.6 s, closed 5.0 s, 564 packages, 737 units, graphs byte-identical; with a missing member the whole plan fails and the closed one succeeds in 2.7 s.
- Broken-member scenario of the direct paths (`direct-broken-member.ts`): whole `check --workspace` 101, loadable selection `-p a -p b` exits 0.

## 5. Not done and risks

- **g1-server**: not run. `repo fleet why-not-ready g1-server` answers that no worker of that name is enrolled (the fleet lists workers `g1-m01..`), and the installed sealed `repo` does not contain these changes before a promotion; the compiler partition refusal is the other agent's work (`darwin-compiler-substrate.md`). Run `repo cargo -p <crate> check` there with a broken scratch member after promotion.
- The play driver end to end through `repo run` was not run (still refused by the manifest gate); dep-info/source-drift of the symlinked mirror in a real pass compile is unobserved. The plan and the unit graph are proven equal.
- Closed preparation relies on the root lock being current for the closure; otherwise the whole path (with `update`) runs and a broken member refuses it, by design.
- The tolerant `-p` lookup does not detect a package name duplicated outside the scope workspace and reads literal and one-level glob members only; anything else falls back to the whole discovery.
- Preparation receipts of closed and whole runs of the same selection share one receipt file and alternate.
- `lock-settle/🧪️tests/🟦️.ts` and `concurrency.test.ts` fail to import before and after (missing exports unrelated to this work).

## 6. Files

Created: `C/🛠️preparation/🟦️.ts`, `C/🕸️planning/{🟦️.ts,🧬️schema/🔣️.json,🧪️tests/…}`, `C/🧰️direct/🟦️.ts`, `C/🧪️tests/🧰️direct/…`, `W/🛠️preparation/🧪️tests/🧰️closed/{🟦️.ts,🧱️workspace.ts,🔣️.json,🐍️.py}`, `W/🛠️preparation/🧪️tests/🔒️closed-receipt/🟦️.ts`, `F/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🧪️tests/broken-member.test.ts`; ticket scripts `closed-live-2.ts`, `passes-closed-live.ts`, `direct-broken-member.ts`.
Edited: `C/🔌️invocation/🟦️.ts` (`online`), `W/📤️arguments/{🟦️.ts,🧪️tests/🟦️.ts,🧪️tests/🧫️fixtures/🔣️.json}`, `W/🛠️preparation/🟦️.ts`, `W/🟦️.ts`, `W/🏃️command/🟦️.ts`, `L/🏃️process/🟦️.ts`, `F/🦀️cargo-workspace/🟦️.ts`, `F/📦️artifacts/🏗️native-build/{🟦️.ts,🧩️component-pass/🟦️.ts,🕸️units/📥️capture/🟦️.ts}`, `L/🗂️workspaces/🦀️cargo/🔒️lock/🟦️.ts` (import), `F/🏗️build/📸️checkout-snapshot/🔒️lock-settle/{🟦️.ts,🧬️schema/🔣️.json}`, `L/🏗️build/💥️broken/🏃️sweep/🟦️.ts`, `L/🎛️commands/✅️verify/{🦀️rust-warnings,🧾️taxonomy-lanes}/🟦️.ts`, `F/🎛️owned-execution/🟦️.ts`, `🧰️framework/🔨️modules/🕸️graph/🛂️manifest/🏃️execution/🟦️.ts`, `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔁️rebuild/🟦️.ts`.
Removed: `C/🔭️planning/` (duplicate).

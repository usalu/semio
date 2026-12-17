# Pinning one source generation for the long authenticated CAD run

## Why the run died (run `20261215T145009114Z-612-0i88aq`)

The cargo build compiles in a copy under `~/.lv/o/...`, but four later readers use the live checkout because the target ran with `SEMIO_SOURCE_SNAPSHOT_MODE=off`:

1. Task phases `recheck:recipe|graph|envelope|sources|facts` (`native-build/🟦️.ts`, `recheck`) and the churn layer: `Input observation anchored at ...reported a change` -> `Operation build; detail: A task failed because its inputs were edited while it ran` (`churn/🧬️schema/🧾️refusals.json`). Every edit of any input of the live tree restarts or fails the build layer.
2. Cargo.lock refresh of the live `🌎️hub`: the scenario's own `repo cargo` calls enter `healCargoMembershipV1` / `refreshCargoLockBeforeAdmissionV1` (`🗂️workspaces/🦀️cargo/🟦️.ts:506,526`) with `root` = live checkout. That is the `cannot be refreshed ... semio-hub-wfc-apps was not found in workspace.dependencies` failure (stack: `refreshCargoLocksV1` -> `ensureCargoLockV1`). Only the copy in `~/.lv/o` was lock-immutable.
3. Scenario TypeScript loading, Hub component pass `settleHubLock` (`🧩️component-pass/🟦️.ts:923,1157`, `options.cwd` = live when `originCwd` equals `cwd`).
4. The acceptance gate itself (`🚪️acceptance/🟦️.ts`) refused anything but off + live roots, so the pinned route could not even be selected.

## What `SEMIO_SOURCE_SNAPSHOT_MODE` does (`🏗️build/📸️snapshot`)

- `off`/`0`/`false`: `snapshotDueV1` returns nothing, the door ignores any declared execution source, the command runs on the live tree.
- `digest`: runs live, only reports the digest of an existing persistent snapshot (never pays a first capture).
- `on`: commands of the policy run in `root` mode (child whose checkout is the pinned lane root); `run` stays `digest` unless the task declares `metadata.semio.executionSource: {kind:"snapshot",roots}`, then the whole invocation (graph, task, every stage) runs on the leased immutable lane root.
- unset: policy `defaultMode` is `on`.

It was turned off only because the first capture of a lane is a 185,186-entry clone. That cost is one-time: lanes are APFS `clonefile` copies of the newest free lane plus a delta capture (`🪟️copy`, `🪨️lane-store`, `⏩️advance`), so a second run pays only changed files. The 185k clone was never a per-run cost.

Guarantees of a pinned (`root`) run: one consistent cut (the door waits for a healthy tree first, `edit-health`, so half-finished peer edits are not sealed); graph read bound to that cut (`📌️read`); Cargo.lock / bun.lock rewrites made by the command are adopted back to the live tree only when the live file still holds the frozen content (`snapshotAdoptOwnV1`); declared outputs published back on success; at the end `frozenVerdictV1` compares the files the command used with the live tree and prints `verdict.void` ("N of the M files this command used changed on the live tree while it ran (first: ...)", en+de) without changing the exit code. That is the requested "N inputs changed since the pin" report; it already existed and is now reachable for this target.

## Design

The pin machinery already existed (`executionSource: snapshot`, no project used it). The missing piece was declaration plus the gate:

- `🌎️hub/📦️packages/🟦️typescript/📋️project.json`: `test-authenticated-cad` declares `metadata.semio.executionSource = {kind:"snapshot", roots:["🌎️hub"]}` (lane `source-2d2e2766`, no outputs). The run is then one pinned generation for graph, cargo copy, lock refresh, rechecks and scenario loading; peer edits reach only the next run and the end-of-run verdict.
- Gate (`🚪️acceptance/🟦️.ts`, texts en+de): inverted. The off switch (`snapshot-mode`) and a missing snapshot marker (`snapshot-marker`) are now refusals; repository, code and source root must still be one and the same root, which is now the lane root. The run no longer works without the pin, so the documented command drops `SEMIO_SOURCE_SNAPSHOT_MODE=off`.
- `off` stays as the global operator switch of the door (many laws and tool-development flows use it); the acceptance no longer allows it. Removing it globally would be a separate change.

## Tests (JSON driven)

- `🚪️acceptance/🔣️cases.json` + `🧬️cases.json` (schema extended with `pins`): contexts (pinned valid, off, unpinned, three root mismatches), refusals (19 rows incl. off+marker, unpinned, both), pins (declaration, resolved plan, lane id, outputs). Independent oracles: SQLite for gate and selection; the lane id was computed with Python `hashlib` (sha256 of the JSON roots, first 8 hex), not by the implementation.
- `🧪️law.ts` red first (3 failures after the cases changed: pins, refusal coordinates), then green after the change.
- Run: `cd 🌎️hub/🧪️testing/🎛️run/🚪️acceptance && bun test ./🧪️law.ts`: 6 pass, 1 fail. The one failure (`the actual release target owns live Hub acceptance through its Nx child authority`) is caused by another agent's in-progress edit (`host-capacity/🎫️gate` imports missing `../🧗️ladder/🟦️.ts`); I updated that test to inject `SEMIO_SOURCE_SNAPSHOT` instead of mode off but it could not execute.

Not verified: a real `repo run` (forbidden here). Open risks: the Hub scenario inside a lane root (state outside the checkout is the live machine state by design, but the Hub acceptance was never run from a lane); the end-of-run verdict will count every changed file of the closure when the run records no used files, so it can be noisy on a busy tree. `🌎️hub` must be a lane root only through this declaration; if cargo workspace discovery needs more roots the lane will say so at capture.

## The repo tool itself breaks from live source (run `20261215T203328185Z-64568-5thzeo`)

`repo` is a Go launcher that starts the live script `🏗️build/🚪️door/📜️script.ts`. That script is the only code that must run live, but it is not minimal:

- Before it reaches the sealed trampoline it dynamically imports, unguarded, `🏠️machine-state`, the consent gate, `🚪️door/🟦️.ts` (`findBuildDoorRootV1`) and `📸️snapshot/🧷️origin/🟨️.mjs` (`snapshotAdoptOriginV1`). I computed the static import closures (`static-closure-path.ts` in this folder): both `door/🟦️.ts` and `origin/🟨️.mjs` reach `🏗️build/📖️texts/🟦️.ts` -> `🗣️language/📣️progress/🟦️.ts`, which imports `fallbackTextV1` from `🗣️language/📖️catalog`. When a peer had that export half-edited, the link error was thrown outside every try/catch and killed the command with a raw `SyntaxError` (no sealed fallback ran). The sealed store itself was healthy (pointers promoted 15:49, checked 16:26).
- The try/catch with fallback only wraps `import("../🏛️sealed/🟦️.ts")` and `import("../🏛️sealed/🚦️trampoline/🟦️.ts")`; the trampoline's static closure is 606 files, contradicting its docstring ("Node built-ins and the store reader only"). A second live exposure: `agedMilliseconds` (4 h) promotes a drifted tree from live code, and the promoter modules are also loaded live.
- Another agent is currently adding `🏛️sealed/🚦️trampoline/🛟️fallback/` (`🟨️.d.mts`, schema, test at 21:25-21:31; the `🟨️.mjs` implementation did not exist yet and `📜️script.ts` already references it). I did not touch it.

Recommended completion of that work (not implemented here, to avoid colliding with that edit): (1) move the machine-state, consent, `snapshotAdoptOriginV1`, run-record tee and `findBuildDoorRootV1` calls out of the live script into the sealed door (`🚪️entry/🟦️.ts` `runDoorV1`), so the live script only resolves the root with Node built-ins and starts the stored generation; (2) make the trampoline import only the store reader and the stored-generation spawner statically, loading the promoter lazily inside its existing catch; (3) guard the remaining dynamic imports with the same `runStoredGenerationV1` fallback; (4) add a law that the static closure of `📜️script.ts` contains no module outside a declared allow-list (use the closure script as the oracle); (5) `SEMIO_REPO_SEAL=live` stays the explicit tool-development opt-in.

## Files changed

- `🌎️hub/📦️packages/🟦️typescript/📋️project.json`
- `🌎️hub/🧪️testing/🎛️run/🚪️acceptance/🟦️.ts`, `📜️script.ts`, `📖️texts/🔣️.json`, `🔣️cases.json`, `🧬️cases.json`, `🧪️law.ts`
- ticket: `source-pinning.md`, `static-closure-path.ts`

# 🔎️ Nx installation path in the native-caller test

## Result

- Test: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧪️tests/📥️native-caller/🟦️.ts`
- `repo test-file` on it: `FAILED, 0 passed, 1 failed`, suite `bootstrap-processes`, 51.8 s.
- Error: `ENOENT: no such file or directory, lstat '/Users/ueli/Documents/semio/.cache/nx/installation'`, raised in `cache:bootstrap-processes:nx-watcher-namespace`.
- No code change was made. The premise of the task does not match the code (see below).

## Where the path comes from

- The test file itself does not contain `installation` or `.cache/nx`. Its only Nx lookup is `require.resolve("nx/package.json")`, which goes through `node_modules`.
- The failing step is the fixture `fixture:nx-storage` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌱️genuine-birth/🟦️.ts`. It calls `realpath(machinePathV1(root, ".nx/installation"))`.
- `machinePathV1` (`🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts`) is the repo's own resolver. When `SEMIO_MACHINE_STATE_DIRECTORY` is declared, it maps `.nx/...` to `<state>/nx/...` and `.cache/...` to `<state>/...`. The protocol is in `🧬️schema/🔣️.json` (`moved`: `.cache` to `[]`, `.nx` to `["nx"]`).
- So `.cache/nx/installation` is the resolver's output under a declared state directory, not a hard-coded legacy path.

## Grep results

- A repo-wide search (excluding `node_modules`, `.git`, `.cache`, `.🧬semio`) finds no literal `cache/nx/installation` and no `"nx", "installation"` in framework sources, tests or fixtures.
- The remaining `.cache/nx` strings are only in ticket notes and logs (for example `FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/wave-1127/coordination.md`), which record the same ENOENT.
- Production code has no `.cache/nx/installation` literal either, so nothing else needed the fix.
- Hard-coded `.nx/installation` (no state declaration) appears in many tests and tools. The state-aware resolver is `machinePathV1`, which activation and retention code also use.

## State on this machine

- `.nx/installation` is a valid symlink to `/Users/ueli/Documents/semio/.cache/b/t/m/nx/1a4bbf52523edd8f76e7c5d28421254e22ab0d12a01eae0ff8592435862c5a6f`.
- `.cache/nx` does not exist.
- The Nx link was therefore published under the checkout's `.nx/`, while the test run looks under the declared machine state (`<checkout>/.cache/nx/`).

## Likely cause and next step

- Tooling was set up without a machine-state declaration, so the link went to `.nx/installation`. The test run declared a state directory, so `machinePathV1` looked for `<state>/nx/installation`.
- The resolver is already the repo's own. The fix belongs in how the test run's state directory and the Nx setup agree, not in the test file.
- Next step: check which component sets `SEMIO_MACHINE_STATE_DIRECTORY` for `repo test-file` and make `repo --tool=nx tools setup nx` publish under the same state. I did not run that setup, to avoid changing shared tool state while other agents are editing.

## Fix

### Root cause

- Both sides already used `machinePathV1(root, ".nx", ...)`; the disagreement was in the two inputs, not in two spellings.
- `repo tools setup nx` runs live with no machine-state declaration, so it publishes `<checkout>/.nx/installation`.
- A frozen-snapshot command (`repo test-file`) declares `SEMIO_MACHINE_STATE_DIRECTORY=<liveRoot>/.cache` (`snapshot/🟦️.ts`, `snapshot/📌️read/🟦️.ts`) and runs with `SEMIO_WORKSPACE_ROOT=<snapshotRoot>`. The protocol (`moved`: `.nx` to `<state>/nx`) then maps the lookup of `.nx/installation` to `<liveRoot>/.cache/nx/installation`, which never exists.
- Two defects add up:
  1. `machinePathV1` treated a declaration that is the root's own `.cache` as a move, so `.nx` left `<root>/.nx` although the state did not move at all.
  2. `genuine-birth` resolved the Nx installation and the Nx storage preparation against the snapshot `root`, not the original checkout that owns the stores (`capabilities.originalRoot`, as `frozenOriginOfV1` issues it).
- Verification pitfall found on the way: the snapshot is journal-incremental and lagged behind edits for about three runs (`copied 0/1`); check `~/.l/<hash>/s/repo-N/<file>` before trusting a result.

### Canonical location

`nxInstallationPathV1(originalRoot)` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔗️activation/🟦️.ts` = `machinePathV1(originalRoot, ".nx", "installation")`. It is the only spelling: activation (`tools/🟦️.ts`: `nx = dirname(nxInstallationPathV1(root))`) and every lookup (probe, sdk material, pristine, retention physical, store-bound run, genuine-birth) use it.

### Files changed

- `🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts`: a root whose own `.cache` is the declared directory keeps all its state (`.nx` included).
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🧪️tests/🟦️.ts`: new test for that case.
- `.../⚡️caching/🚀️bootstrap/🛠️tools/🔗️activation/🟦️.ts`: new `nxInstallationPathV1`.
- `.../🛠️tools/🟦️.ts`, `🔁️probe`, `📦️sdk/📊️material`, `📦️sdk/📥️source/🧊️pristine`, `🧹️retention/📥️physical`, `🧹️retention/🎚️store-bound/🏃️run`: use the shared function.
- `.../🧪️testing/🌱️genuine-birth/🟦️.ts`: new `originalRootOf(original, root)`; the tooling store, Nx storage preparation, graph cache preparation, tooling use storage and installation lookups all use the original root.

### Results

- `machine-state/🧪️tests/🟦️.ts` (incl. the new case): 1 passed, 0 failed.
- `nx-plugin/📤️arguments/🧪️tests/📥️native-caller/🟦️.ts`: the `ENOENT ... .cache/nx/installation` is gone; the fixture `fixture:nx-storage` passes and 16 of 18 tests pass. The 2 remaining failures are other defects, not the installation path:
  - `closeLingeringNxPipesV1 is not defined` (a concurrent edit of `🚀️bootstrap/📜️script.ts` and its pipe-linger module by another agent).
  - `A test reached the live repository store of the checkout .../s/repo-2`: the test builds `NativeScript(root, root, ...)` from the snapshot cwd without an `originalRoot`, so `repositoryCargoPreparationStorageV1(this.repoRoot)` in `native-orchestration/🟦️.ts` resolves the live `.cache` through the declared state. Same snapshot-vs-original class; needs `this.originalRoot` there and an issued `originalRoot` in the test. Not changed here.
- `nx-plugin/📤️arguments/🧪️tests/🟦️.ts`: passes the former ENOENT point and runs real Nx work in the `nx-watcher-namespace` birth; it was still running at my 290 s cap and was cancelled, so it is not verified green.
- `nx-plugin/📤️arguments/🧪️tests/📦️artifact-caller/🟦️.ts`: 1 passed, 0 failed.

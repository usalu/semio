# test-file blocked by cad Vitest config

Cause: the cad Vitest config (`✏️s/🧑‍💻dev/📐️cad/🧪️tests/🎚️config/🟦️.ts`) statically imported `readSpatialSessionHandoffV1` from the `📦️publication` module, which imports `@semio-tech/s-spatial-kernel-semio-session-ts`, which imports an unresolvable generated session package. Vite failed with ERR_RESOLVE_PACKAGE_ENTRY_FAIL. The reporter printed only the first stderr line, a Vite warning.

Fixes:
- New dependency-free `🔮️spatial-kernel/🧠️semio/🎟️handoff/🟦️.ts` holds the handoff reader. The cad config, `📦️publication/🟦️.ts` and the publication test now import it from there.
- `🔬️test-file/🧪️vitest/🟦️.ts`: new `testFileVitestChildReasonV1` reports the thrown error line, else the last stderr line. `readTestFileVitestOwnersV1` now defers an unloadable config's failure per file and refuses only if a requested file has no other owner.
- Test added in `🔬️test-file/🧪️tests/🟦️.ts`.

Verification: `repo test-file --dry-run` passes for a procedural file and for the cad layering test. The test-file suite's 2 Python oracle tests fail (unrelated); the new test passes.

## Follow-up: crash reason, script-style tests, stale snapshot

- Reporter: `testFileVitestChildReasonV1` now also takes the signal and prefers a panic line over the Bun banner. The Bun crash did not reproduce (swap was nearly full; likely transient).
- Root cause of the repeated cad refusal in real runs: the source snapshot of `test-file` only made the test file, its import closure and its member directory current. The Vitest project file and the declared config (with its import closure) were read from a stale lane, so the cad config still had the old `publication` import. `📸️snapshot/🧊️frozen/📋️used/🟦️.ts` now adds the project file and each declared config with its closure; test added in its `🧪️tests/🟦️.ts`.
- New rule `script-test` in `🔬️test-file/🔣️.json` (new rule key `within`: directory names, in the schema, the TypeScript matcher, the Python oracle and the Rust path matcher): a file below a `🧪️tests` directory that imports no runner and is owned by nobody runs as `bun-test`. Fixture cases added to `🧭️runner/🧪️tests/🧫️fixtures/🔣️.json`.
- `testFileDeclaresTestsV1` no longer counts `import {expect} from "bun:test"` as declaring tests, so a script that ran zero tests passes on exit status.
- Tool pin / refresh: the tool runs from a sealed snapshot. Edits reach it only through promotion (`SEMIO_REPO_SEAL=promote repo test-file --dry-run -- <file>`); I promoted twice. The pin sha is only the door script's hash, so it does not change when other tool files change.
- Result: `ts-tests-final.json` in `🗑️generated`: 78 passed, 0 failed.

## Leftovers closed

- Stale exception `🖱️pointer-routing/🟦️.tsx` removed from `🔬️test-file/🔣️.json` (the file is now `🟦️.ts`, an adapter that needs no exception).
- The 2 Python oracle failures were environmental, not code: no synchronized locked Python env (no `.venv`), so `provisionedPythonV1` returned null and the runner refused with `run.oracle-environment`. Fixed by running the documented `repo dependencies ensure` (installs from `pyproject.toml`/`uv.lock`, Python 3.14).
- Result: `🧪️tests/🟦️.ts` 56 pass / 0 fail and `🧭️runner/🧪️tests/🟦️.ts` 19 pass / 0 fail (the "failing fixture fails on purpose" lines in the log are the intended negative controls).

## Zero-touch Python environment

`🔬️test-file/🏃️run/🟦️.ts`: new `ensureOraclePythonV1` (ports `provisioned` and `ensure`). When no interpreter of the locked environment exists, an oracle run now synchronizes it itself through `NativeDependenciesScript.run(["python"])` (the same code path as `repo dependencies ensure`, under the invocation's issued control, capacity and cancellation), then proceeds. It refuses with `run.oracle-environment` only when the synchronization fails (the cause goes to stderr and onto the error's `cause`) or leaves no interpreter. Test in `🧪️tests/🟦️.ts` (temporary root without environment, stubbed ports: ensure once, no re-ensure, failing ensure, ensure that leaves no interpreter). Verified for real: moved the workspace environment away, `repo test-file` on the passing oracle created it (uv, 111 packages) and passed.

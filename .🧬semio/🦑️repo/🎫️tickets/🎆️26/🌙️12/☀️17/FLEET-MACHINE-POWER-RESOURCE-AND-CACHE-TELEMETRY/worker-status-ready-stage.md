# Worker status service installs itself through the ready loop

Goal: the worker status service (menu bar / tray) installs and keeps running by itself on every fleet machine (macOS, Linux, Windows).

## Changes

Module W = `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/`, ready sidecar R = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/`.

- `R/🧬️schema/🔣️.json`
  - new stage `worker-status` directly after `repo-mcp`: kind `repo`, arguments `["<W>/📜️script.ts","install"]`, timeout 1 h, `sourceRoots: [W]`.
  - new definition `SourceRootInputs` (skipped directories, skipped prefix `🧪️`, listing refresh 30 s).
  - `DegradedPolicy.stages["worker-status"] = {skips: [], withholds: []}`: three failed installs keep the worker Ready and withhold nothing (a missing row would have made a broken status service block `dependencies`, `tools` and `workspace`).
- `R/📂️source-roots/🟦️.ts` (new): `readySourceRootPathsV1(root, roots)` lists every regular file below the roots, sorted, without skipped directories and without `🧪️*` entries; links are never followed.
- `R/🟦️.ts`
  - `ReadyStageV1.sourceRoots`.
  - `measure` expands `sourceRoots` into the stage inputs (listing cached 30 s per stage).
  - `hashOf` hashes those files by bytes, like the native sources.
  - A change of any non-test file of W moves only the digest of `worker-status`, so it reinstalls.
- `W/📜️script.ts`
  - lifecycle dispatch per platform: darwin to `🍎️macos`, linux to `🐧️linux`, win32 to `🪟️windows/🟦️.ts`.
  - usage and docstring updated.
- `W/🪟️windows/🟦️.ts` (new): `runWorkerStatusWindowsV1`.
  - `install` runs `Install.ps1 -Worktree <worktree>` through `powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File` (the ports' `run` carries the 600 s timeout).
  - Maps exit 0 to `installed`, otherwise to `failed` with the last lines of stderr, in the `WorkerStatusResultV1` shape.
  - `status` reads the scheduled task `semio-fleet-worker-status` (`Running` gives `running`, else `stopped`).
  - `start`, `drain`, `stop` and `rollback` have no Windows counterpart (Install.ps1 is the only script) and are refused by name in both languages.
- Tests
  - new `W/🧪️windows-lifecycle.test.ts`.
  - new `R/🧪️tests/👷️worker-status/🟦️.ts`.
  - pinned stage lists, outcome queues, digest indices and the `adoptedTransition` indices in `R/🧪️tests/🟦️.ts` and `R/🧪️tests/🧫️fixtures/🔣️.json` updated for the sixth stage.

## Decisions

- Route: no new catalogue verb. A repo stage runs `repo <root-relative script path> install`, which is how repo-run scripts run (checked: `repo "<W>/📜️script.ts" status` works from the checkout root and prints the live agent state). A verb would add a CLI/catalogue surface for one script.
- Language: the ready loop already gives every stage `SEMIO_LANGUAGE` (`stagePathV1` resolves it with `resolveLanguageV1(CATALOG_LANGUAGES_V1, [], environment)` from the loop's environment: `SEMIO_LANGUAGE`, then the OS locale; no default, a refusal when none resolves). Nothing was added or invented; macOS/Linux `install` still refuse without it.
- Idempotence: macOS and Linux `install` return `unchanged` when nothing changed and exit 0. Windows `Install.ps1` always re-registers and starts the task; it exits 0 and reports `installed` (it does not distinguish unchanged).
- Inputs: all non-test files of W (Swift, TS, mjs, schemas, C#, PowerShell), not a hand-kept list, so new files are covered automatically.
- Windows `status` is the only extra Windows lifecycle command, because the task query is cheap; the rest stays refused instead of inventing semantics.

## Tests

- typecheck (repo MCP, 5 touched files): passed, 0 errors.
- `repo test-file` on W lifecycle tests: `windows-lifecycle` 2 pass, `linux-lifecycle` 3 pass, `lifecycle` 4 pass.
- `R/🧪️tests/👷️worker-status/🟦️.ts`: 3 pass (via `bun test` directly: `repo test-file` refused that suite because the pinned bazel tool is not provisioned on this host).
- `R/🧪️tests/🟦️.ts`: all pass except `a stage that ends with the retry exit of the repo command (75 ...)`. It fails identically with `worker-status` removed from the plan (verified by overriding `ports.stages`): the degraded readiness policy (3 attempts) changes the third sleep to the idle poll. Not caused by this change; left as is.
- Other failures in the full ready suite (`foreground.test.ts`, wrapper launch tests, `degraded` capability-fault) belong to concurrent unfinished work (`backgroundInstallation` flag is absent from the schema, etc.) and were not touched.

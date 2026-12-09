# repo test-file refuses framework UI component tests

## Symptom
`repo test-file` on `🖼️Panel/🧪️tests/🧩️component/content-width.tsx` (and any TS file under the framework project) failed with `Uncaptured implementation import refused: ../../../🧭️routing/🟦️.ts (imported by …/📦️packages/🟦️typescript/🧭️routing/🟦️.ts)`; a dry run failed with the same refusal on the `vite` entry in the Bun cache.

## Root cause
- The refusal comes from the closed-immutable-implementation Bun plugin of the captured tool process (`🏗️build/📥️source/🔏️closure/🍞️bun/🟦️.ts`, text in `⚡️caching/…/🔏️authorizers/🧭️sites/🧬️schema/🔣️.json`). It admits only files that are part of the tool's captured closure (the ~100 files the command uses).
- `readTestFileVitestOwnersV1` (`🔬️test-file/🧪️vitest/🟦️.ts`) evaluated each declared Vitest config with `import("vite")` + `loadConfigFromFile` inside that captured process. The framework DOM config `🧰️framework/🧪️tests/🧩️dom-components/🎚️config/🟦️.ts` is project code: it imports `repoTestArtifactEnvironment` from the repo library, whose chain reaches `🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts`, and `vite` itself loaded from the Bun cache. None of that is in the capture, so the plugin refused it.
- The routing module is a legitimate dependency, the capture graph is correct (a tool closure must not contain arbitrary project config code), and the refusal logic is correct. The defect is that executable project config was evaluated in the wrong process.
- The selection cache hides this only while neither the config nor any file it imports changed. The config closure includes the whole repo library, which peers edit constantly, so it nearly always misses.
- Second defect: `🧪️tests/📐️panel-fold/🟦️.tsx` is not matched by any include glob of the DOM config (`🧪️tests/*.tsx` is one level too shallow), so routing refused it as `vitest-unowned-dom`.

## Fix
- `🔬️test-file/🧪️vitest/🟦️.ts`: `evaluateSelection` now runs the config load in a plain `node` child (`policy.runtime`, through `runBudgetedTestCommand`: budget, cancellation, process-tree stop), under the project's `SEMIO_VITEST_POLICY` and `SEMIO_TEST_LEVEL`. The child prints the raw selection fields behind a sentinel; the parent derives the selection exactly as before. The process-wide env mutation and the serialising promise chain are gone, since the child env is isolated. The config never loads inside the captured tool process again.
- `🧰️framework/🧪️tests/🧩️dom-components/🎚️config/🟦️.ts`: added the include glob `🧪️tests/*/🟦️.tsx` below `🔨️modules/🖱️ui`.
- Regression test in `🔬️test-file/🧪️vitest/🧠️selection-cache/🧪️tests/🟦️.ts`: a config is evaluated in a separate process (pid differs, no `Bun` global).

## Verification
- Tool edits reach commands only after promotion (the sealed implementation; no `live` mode exists any more): `SEMIO_REPO_SEAL=promote repo test-file --dry-run <file>` promoted all kernels (it promoted the live tree, including peers' pending edits).
- `repo test-file` (MCP `test_file`): `content-width.tsx` passed (5 tests), `header-clipping.tsx` passed (4), `📐️panel-fold/🟦️.tsx` passed (3).
- `selection-cache/🧪️tests/🟦️.ts`: 11 pass including the new test; 1 fail, "nested Vitest config files resolve discovery from the invocation directory" (its scratch checkout has no workspace markers, so `repositoryVitestPolicyV1` throws in `findWorkspaceRoot`). That call is unchanged by this fix (identical on the old code path), so it is pre-existing and not addressed here.
- Note: the CLI `repo test-file` printed nothing and exited 130 from this agent's non-interactive shell; results were taken through the MCP tool.

## Follow-ups

### CLI exit 130 without output
- Not reproducible on an idle host: `repo test-file <file> </dev/null` (also `<&-`, piped, redirected) passes with exit 0 here; stdin and TTY play no role (no code path of the test-file route reads stdin or checks a TTY).
- Root cause found in the front door (`🏗️build/📸️snapshot/🚪️door/🟦️.ts`): its SIGINT and SIGTERM handler only aborted a controller, and every cancelled path (`"cancelled"` outcome, aborted controller, catch) returned a bare `130`, printing nothing. Any SIGTERM (the host memory guard / warden cancels with SIGTERM and writes a cancel record; `capacity status` showed 119 cancels) and any admission or tree-wait cancel therefore looked like a silent 130, and SIGTERM was even reported as 130 instead of 143. Reproduced: `kill -TERM` of a running `repo test-file` gave exit 130 and no line.
- Fix: new `snapshotCancellationV1` (door) records which signal arrived, prints a bilingual reason (new catalogue keys `cancelled.signal`, `cancelled.warden` with the warden cancel record line, `cancelled.gate` in `📖️texts/🔣️.json`) and returns 143 for SIGTERM, 130 otherwise. Test: "a cancelled command says why it ended and never ends silently" in `📸️snapshot/🧪️tests/🟦️.ts` (44 pass). Verified after promotion: SIGTERM gives exit 143 plus the SIGTERM line, SIGINT gives 130 plus the SIGINT line; an undisturbed run exits 0 with results.
- Not changed: a memory-guard cancel is still not requeued by the door (`retryAfterHostWardenCancelV1` exists for owners that admit themselves); it is now reported with its cause so the caller can rerun.

### selection-cache test "nested Vitest config files resolve discovery from the invocation directory"
- Decision: the fixture creates what a real workspace has; the policy must not resolve from an arbitrary directory because it derives the Vitest tool path, caches and coverage from the workspace root.
- Fix in `🔬️test-file/🧪️vitest/🧠️selection-cache/🧪️tests/🟦️.ts`: the scratch checkout gets `📋️project.json`, `package.json` with `workspaces`, and a `node_modules` junction to the installed one (the probe imports `vite` from the invocation directory). Suite: 12 pass, 0 fail.

## Unowned Test Files

### Two DOM tests refused as `vitest-unowned-dom`
- Cause: neither declared config includes `*.test.ts` below `🔨️modules/🖱️ui` (DOM config: `*.test.tsx`, `🧪️tests/🧩️component/🟦️.ts`), and the renderer's os DOM config includes only `🔨️modules/📺️renderer/**/🧪️tests/🧩️component/🟦️.ts|tsx`.
- Convention applied (no new globs): the DOM tests live in `🧪️tests/🧩️component/🟦️.ts(x)` next to the module.
  - `🪟️window-pane-exclusivity/escape-surface.test.ts` -> `🪟️window-pane-exclusivity/🧪️tests/🧩️component/🟦️.ts` (imports now `../../escape-surface.*.json`, `../../🟦️.ts`).
  - `🏛️ShellHost/🪟️panel-exclusivity/footer-open.test.tsx` -> `🏛️ShellHost/🪟️panel-exclusivity/🧪️tests/🧩️component/🟦️.tsx` (imports `../../../../🐚️Shell/...`, `../../🟦️.ts`).
- Both pass with `repo test-file` (2 passed, 0 failed, 0 not run).

### `repo test-file` and refused files
- The command returned 2 only when the result was `passed` and a refusal existed; the result itself (JSON status, tally) still said passed with `0 not run`, so any consumer of the verdict (MCP `test_file`, `--json`, the fleet) read success.
- Fix: `testFileRefusedV1` in `🔬️test-file/🟦️.ts` adds each refused file to `counts.notRun` and turns a `passed` result into `failed`; the command applies it before validation and exits 2 when nothing but refusals failed (1 on a real failure, 3 incomplete, 0 only for a clean pass).
- Regression test: "a refused file is counted as not run ..." in `🔬️test-file/🧪️tests/🟦️.ts`.
- Reaches commands only after `SEMIO_REPO_SEAL=promote`.

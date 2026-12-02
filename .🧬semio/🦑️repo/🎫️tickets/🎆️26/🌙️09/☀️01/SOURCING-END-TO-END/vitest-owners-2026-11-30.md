# 🧭 Vitest Owners 2026-11-30

Scope: the 25 repo files that use Vitest-only API (`vi.hoisted`, `vi.importActual`, `vi.importMock`, `vi.doMock`, `importOriginal`, `vi.mock` with a factory). Ticket files under `.🧬semio/` are excluded (not repo tests).
Three of the 25 are helpers, not test files (they import no test function from `vitest`, so no runner route applies): `🧩️component/🧰️harness/🟦️.ts` (Diagram), `🧰️vitest-setup/🟦️.ts` (presentation), `mounted-input/🟦️.tsx` (Canvas2dHost oracle).

## Before the fix (`repo test-file --dry-run`, per file)

Routed to Vitest (an owning config already includes the file): 17.
Refused (`runner.undeclared`): 5, listed below.

| File | Before | Owner declared | Fix |
|---|---|---|---|
| `🐾️pets/🧪️tests/🤏️pet-handling/🟦️.tsx` | refused, unowned dom | `🐾️pets/📦️packages/🟦️typescript` declares `🐾️pets/🧪️tests/🎚️config/🟦️.ts` | added `../../🧪️tests/🤏️pet-handling/🟦️.tsx` to the config's include |
| `📺️renderer/.../🧪️tests/🖼️icon-svg-preview/🟦️.ts` | refused, no rule (api source, owned by nobody) | react target `📺️renderer/.../🎯️targets/⚛️react` declares `🧪️tests/🎚️config/🟦️.ts` | added `engineSuite("🖼️icon-svg-preview")` to `engineTestSuites` |
| `📺️renderer/.../🧪️tests/🚪️program-retirement/🔁️callbacks.tsx` | refused, unowned dom | react target config | added `engineFile("🚪️program-retirement", "🔁️callbacks.tsx")` to `engineTestSuites` |
| `📺️renderer/.../🧱️elements/🕸️NodeGraph/🧪️tests/🖱️hover/async-pointer.test.ts` | refused, unowned dom | react target config | added the file to `engineTestSuites` |
| `📚️course/🧪️tests/📥️load-failures/🟦️.tsx` | refused, unowned dom | `📚️course/📦️packages/🟦️typescript` declares `📚️course/🧪️tests/🎚️config/🟦️.ts` | added `../📥️load-failures/🟦️.tsx` to the config's include |

No project file changed: all five owning projects already declare their config in `metadata.semio.vitestConfigs`, so only the config include lists were edited.

Edited files:
- `🧰️framework/🛍️products/🐾️pets/🧪️tests/🎚️config/🟦️.ts`
- `🧰️framework/🛍️products/📚️course/🧪️tests/🎚️config/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`

## After the fix (`repo test-file --dry-run`)

All five route to `vitest`. Confirmed for each file.

## Test runs (`repo capacity run --memory=1536 --cpu=1 -- repo test-file <file>`)

| # | File | Result |
|---|---|---|
| 1 | `🐾️pets/🧪️tests/🤏️pet-handling/🟦️.tsx` | FAIL: 0 passed, 1 failed (29 tests failed in the Vitest `node` environment; the suite needs a DOM, the pets config is `environment: "node"`) |
| 2 | `📺️renderer/.../🖼️icon-svg-preview/🟦️.ts` | FAIL: 1 of 3 passed, 2 failed (`result.text is not a function`, `source.arrayBuffer is not a function`, `expected ... length 2 got 1`; the jsdom environment lacks Response/Blob APIs used by the suite) |
| 3 | `📺️renderer/.../🚪️program-retirement/🔁️callbacks.tsx` | PASS: 1 file, 4 of 4 tests (4.8 s) |
| 4 | `📺️renderer/.../🖱️hover/async-pointer.test.ts` | PASS: 1 file, 9 of 9 tests (42.2 s) |
| 5 | `📚️course/🧪️tests/📥️load-failures/🟦️.tsx` | FAIL: 0 of 6 tests passed (`ReferenceError: window is not defined`; the course config is `environment: "node"` but the suite needs a DOM) |


## Open items
- Runs 1, 2 and 5 fail on environment, not on routing (all three route to Vitest): pet-handling (29 of 29 fail, needs `dom`, pets config is `node`); icon-svg-preview (2 of 3 fail: `result.text is not a function`, `source.arrayBuffer is not a function`, jsdom lacks the Web APIs used); course load-failures (6 of 6 fail, `window is not defined`, course config is `node`). Test bodies were not changed. Owner decision: give these files a DOM environment in their config, or fix the suite's environment.
- Result totals: 3 pass (program-retirement 4/4, NodeGraph async-pointer 9/9), 3 fail (pet-handling 0/29, icon-svg-preview 1/3, course load-failures 0/6).
- The three helper files (Diagram harness, presentation vitest-setup, Canvas2dHost mounted-input oracle) are not tests and stay unrouted.
- No wasm rebuild needed (TypeScript config and test-include changes only).

## Follow-up: environment fixes (coordinator request)

All three environment failures are fixed through their owning config. No test body was edited.

| File | Before | Fix (config) | After |
|---|---|---|---|
| `🐾️pets/🧪️tests/🤏️pet-handling/🟦️.tsx` | 0/29 (node env) | new jsdom config `🐾️pets/🧪️tests/🌐️dom/🎚️config/🟦️.ts` (`@semio-tech/pets-dom`), declared in the pets project `vitestConfigs`; removed from the node config | PASS 29/29 (8.5 s) |
| `📺️renderer/.../🖼️icon-svg-preview/🟦️.ts` | 1/3 (react jsdom config) | moved to the wgpu node config `🎯️targets/🧊️wgpu/🧪️tests/🎚️config/🟦️.ts` (its `Blob.text()`/`arrayBuffer()` need the node env); removed from react config. Ownership: wgpu project added to `test-file` `foreignProjects` (`🔣️.json`), the same mechanism that lists the react project | PASS 3/3 (8.6 s) |
| `📚️course/🧪️tests/📥️load-failures/🟦️.tsx` | 0/6 (node env) | new jsdom config `📚️course/🧪️tests/🌐️dom/🎚️config/🟦️.ts` (`@semio-tech/course-dom`), declared in the course project `vitestConfigs`, with the framework's `🧹️react-environment` setup file (ResizeObserver and pointer polyfills) as `setupFiles`; removed from the node config | PASS 6/6 (10 s) |

Results after the fix are from `repo test-file` under `repo capacity run --memory=1536 --cpu=1`. Logs: `vitest-owners-env-run-1.log`, `-2.log`, `-5.log` in the ticket's `🗑️generated` folder.

Note on course: a first run without the react-environment setup file failed 3 of 6 (`ResizeObserver is not defined`, then assertions that depended on it). Adding that setup file was the only change needed. The `Not implemented: navigation` messages in the log are jsdom's reporting of the intentional `location.reload` the suite counts; they are not failures.

Files edited in this follow-up:
- `🧰️framework/🛍️products/🐾️pets/🧪️tests/🎚️config/🟦️.ts` (pet-handling removed)
- `🧰️framework/🛍️products/🐾️pets/🧪️tests/🌐️dom/🎚️config/🟦️.ts` (new)
- `🧰️framework/🛍️products/🐾️pets/📦️packages/🟦️typescript/📋️project.json` (`vitestConfigs` + DOM config)
- `🧰️framework/🛍️products/📚️course/🧪️tests/🎚️config/🟦️.ts` (load-failures removed)
- `🧰️framework/🛍️products/📚️course/🧪️tests/🌐️dom/🎚️config/🟦️.ts` (new)
- `🧰️framework/🛍️products/📚️course/📦️packages/🟦️typescript/📋️project.json` (`vitestConfigs` + DOM config)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts` (icon-svg-preview removed)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧪️tests/🎚️config/🟦️.ts` (icon-svg-preview added)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🔣️.json` (wgpu project in `foreignProjects`)

The earlier rows 1, 2 and 5 in the table above are superseded by this follow-up. Wasm rebuild: not needed.

Final state, all 5 previously refused files: program-retirement 4/4, NodeGraph async-pointer 9/9, pet-handling 29/29, icon-svg-preview 3/3, course load-failures 6/6. No product or test bug remains among them.

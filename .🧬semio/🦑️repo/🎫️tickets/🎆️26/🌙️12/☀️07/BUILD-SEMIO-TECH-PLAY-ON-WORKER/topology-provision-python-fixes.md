# Topology, provision and pinned Python fixes

Three defects found while verifying [the watchdog](worker-liveness-watchdog.md), each fixed at its root.

## 1. Topology catalogue test (unknown key)

`renderMessageV1` (`🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts`) no longer throws for an unknown key or a missing value: it renders the neutral line (`fallbackTextV1`) and reports a finding (`onLanguageTextFindingV1`), so a new value of a closed set never takes a service down. `preflightTextV1` goes through it, so the test asserted a contract that was removed on purpose.

Fix: the test `the preflight catalogue ...` (`🗺️topology/🧪️tests/🟦️.ts`) now asserts the current contract: the key is rendered as the neutral line `preflight.nope`, a missing value keeps its `{name}`, and exactly the four findings `unknown-key:preflight.nope:en` and `missing-placeholder:preflight.mount.ok:{mount,type,source}` are reported.

## 2. Sealed companions

The replica imports `🔁️replica/🥾️entry/🟨️.mjs` dynamically (and the mesh gate closure statically), so it is part of the import closure and sealed as code. A companion is by definition a file no module imports, so the entry `.mjs` is removed from `sealCompanionsV1` (`🛡️resilience/🟦️.ts`, docstring and README section "What is sealed" updated). The `🐚️.sh` and `🔵️.ps1` launchers stay companions. The test asserting that no module imports a companion is unchanged.

## 3. Pinned Python on demand

Findings:

- Registry: tool `python` (`🧰️tools/🔣️.json`) is pinned by `🏗️build/🧰️toolchains/🔣️.json` `/python/interpreters/main/series`, provision command `repo tools setup toolchains python`; `uv` is the manager that resolves it (`workspaceTestPythonEnvironmentV1`, which by design never downloads).
- `repo test-file` already provisions managed tools on demand with progress (`🔬️test-file/🧰️needs`, `run.needs-verify` / `run.needs-provision`), but only for files that declare a need. A file that asks for the pinned Python declared none, so the runner tried to resolve it, printed "managed Python is unavailable" and the test failed with "run `repo tools setup all`". `SEMIO_TOOL_PYTHON` was a manual bypass.

Fix: `🔬️test-file/🔣️.json` `needs.sources` gets the source rule `python` (files that call `testPythonV1`, `managedTestPythonV1` or `requireTestToolV1` / `testToolPathV1` / `requirePinnedTestToolV1` with `"python"`): managed `uv` and `python`. The runner now checks them, provisions the missing ones through the repository tool setup (progress lines, cancellable) and checks again, like Chromium. A new test in `🧰️needs/🧪️tests/🟦️.ts` covers the rule.

Consequence on a machine that cannot provision (offline, or the tool setup fails): such files are reported `NOT VERIFIED` instead of failing late.

## Verification after the blockers were cleared

The tools partition fault and the broken `node_modules` link were repaired by others. `repo tools setup toolchains uv python` (run `20261215T212231989Z-26153-o5lwid`) found uv 0.11.6 and Python 3.14.4 matching their pins. The three suites then ran serially in one run without `SEMIO_TOOL_PYTHON`, the needs rule checking `uv, python` first (run `20261215T212259436Z-26855-smqze1`):

| File | Result |
|---|---|
| `🥾️provision/🧪️tests/🟦️.ts` | 23 pass |
| `🗺️topology/🧪️tests/🟦️.ts` | 82 pass |
| `🐕️watchdog/🧪️tests/🟦️.ts` | 9 pass |

Earlier: `🔬️test-file/🧰️needs/🧪️tests/🟦️.ts` run `20261215T205245427Z-85529-lrna4b`, 19 pass. The first watchdog attempt without the rule failed (`20261215T204914792Z-81337-ryq0kh`), the one with the rule was not verified while provisioning was blocked (`20261215T205045147Z-82942-ppnsdy`).

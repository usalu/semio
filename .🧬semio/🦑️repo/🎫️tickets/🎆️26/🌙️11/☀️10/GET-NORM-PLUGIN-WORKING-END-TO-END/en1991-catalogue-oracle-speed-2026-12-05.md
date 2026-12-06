# EN 1991 catalogue oracle speed (2026-12-05)

## Cause
Every Examples row called `steps.run_oracle_text` / `steps.run_oracle` in the shared step layer (`✏️s/🔌️plugins/📕️norm/🔮️oracles/🥒️steps/🐍️.py`), which spawned a fresh `python -I <oracle>` subprocess per row. Each process re-imported numpy, scipy.stats/optimize/integrate and sympy (about 0.75 s warm, 1.2 s cold). The row maths itself costs about 16 ms. The case has 347 rows (not 245), so 347 x ~0.8 s = ~270-300 s.
There was no quadratic lookup, no per-row table parsing and no recomputed invariant. The cost was pure interpreter startup and imports.

## Fix
`run_oracle` and `run_oracle_text` now run the oracle script in-process via `runpy.run_path(script, run_name="__main__")` with `sys.argv`, stdin, stdout and stderr redirected (`_run_in_process`, serialized by a lock). The script body re-executes on every call, so no state leaks between rows. SystemExit codes and exceptions still raise `AssertionError("oracle ... failed: <stderr>")` as before, including the exit 3 oracle-disagreement path. Third-party imports now load once per process. The shared engine change covers every caller: en1991, en1992, en1995, en1996, en1997 and the en1990, en1993, en1994, en1998 and en1999 check-outcome adapters.
Trade-off: the `-I` isolated-interpreter flag is gone. The oracle code is still the same independent script with the same imports.

## Timings (oracle adapter over every fixture row, in-process driver, .venv python 3.14)
| case | rows | before | after | identical outputs |
|---|---|---|---|---|
| en1991-catalogue | 347 | 268.5 s | 5.6 s | yes |
| en1992-catalogue | 72 | 32.3 s | 2.2 s | yes |
| en1996-catalogue | 94 | 45.9 s | 8.9 s | yes |
| en1997-catalogue (fixture cases) | 138 | 14.7 s | 5.3 s | yes |

Outputs were compared as complete JSON dicts per row id (all returned keys and values, exact equality) before and after; no row raised an error.

## Remaining hot spot (en1991, 5.6 s)
cProfile: about 3.7 s in sympy `subs` and `_find_localzeros` (closed-forms oracle, `🧮️closed-forms/🐍️.py`) and about 2.9 s in scipy `brentq` calls from 73 rows. Not touched, as the target of a few seconds is met.

## Contract failure (ids)
Cause: 13 Examples ids contained a dot (`oracle-e14-06-p0.5-c-prob`, `oracle-e13-10-v0.2-n10-factor`, `oracle-e14-03-phi0.02-c-o`, ...), which the contract's kebab-case rule rejects. It reported them as rows 273-278, 299-301 and 306-309, not as missing cells. These ids came with the oracle-driven rows another agent added to the feature. Fix: in the `🏋️en1991-catalogue/🥒️.feature` id cells only, dots became hyphens (`p0-5`, `v0-2`, `phi0-02`). Result: 347 unique ids, all kebab-case; the contract phase now passes in `repo test-file`.

## Quick-level case run (one repo job at a time)
`repo test-file` of the case, after the id fix: 347 executed, 344 passed, 3 failed (907 s, mostly waiting for capacity and a cargo build of the Rust subject). Two points:
- The Python oracle host could not be provisioned: its pinned packages (scipy==1.18.0, anastruct, sectionproperties and others) are not installable from the package index here, so the runner reported "no oracle result to compare against" for every row. This is an environment problem and is independent of the speed fix.
- The 3 failing scenarios are not named in the run log (the log is `en1991-oracle/tf2.log` in the scratchpad), so I could not attribute them. They are on the Rust-subject or parity side, since the oracle side agrees on every row (below).
Oracle side checked directly with the in-process driver over all 347 rows against the feature's expected values and tolerances: 0 disagreements, 6.0 s.

## Oracle host provisioning (root cause and fix)
The "scipy==1.18.0 / anastruct / sectionproperties not installable" errors were a symptom. The root `.venv` and the lock already carry exactly the pinned versions (scipy 1.18.0, anastruct 1.7.0, sectionproperties 3.10.2 ...). The failing environment was a venv built on the macOS system `python3` 3.9.6 (`pyvenv.cfg`: home = CommandLineTools), for which no such wheels exist.
Chain: `oracleHostPython` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🖥️host/🏗️materialization/🟦️.ts`) = `SEMIO_PYTHON || provisionedPythonV1(repoRoot) || "python3"`. The locked environment directory is keyed by the digests of `pyproject.toml` and `uv.lock`. Both were edited today (03:30 / 03:32) while the only synchronized environment (`.cache/b/d/m/python/environments/workspace-3b97251b6599d245`) dates from Nov 24, so the key no longer matched, `provisionedPythonV1` returned null and the host silently fell back to the system python3, then tried to pip-install 3.14-era pins into a 3.9 venv.
Fix: `oracleHostPython` now throws when the checkout declares a locked environment that is not synchronized (`pythonEnvironmentMissingV1`), and `materializePythonHost` turns that into a host problem ("run `repo dependencies ensure`") instead of a silent python3 fallback. `pythonEnvironmentMissingV1` is exported through the public toolchains module. The system python3 is used only for a checkout without `pyproject.toml`/`uv.lock`. The synchronization itself needs `repo dependencies ensure`, which was killed twice by the host memory guard and then queued in the scheduler; its result is under "Status" below.

## "No oracle result" is already a failure
`runPhases` (`⚖️parity/📋️orchestration/🟦️.ts`) pushes `no oracle result to compare against: <test>` into `problems`, and `testRunExitCode` returns 1 for any problem (and the host problems themselves are propagated the same way by `executeOne`). The earlier run indeed exited 1 for that reason, while the summary line counted only the Rust subject results (344 passed / 3 failed), which is why it looked like a pass for the oracle rows. No code change was needed; the guard exists and fired.

## The 3 failing scenarios and their root causes
Found in the lane's `reports/latest/📤️results.jsonl`:
| scenario | Rust | feature expected |
|---|---|---|
| e12-06-h-net-de | 28970.1155608 | 28971.5333426 |
| e12-08-flux-de | 75201.2013416 | 75206.1672627 |
| e4-01-mass-de | 864658.5285 | 864953.900128 |
Cause: the feature's expected values and the Python oracle used CODATA constants (`scipy.constants`: sigma = 5.670374419e-8, g = 9.80665) while the Rust kernel uses the normative sigma = 5,67e-8 (EN 1991-1-2 3.1) and, for the silo mass only, g = 9.81. The ratios match exactly (0.999934 and 0.99966).
Fixes: (1) Rust `part_4::silo_mass_t` now divides by 9.80665 like every other place of the crate (falling load, forklift, hazard checks); (2) the oracle (`🔮️oracles/⚖️compliance/🐍️.py`) now uses the norm constant `SIGMA_EN1991_1_2 = 5.67e-8` for E12.06 and E12.08, asserted against `scipy.constants` within 1e-4, so the independent derivation follows the norm text rather than the rounding of CODATA; (3) the feature's expected values for e12-06 and e12-08 were recomputed with that constant (28970.1155608, 75201.2013416); e4-01 mass keeps 864953.900128. The oracle driver agrees with all 347 rows after the change (5.4 s).

## Status / Not verified
- Done and checked: oracle driver over all 347 rows agrees with the (updated) expected values within tolerance, 5.4 s.
- Final verdict: after `repo dependencies ensure` synchronized the locked environment (exit 0, `workspace-1f94ceb9b14f4bba`), `repo test-file` of the en1991 catalogue feature PASSED (1 passed, 0 failed, 0 not run, 1612 s wall including capacity waits and the Rust build). The earlier attempt ended INCOMPLETE (snapshot-base-lock-busy, upload timeout); the retry took its snapshot normally (83 s) and the lock-busy did not recur, so no stale lock was investigated further.
- Unit test for the guard: new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🐍️oracle-host-python/🟦️.ts` (own file because `oracle-governance` imports `repository-scan`, which needs a script-process invocation and cannot run as a plain bun test). It covers: no pyproject/lock -> `python3`; pyproject only -> `python3`; lock without synchronized environment -> throws "repo dependencies ensure"; synchronized -> the environment interpreter; changed lock -> throws again; a nested directory under a root with a lock -> `python3` (bounded lookup); `SEMIO_PYTHON` wins. It uses `os.tmpdir()`/`mkdtemp` only.
- Root cause found while testing: `provisionedPythonV1` walked up past the given root, and the test runner's TMPDIR lies inside the checkout, so a temp workspace found the checkout's lock. `provisionedPythonV1` now takes `ancestors` (default true for sub-workspace callers); `oracleHostPython` and `pythonEnvironmentMissingV1` pass false, so an explicit checkout root bounds the lookup.
- Test result: `repo tools exec bun -- test ./🧰️framework/.../🧪️tests/🐍️oracle-host-python/🟦️.ts` -> 1 pass, 0 fail, 7 expects (includes the bounded-lookup case), run with the final code.

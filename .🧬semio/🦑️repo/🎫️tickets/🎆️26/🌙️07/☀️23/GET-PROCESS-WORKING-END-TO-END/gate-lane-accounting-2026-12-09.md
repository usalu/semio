# Gate lane accounting and the mislabelled lane wait (2026-12-09)

## Observed

Hub dev run (key `dSMa_jbeuD-MtsXco3pGmg`, pid 53089, 3000 MB) was marked `top` and still waited: "an earlier request has priority for the next reservation" and "command: general lane waits for room: needs 3000 MB, 512 MB free". Host spare was 3619 MB. Three running commands reserved 4096 MB each and observed 600 to 1750 MB.

## Causes

1. **Two ledgers.** `decideLaneAdmissionV1` (`🛤️lanes/🚪️admission/🟦️.ts`) summed `row.reservedMegabytes` (declared) per lane. The host decision (`decideHostCapacityV1`) charges `committedOf(grant)`: booked reservation while a grant ramps or retains, what it observes once settled (60 s settle in the shipped policy). With 3 x 4096 declared the general lane room was budget 14336 - reserve 1536 - 12288 = 512 MB; charged it was about 7800 MB.
2. **Priority was not the defect, the label was.** The host decision had admitted the request (top priority honoured: it was the head). The gate then overrode a lane refusal with reason `queue-order` (`🎫️gate/🟦️.ts`), so the lane wait printed as "an earlier request has priority". Side effect seen in every other waiter's log: the lane-refused head counted as "3000 MB admitted ahead" and blocked the whole queue.

## Fix (root, schema first)

- `📏️decision/🟦️.ts`: new exported `hostChargeViewV1(policy, host, ledger, nowMs)` holds the one charge (`ramping`, `reservationOf`, `unrealizedOf`, `committedOf`, `credits`); `decideHostCapacityV1` now calls it (pure extraction, same numbers; the SQLite oracle suite still passes).
- `🛤️lanes/🚪️admission/🟦️.ts`: `LaneRowV1.reservedMegabytes` replaced by `chargedMegabytes`; lane held sums use it. Schema `🛤️lanes/🧬️schema/🔣️.json`: new `Row` definition, `Ask` description says "charged".
- `🎫️gate/🟦️.ts`: lane rows are the same `seen` view the decision used, charged by `hostChargeViewV1(...).committedOf`; a lane wait now sets reason `lane`, not `queue-order` (also exempt from the "stopped waiting" shrunk wording like `queue-order`).
- New reason `lane` in `HostReasonV1` and `🧬️schema/🔣️.json` (enum, required messages, en: "its capacity lane has no room left for the memory the running work is charged", de: "ihre Kapazitätsspur hat keinen Platz mehr für den Speicher, der der laufenden Arbeit berechnet wird"). Remote agent mapping (`🌐️remote-execution/🛰️agent/🟦️.ts`) maps `lane` to `memory` like `session-cap`.

## Tests

- New `🧪️tests/🏧️lane-charge/{🟦️.ts,🐍️.py,🧫️fixtures/🔣️.json}`: hand-authored cases, independent Python oracle of the charge (retained/settled/ramping/unobserved) and general-lane room (interactive reserve, boundary need == room and room + 1). Case 1 is the observed bug (declared would wait, charge admits). A source test pins the gate wiring.
- `🛤️lanes/🚪️admission/🧪️tests/🟦️.ts`: rows use `chargedMegabytes`; the gate test asserts the refused second link step reads "capacity lane", not "earlier request".
- Run (pinned bun, `SEMIO_HOST_CAPACITY=off`, because the gate queue was jammed, see below): lane-charge + admission + lanes: 18 pass, 0 fail. All 97 host-capacity `🧪️tests/**/🟦️.ts` files: 609 pass, 30 fail; the failures are in untouched areas (elastic-curve `chargedHostMegabytesV1`, hold-and-wait timelines, warden MOUNTED, cargo-grant lock, head-of-line/head-yield from the earlier backfill ticket) and none reaches the lane code.
- Typecheck: `repo typecheck --local` was started on the changed files (`🗑️generated/lane-typecheck.txt`); it was still queued in the machine queue (4096 MB behind six requests, the jam this ticket describes) when this report was written, so the type check is NOT yet confirmed. The test runs above load every changed module under bun, which does not type check. Read the last lines of `🗑️generated/lane-typecheck.txt` (`exit 0` means clean).

## Live

- Code is read per process: every `repo` gate is its own bun process, there is no gate daemon, and the warden (`🛡️warden`) does not take lane decisions. So the fix applies to every process started from now on. Pid 53089 runs the old code in memory; no supported hot reload exists, and it was not killed (destructive). A restart of that process (re-run of the Hub dev run) is the only way it picks the fix up.
- While waiting for the typecheck, 53089 was admitted by the old code at its own pace (running since about 250 s ago) when one of the three 4096 MB jobs ended and the declared sum dropped. So "admitted by the corrected accounting" cannot be shown on that pid.
- Probe `probe-lane-charge-live.ts` (new code on the live ledger via `repo capacity status --json`): grants reserved 4096/805/4096 are charged 2323/805/1824, budget 14336; the general lane room is 7848 MB charged vs 3803 MB declared, a 3000 MB request is admitted under the charge. With the original three 4096 MB grants the declared room was 512 MB, which the new fixture case 1 reproduces and admits.

## Triage of the 30 failing host-capacity tests (second round)

Method: every one of the 124 host-capacity test files run alone with the pinned bun (`SEMIO_TEST_PYTHON_BINARY` set; no `SEMIO_HOST_CAPACITY=off` needed for any of them), the failing assertions read against the code and the notes of the other tickets (`capacity-tests-triage-2026-12-08.md`, `warden-victims-and-backpressure-2026-12-05.md`). Verdict: no production bug found, 1 environment, 1 order-dependence, the rest stale expectations of changes made on purpose today or the days before. Each was fixed at the root (oracle or fixture first, then the test), never by loosening an assertion.

| Failing test (files) | Verdict | Cause and fix |
|---|---|---|
| `📉️elastic-curve` (4) | stale oracle | observed charging: a settled grant is never charged below what it holds (`settledObservedHostMegabytesV1`), a grant without sidecar is charged its settled figure, not its whole reservation. Oracle `charge_of` gets the observed floor, a new `sidecarless` output; the "whole reservation" claims of the replay run against a new `whole` policy (no settling), the timeline expects the first admit at `settledAfterMilliseconds` (60 s) and at most warmup + convergence. |
| `📌️plan-booking` (3) | stale fixtures | the gap booking of a plan is bounded by `settledAfterMilliseconds` (now 60 s, the fixtures were 600 s old). Plans that must still book are 30 s old, one new assertion proves past-peak and young stops booking. |
| `⛓️hold-and-wait` (6) | stale scenario + oracle | a growth of a live parent is held by the physical room, no longer by the commitment budget (`growsParent`, CAD ticket 2026-12-05). The four-job scenarios now bind on physical room (other applications hold 4096 MB, 2048 MB of room) and the oracle exempts growths from the budget. |
| `🛡️warden/🧪️tests` (8) | stale expectations | compressed memory counts only when critical or growing; resume needs `resumeCalmSeconds` of calm and of suspension; victims need resident memory of 10 % of the deficit; the graph service host (`service host run`) is a service, never signalled, claim or not. `quickPolicy` zeroes the three timing numbers; the swap/compressed cases carry the growth rate and gain two cases (not growing: no signal; critical: counts); the claim test gets a service contrast; two tests now use a table that reflects SIGSTOP (a fake table that never shows the stop made the warden suspend twice, then correctly cancel a sheltered subject on a host below its guard line). |
| `🚨️swap-churn` (1) | stale input | the suspended subject needs `resumeCalmSeconds` of suspension: 30 s instead of 0. |
| `🦀️cargo-grant/lock-command` (1) | stale test | `cargoFrozenLockCommandV1` requires `--locked` and `--offline` (or `--frozen`) and also covers `metadata`, pinned by `🧊️frozen.test.ts`; the older fixture and SQLite oracle said `--offline` alone. Fixture and SQL updated, two rows added. |
| `🦀️cargo-grant` main (3) | environment | the oracle needs `tomllib` (Python 3.11+); the machine's `python3` is 3.9. Green with the uv Python 3.14 (`SEMIO_TEST_PYTHON_BINARY`); the canonical suite prepares its own tool. |
| `🧭️liveness` (2) | stale harness | the test transpiles `withHostCapacityV1` alone; the inherited-grant branch moved into `withHostCapacityAtDoorV1` (door observer). The harness now extracts that function. |
| `🪑️head-yield` (3) | stale oracle and fixture | the head of the line starts at `headOfLineMilliseconds` (60 s), not `bypassMilliseconds`, and the reservation ends at the shipped `starvedMilliseconds` (1800 s, the test hard-coded 300 s). Fixture waits and names follow. The "near head keeps the room for ever" case was a design that exists nowhere in the decision (see Follow-ups) and is removed with its oracle clause. |

Result: all 124 files run alone are green (776 pass, 7 skipped by design: the native CLI suites need `SEMIO_NATIVE_CAPACITY_CLI`). The `🪟️windows` order dependence is fixed in round 3 (below).

## Typecheck

Round 1 (my first changes, snapshot b3a35f4ef7cd): `typecheck: passed, 101 files, 4 errors elsewhere not counted`. Round 2 (all files touched in this round, `🗑️generated/lane-typecheck2.txt`): see the last section.

## Round 3: decisions and environment fixes

Decisions of the coordinator: the near-head rule stays removed (the decision never implemented it); growth of a live parent held only by physical room is intended, so nested work cannot deadlock against its own parent's commitment. Both are final, no open design item remains.

- Python: oracles run on the repository's pinned interpreter, never on the machine's `python3`. `resolvePinnedTestToolV1` / `requireTestPythonV1` (`🧪️testing/🧰️toolchain/🟦️.ts`) resolve through the tool registry (`SEMIO_TOOL_PYTHON`, then the managed uv install of the 3.14 series) when no runner binding exists, and refuse in English and German with `repo tools setup toolchains` as the remedy. The canonical suite runner additionally puts the directories of the bound tools in front of `PATH` (`pinnedTestToolPathV1`, `ntpath`/`posixpath` semantics, `Path` on Windows), so a test that spawns a plain `python3` also gets the pinned one. The 45 host-capacity test files that used `python3`, `Bun.which("python3")` or `testPythonV1() ?? "python3"` now call `requireTestPythonV1()`; the warden third-party jsonschema probe uses the pinned interpreter only. Test with oracle: `📌️pinned/🧪️tests` (`🐍️oracle/🐍️path.py`, six fixture cases for both path syntaxes).
- `🪟️windows`: `resetHostBlindNoticesV1(notify?)` (`📡️sampling/🟦️.ts`) clears the once-per-process notice of one sink; the test resets before and after, so it is order independent.
- Result: all 124 host-capacity test files in ONE shared bun process: 777 pass, 7 skipped by design, 0 fail.
- The managed interpreter was not yet provisioned on this machine when I ran (`repo tools setup toolchains python` queued behind the capacity head); I verified with `SEMIO_TOOL_PYTHON` and `SEMIO_TEST_PYTHON_BINARY` pointing at the uv CPython 3.14.4.

## Round 4: the pinned Python everywhere, the fallback API removed

- Script (input, kept): `require-pinned-python.py` (`scan`, `apply N SIZE`, `blanks`, `leftovers`) and `typecheck-batches.sh`. The script reads each file again right before writing and skips a file that changed in between (none were skipped). It converts `testPythonV1() ?? "python3"` chains, `Bun.which("python3"|"python")`, `process.env.SEMIO_(TEST_)PYTHON(_BINARY) ?? "python3"`, bare `python3` as the program of a spawn, first-found interpreter scans and the dead null guards (`if(!python)throw`, early returns, `skipIf(!python)`) to `requireTestPythonV1()` and fixes the imports.
- Scope: 1231 candidate files in 21 batches of 60 (tests under `🧰️framework`, `✏️s`, `🌎️hub`, `🎓️teaching`) plus the 14 host-capacity files of round 3. Other tickets' scratch scripts under `🎫️tickets` are not converted (they import by broken relative paths and are not suites).  The six staged copies in `GET-CODEBASE-RUNNING-END-TO-END-AGAIN` (audit7 and audit12 tools) that an early run had changed are restored to their exact previous content (they differed from HEAD only by my edit; `git status` for that ticket is clean again).
- Left on purpose: product code that names `python3` as a command under test (`🧩️units` command tests with `have("python3")`, the oracle-host-python materialization) and registry names such as `"python"` as a language or tool id.
- `testPythonV1` is removed (module, package re-export, protocol hint list, its two tests, the native-table fixture text). New test: a `python3` on the machine PATH is never used; `resolvePinnedTestToolV1` ignores PATH and the pinned interpreter really is a Python 3.14.
- Typecheck: one `repo typecheck --local` per batch, detached with `nohup`, no timeout wrapper, one after the other (`🗑️generated/pinpy-typecheck-NN.txt`). Status when written: batch 00 had passed the snapshot and import reading and was waiting in the capacity queue for its 4 GB compiler slot (other agents' jobs held the machine for 30+ minutes); the driver (`typecheck-batches.sh 0 21`, detached) goes on through batch 21, which holds the round 3 files (toolchain module, runner, sampling, windows test). The round 2 typecheck (`lane-typecheck2.txt`) is queued the same way. No typecheck result of rounds 2 to 4 is confirmed yet; read `typecheck: passed` and `exit 0` in `🗑️generated/pinpy-typecheck-NN.txt` and `lane-typecheck2.txt`.
- Sample: 48 random converted suites run alone with the bound interpreter: 43 files fully green; the 5 with failures need the canonical runner's invocation fixtures or are unrelated to Python (fence, harness, cache, lock-sync source pin, cargo primary), none involves the interpreter.
- Dead guards: `unwrap-dead-python-guards.ts` (input, kept) uses the TypeScript compiler API (`node_modules/typescript`) to remove them by syntax: `if(python)` and `if(python!==null)` (a block that declares names keeps its braces, otherwise it is unwrapped, a single statement replaces the `if`), `python?A:B`, `python===null?A:B`, `python&&x`, `!python||x`, `python??throw`, and the early `if(!python)return/throw`. It reads each file, re-reads it before the write, refuses output with syntax errors, and ran in 60-file batches over the converted files. Afterwards a second Python pass handled what the first missed: `/usr/bin/python3`, `SEMIO_TOOL_PYTHON ?? "python3"`, `withProvisionedPythonV1(...).SEMIO_PYTHON ?? "python3"`, `spawnChild(["python3",...])`. The report of the parser lists no remaining guard on the interpreter; what it still prints are other variables named `python` (a spawn result, a language id, a platform-dependent `win32 ? undefined : python`).
- Syntax check of all 1249 touched files with `ts.transpileModule`: 0 errors. A second sample of 36 converted suites: 32 green; the 4 others fail on missing canonical-runner variables (`SEMIO_TEST_ARTIFACT_DIR`, snapshot worker, scratch Cargo workspace) or `bun` missing from PATH, none on Python.

## Follow-ups

- A lane-refused head still counts as admitted ahead for others until its own process re-decides; with a shared charge the lane and host verdicts now agree, so this only arises from processes running old code.

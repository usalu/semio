# Seal promotion rolled back with tests-failed (2026-12-08)

## Finding
- Promotion code: `🏗️build/🏛️sealed/✅️verification/🏃️promote/🟦️.ts` (`promoteVerifiedV1`), decision in `✅️verification/🟦️.ts` (`sealedCommitVerdictV1`), caller `🚦️trampoline/🟦️.ts` (mode `promote`).
- Record: `.🧬semio/🦑️repo/⚡️cache/implementation/f4f42a1b35aea802/verifications.jsonl` (door entry). 29 rollbacks `tests-failed` with `tested.command = ["repo","test-file"]` and `exitCode 2`, 2 with exit 1, 15 `busy`, 2 `commit/green`.
- Trigger: the remote-execution worker (`🌐️remote-execution/🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts`, `promoteImplementationV1`) runs `SEMIO_REPO_SEAL=promote repo test-file` (no paths) as a probe that the sealed snapshot is the live tree.
- Root cause: `sealedVerifyCommandV1` treated every start whose operation is `test-file` or `test-rust` as "must verify", including a bare `test-file`. A bare `test-file` names no suite and is refused by the CLI with status 2 (`Expected: repo test-file ... <path>...`), so the candidate verification could never be green. No test was failing; the probe itself was the failing "suite".

## Fix
- `sealedVerifyCommandV1` (TS) and `verify_command` (Python oracle): verification is required only when a test operation names at least one target after it. A bare probe promotes without a suite run, as the worker documents ("runs nothing").
- Oracle vectors regenerated (`✅️verification/🧪️tests/🔣️.json`) with four new rows: bare `test-file`, `--json test-file`, bare `test-rust`, `test-file --affected a.ts`.
- Diagnostics: `rolledBackTestsFailed` (EN and DE, `🏛️sealed/🔣️.json`) now names the command and exit status (`{command}`, `{status}`) and points to `verifications.jsonl`; `promoteVerifiedV1` passes both values.
- Test run: `bun test ✅️verification/🧪️tests/🟦️.ts` 21 pass, 0 fail.

## Trigger
Not forced with `SEMIO_REPO_SEAL=promote`. The next probe of the worker (every offloaded `test-file` cut) now promotes. Outcome is appended at the end of this file.

## Outcome (14:58)
Not yet confirmed. No new probe arrived in about 12 minutes after the fix (snapshot 5ac983687bed still current, last record still the 14:36 rollback). The promotion only runs when the worker (or the landing gate) starts it; the remaining step is to let the next offloaded `test-file` cut or the gate run it, then check `repo capacity status` for a fresh seal and a `commit` line in `verifications.jsonl`. I did not use `SEMIO_REPO_SEAL=promote` myself, as instructed.

## Correction
The commit 1c769f3141ef at 14:54:18 was a one-off `SEMIO_REPO_SEAL=promote` force by the coordinator, not a normal worker probe: the fixed verification code sat in the stale seal and could not gate its own promotion. My earlier line below that it came from the worker probe was wrong.

## Confirmed
The first record after the force: a normal worker probe (`repo test-file`, no suite) ended `commit`/`nothing-staged` (no rollback, no `tests-failed`); before the force it would have rolled back with exit 2. Earlier text, superseded: the next worker probe promoted: snapshot 1c769f3141ef (3643 files), `commit`/`green` in `verifications.jsonl`, `repo capacity status` reports "promoted (green: the candidate was committed)". 300 live files still differ (peer edits since).

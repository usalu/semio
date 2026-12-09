# Install lane deadlock and unrecorded preparation refusal (2026-12-08)

## A) `repo run repo-mcp:install` failed since about 18:50

Cause (not a self-deadlock, not a lineage bug of the lane lock): the lane `qeabc71` was genuinely held by another process (pid 95978, `run repo-mcp:build...`, another agent). The install's neutral build child lost the race and `acquireProductLaneV1` threw `ProductLaneBusyErrorV1` (`onHeld: "refuse"`), which `retryWhileProductLaneBusyV1` exists to catch. But the error travelled through a tracked operation of the process scope (`track()` in `🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts`). `track()` closes the whole process owner for every failure except `ResourceLoanDeadlineExhaustedV1` and `PublishedArtifactAbsentV1`, so the retry in the same process found `Original process admission closed - first failure: product lane ... is held by ...`; the later refusal replaced the busy error, the retry did not recognise it, and the first failure (the busy error, 0 min old holder, same session) surfaced as "Internal error" (fault `.cache/f/faults/63b584c1.log`, stack ends in `acquireProductLaneV1`). Installs only worked at 15:08 because the lane was free then.

Fix:
- New `CallerAnswerV1` (process module, re-exported by `📦️packages/🟦️typescript/🧭️routing`): a refusal that answers a retrying caller and never closes the owner. `track()` treats it like the loan deadline. `PublishedArtifactAbsentV1` and `ProductLaneBusyErrorV1` extend it.
- Vectors: row `caller-answer-leaves-the-owner-open-for-the-retry` in `☣️retry-after-tracked-failure/🔣️.json` (checked by the existing fixture-driven test); new test in `🎯️product/🧪️tests/🟦️.ts` runs `retryWhileProductLaneBusyV1` inside a script envelope with a busy lane thrown through a tracked operation twice, then succeeding.
- Verified: `repo run repo-mcp:install` exit 0 (19:05 run `20261208T180531080Z-98829-3p2agl`); both test files pass (the product test file has one unrelated failing test, "short namespace collisions ... identity collision", a message-text mismatch from concurrent text work).

## B) `repo cargo` "ended without a recorded reason"

Findings:
- The text is `preparationUnreasoned`, recorded by `try_light_exec` only when `prepare` returned `None` and `LAST_REFUSAL` was empty. Statically every `?` of `prepare` and `tool_admission` records a reason in the current source, so the remaining unrecorded exits are outside `prepare`: `prepare_owned_cargo`, `prepare_light_probe`, `prepare_inherited_tool` (`cwd.to_str()?`), `prepare_admitted_go_test` (shape check, `verify_test_file_parent`). Those surfaced as the generic `unrecorded` text, and any future bare exit in `prepare` surfaced with no location.
- After the install (which delivers the 18:41 source with the earlier agent's named reasons) the reproduction passes: `repo cargo --store=shared --configuration=prototype -- check --tests -p semio-s-plugin-norm-app-surface` exits 0 in the norm workspace. The exact bare exit that fired in the stale installed generation could not be re-observed.

Changes:
- `🧰️tools/🚀️exec/🦀️.rs`: step tracker `at(...)` per preparation stage; `preparationUnreasoned` now carries `<tool> after <step>`; named reasons for the cwd and Go-test exits.
- `⌨️command/🦀️.rs`: `verify_test_file_parent` records `contractChanged` / `testFileParentUnverified`.
- Texts (en, de): `goTestShape`, `testFileParentUnverified`, reworded `preparationUnreasoned`, in `🏃️run/📖️texts/refusals.json`.
- Vectors: rows in `🏃️run/🧪️tests/prepare-refusals.json`; new `prepare-steps.json` with a source-scan test in `🧰️tools/🚀️exec/🧪️tests/🦀️.rs`.

Rust unit tests of B were not run: the crate build was broken by concurrent edits in other crates (semio-framework-repo-cargo-broker, then semio-framework-capacity-run-admission, missing cargo helpers). B's edits are unverified by a compile.

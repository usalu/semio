# Layout playground dev server dies at startup: component grant

## Symptom
`SEMIO_DEV_STALE_COMPONENT_POLICY=serve ... repo ./📜️script.ts dev playground layout react prototype` ended with exit 1, `ParentComponentMemoryRequiredErrorV1: Component build needs 1703 MiB for the local pass, but the parent granted 768 MiB and no fleet placement is admissible`, after about 25 minutes of waiting (lane twin wait 300 s, then 15 minutes in `cargo-growth`).

## Root causes

### 1. Why a build started at all despite `SEMIO_DEV_STALE_COMPONENT_POLICY=serve`
- Measured with a read-only script (`preparedComponentVerdict(stagedComponentFacts(...))`): the staged `layout` module under `.cache/b/p/m/browser/prototype/modules/📏️layout` is `stale` (26 changed sources) AND one changed source is a host-guest contract file (`🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs`). `preparedComponentVerdict` makes that `incompatible` under every policy (`🧑‍💻dev/♻️activation/🟦️.ts`, "a stale module whose changed sources include host-guest contract sources is incompatible under every policy"), because a served incompatible module boots into a refused turn.
- So the policy was decided correctly: plain `stale` modules are served (`missingPlaygroundBootComponentsV1` and `ActivationScript` read the policy from `process.env`); an `incompatible` one must be rebuilt, there is no good descriptor to serve. Expectation (a) holds for `stale` and cannot hold for `incompatible`; I did not weaken that rule.
- Nothing printed this decision, which made the build look like a policy bug. Not changed here (no catalogue for it in the playground command); worth a follow-up notice.

### 2. The 768 MB grant (b)
- `📜️script.ts` wraps every root command in `withRootCommandCapacityV1("root:dev playground layout", ...)` without `megabytes`, so the `script` kind of `🏗️build/🔣️policy.json` applies: 768 MB. That is the grant the failure names. The dev server is a resident server (`residentServerV1`), its grant is requested in the background.
- The component build inside it (`🧩️component-pass`) already knew it needed more: `ParentComponentMemoryV1` has the controller's own resident size as `baselineMegabytes` (1703 MiB here), so the pass needed 1703 + 6656 MB, and it asked the broker for the difference (`growth request component-build: 7591 MB`, the `cargo-growth` waits in the log). The host was full (a `capacity run --memory=5000` build of the same component plus other grants), so the 900 s growth wait (`ADMISSION_POLICY_V1.growth.waitMilliseconds`) ran out.
- The documented fallback after that wait is "runs alone with the rest of the grant". With a baseline above the allowance the rest of the grant is negative ("the parent grant carries 0 MB" in the log); `reserve(0)` in `runPassesInJobSlotsV1` then fails the `megabytes > remainingMegabytes` check and throws the typed refusal. The grant could never carry the controller, so "alone" was never possible and the fallback turned a queue into a crash.

### 3. The 300 s wait (c)
- `acquirePooledLaneV1` (`⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts`) waits for a live lane of the same owner, workspace, crate set and flavour (the twin) only for `pool.twinWaitMilliseconds` = 300000. After that it starts its own lane ("starting an own lane that fills from the shared unit cache"), which duplicated the build outputs (17.7 GiB of expected image writes in the log) and then needed the memory grant that was not there.

## Fixes
- `🧩️component-pass/🧵️job-slots/🟦️.ts`: new `ParentComponentMemoryV1.carriesNothing` (grant cannot even carry the controller) and `waitedOut` (last wider-grant request ran out of its wait while still queued). `runPassesInJobSlotsV1` no longer falls back to "alone" in that case: it asks the broker again (a new bounded wait, the growth port prints its progress lines, the signal cancels) for as long as it is queued. A refused request (no answer, gate off), an unreachable need (above the host ceiling) and an exact grant without `acquire` still refuse at once with the typed error, so there is no spin.
- `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts`, `🧬️schema/🔣️.json`: the twin wait lasts as long as the holder lives (pid and start time are checked) or the caller cancels; the notice repeats every `twinNoticeMilliseconds` (60 s). Removed `twinWaitMilliseconds`, `twinExpired`, the `poolSameCratesGaveUp` report and message, and the "at most {bound} s" wording (en and de). When the holder's lane is free, the waiter takes it warm and continues from its outputs.
- Test corpus and oracle of the pool: removed the `twinExpired` case from `🧪️tests/🚦️admission/🔣️.json` and the clause from `🐍️.py`.

## Tests
- `job-slots/🧪️tests/🌱️growth/🟦️.ts`: three new laws (polling mode keeps waiting past the bound and no "alone" event is reported; queued wider grant after repeated timeouts; refused request fails at once with the typed error and asks once).
- `pool/🧪️tests/🚦️admission/🟦️.ts`: the bounded-wait test and the "wait ran out never enters the lane" test are replaced by one law: the twin waits past any former bound with repeated notices, never touches the holder's claim, markers or files, and takes the lane warm after release.
- Results (after `SEMIO_REPO_SEAL=promote`, `repo test-file`): pool admission 12 pass, job-slots growth 10 pass (3 new), alone-queue, parent, broker-growth, parent-grant, attempt: 5 files pass, 0 fail.

## Not done / follow-ups
- The running `components describe` build and the capacity runs were not touched; the dev server was not started.
- A visible notice when `serve` cannot serve an `incompatible` component (rebuild required) would remove the confusion of root cause 1.

## Incompatible Notice

Under `SEMIO_DEV_STALE_COMPONENT_POLICY=serve`, a staged component classified `incompatible` (a changed host-guest contract source) is still not served. It now prints one notice naming the component, the first changed contract file and that a rebuild is required, in English and German (`[rebuild-required] ...`). A plain `stale` component under `serve` prints nothing new.

Changed files:
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🧬️schema/🔣️.json`: new `messages.rebuildRequired` (en, de).
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🟦️.ts`: `hostGuestRebuildTextV1`, `hostGuestRebuildNoticeV1` (both languages when no language is chosen, joined by ` | `).
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts`: `incompatibleServeNoticeV1(facts, environment)`, pure; returns the notice only for `incompatible` under `serve`, `undefined` under `refuse` and for plain `stale`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🏃️execution/🟦️.ts`: the activation pass reads the staged facts once, uses them for the verdicts (same environment rule as before) and prints the notice via `console.warn`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🔌️staging-root/🟦️.ts`: new law "prints one rebuild notice naming the component and contract file, in both languages, only for an incompatible component under serve" (both-language output with no language chosen, English-only with `SEMIO_LANGUAGE=en`, `undefined` under `refuse` and for plain `stale`).

Test result (`SEMIO_REPO_SEAL=promote repo test-file <staging-root test>`, then `SEMIO_LANGUAGE=en repo test-file` run directly): 59 of 64 pass, including the new law and the whole healthy-prepared-set block. The 5 failures are all in the "one plugin staging root" block and assert the sealed snapshot path (`/Users/ueli/.l/.../repo-4`, `/private/tmp/...`) against the live checkout `/Users/ueli/Documents/semio`; they are path-location assertions outside the changed code and were not touched.

Not done: no typecheck run; dev server not started; no process killed.

## Staging Root Path Tests

- Symptom: 5 failures in "one plugin staging root" (`🧪️tests/🔌️staging-root/🟦️.ts`) under `repo test-file`; the received root was the live checkout `.cache/b/p/m/...`, the expected one the snapshot or sandbox workspace.
- Root cause: the test was wrong, production is right. `builtPluginModulesRootIn(workspace, mode)` derives from the passed workspace (no `import.meta`), through `repositoryCachePartitionRootDataV1` -> `machinePathV1`. `machinePathV1` deliberately moves every `<root>/.cache` path below `SEMIO_MACHINE_STATE_DIRECTORY` when a machine declares it (the sealed tool environment does, pointing at the live `.cache`). The test hard-coded `join(root, ...)` and assumed the variable is unset.
- Fix: the block pins `SEMIO_MACHINE_STATE_DIRECTORY` and `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT` to empty (`vi.stubEnv`, restored with `vi.unstubAllEnvs`), and a new test asserts the root moves below a declared machine state directory. No production change, so no promotion needed.
- Result: `repo test-file` from the sealed snapshot: 65 passed (64 + 1 new), 0 failed.

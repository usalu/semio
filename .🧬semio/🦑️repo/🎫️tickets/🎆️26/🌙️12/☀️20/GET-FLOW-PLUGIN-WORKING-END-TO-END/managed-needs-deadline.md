# Managed prerequisite deadline — blocker g1-m22-277

The original verification could wait indefinitely before the test route owned its execution deadline. The follow-up below implements a separately budgeted managed-preparation phase and interruptible owned commands; end-to-end reproduction of the original fleet incident and Windows verification remain outstanding. The earlier sections retain the pre-fix diagnosis and red test history.

## Evidence

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🟦️.ts:270–283` calls the prerequisite owner before calculating the route suite, funded duration, Cargo preparation allowance, and original process envelope at lines 285–303. It passes `ports.capacitySignal` or a fresh never-aborted signal. The type documentation at line 36 describes that port as capacity-wait cancellation; it can be absent. The native 900,000 ms budget and 120,000 ms slack start after prerequisites; neither is an established prerequisite deadline. The 900,000 ms capacity wait controls a different wait, and an individual suite or Cargo route may have different funding.
- `🧰️needs/🟦️.ts:25–30,47–65,137–169` emits a started notice for all requested tools, then at most eight waiting notices at 15-second intervals; `present` subsequently verifies tools sequentially. There is no notice of the particular active tool in a multi-tool list. The machine adapter invokes `repo tools verify <id>` with silent stdio, without a timeout, using a direct child and optional signal. Exit 1 denotes missing; other exits are unusable. Missing tools are provisioned and reverified, so an expired or interrupted verification must not be reclassified as missing.
- `🏗️build/🔬️test-file/🏃️run/🟦️.ts:301–304` creates the script invocation only after capacity admission. `🏃️process/🎛️owned-execution/🟦️.ts:139–180,250–267` supplies owned command cancellation and deadline handling; the existing `runRepositoryCommand` uses the caller-issued invocation and checks its remaining deadline. Replacing the prerequisite spawn with that API alone cannot create a valid deadline: the parent invocation is not yet available. An in-owner-only fixed duration, or using the capacity wait or generic native budget, would introduce a new arbitrary policy and could cut off legitimate provisioning.

## Reproduction and limits

`managed-needs-deadline.json` and its closed schema describe the desired terminal classifications; `managed-needs-deadline.test.ts` validates these with Ajv and a SQLite CASE oracle. Normal light run `20261229T172231595Z-89034-p4xa2c`: one passed, one deliberately skipped, 11 assertions. The opt-in red case uses a synthetic 40 ms route policy, a 400 ms observation, and an injected abort-responsive stuck verifier, not a real process or a production timeout. Run `20261229T172208117Z-87960-cb5zll` produced the expected failure: verifier stayed waiting, no provisioning occurred. Finally it aborts and awaits the fake verifier, so it leaves no task behind. The proposed use of a route-wide deadline is a design contract to establish, not a claim that the current per-process deadline already applies to prerequisites. The actual original hang did not identify which verifier subprocess was active or its internal state.

Existing managed-needs suite `20261229T172231595Z-89033-gdevgp`: 19 passed, 236 assertions. This covers existing cancellation and missing-tool provisioning but not a managed verifier process tree, route-wide timeout, or deadline classification.

## Required coherent follow-up

Have the route owner establish and pass an explicit, policy-owned remaining prerequisite/outer deadline and real cancellation authority before verification; account deliberately for provisioning and suite/Cargo funding rather than guessing from capacity. The needs owner should identify each actual active tool and phase in safe progress/terminal events, run verification/provisioning using the interruptible owned process facility with that authority, and await process-tree settlement. Preserve genuine exit-1 provisioning, treat deadline/unusable as unverified, and distinguish external cancellation. Add a real spawned hanging verifier with descendant cleanup and tests for 0, 1, non-1, deadline, cancellation, and post-provision recheck. Keep bilingual terminal reporting and verify no untrusted stderr or secrets leak. Do not mark the blocker resolved until that owned integration is implemented and tested.


## Follow-up implementation

`managedPreparationMs` is a required policy field (7,200,000 ms, matching the existing maximum native preparation ceiling) covering managed verification, genuine provisioning and recheck together. It does not subtract from the suite execution or capacity budgets. The needs owner combines this deadline with the existing supplied caller signal, checks the caller signal first on interruption, and emits a bilingual phase-specific expired notice with the active tool. It returns unverified for unproven tools; expiry is not exit 1 and never triggers provisioning. Existing verified tools stay verified. On a standalone path with no supplied caller signal, only the managed-preparation policy ceiling applies; this change does not invent an outer authority.

Managed verification and provisioning use `captureOwnedCommandV1`, with process-tree cancellation and no output forwarded to the user. Real exit 1 is the only missing-tool signal; nonzero errors, signal termination, missing binary and deadline cannot count as missing. Active tool events identify the actual probe or setup, and after the first eight 15-second notices the active operation remains visible every 120 seconds. New expiry text is localized for both phases.

Final light verification:

- `20261229T172833428Z-3893-8epytu`: 5 passing tests / 37 assertions; Ajv schema and independent SQLite classification, synthetic policy timeout, a POSIX real verifier with exit 0/1/2, provision/recheck, hanging descendant termination, caller cancellation and bilingual progress. The two executable-process tests are deliberately skipped on Windows.
- `20261229T172833428Z-3894-6srxm0`: existing needs and tool-root suites, 22 passed / 288 assertions including independent Python tool-root oracle and existing cancellation, provisioning, reporting and schema checks.
- No native build, Windows run, actual fleet Rust verification or TypeScript typecheck was run. The accepted blocker should remain open until the original managed route is exercised on the affected worker or its owner accepts this bounded evidence.

Production SHA-256 (repository-relative below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file`):

- `🧰️needs/🟦️.ts`: `1d8a06dd8b348cd622cf8486b25049409c59455239352ab83078abd1a8453ba1`
- `🏃️run/🟦️.ts`: `70bdb31b282bb2e6bc1b87083bd48c5fe4ddcff401136f451eb45f15b5f0d336`
- `🔣️.json`: `a35cbf69052b6e65b0a4c4ab7b7e41041ea0f12c396a142b3459b4d3a073974c`
- `🧬️schema/🔣️.json`: `d3590642b5cfe5517e65fd19a1d4a322c70bf97c6337e6781aa85cddcd141fb9`
- `📖️texts/🔣️.json`: `2e60f54200ff37b1e2f6d72430a76c4ff530713d340fdbfd3f8b708a936f18c5`

Fixture SHA-256: `managed-needs-deadline.test.ts` `f8eb0d2125b6bc2b933e0663d73b1e13904c04015524d702cf9b14c8aad864ad`; `managed-needs-deadline.json` `f72b586e2a2b54cfb42da41577c94438f1fec973d63422c443056cbb489a3dfd`; `managed-needs-deadline.schema.json` `99902a1a9e912bb3ba395e23c84cbf0d574478db3b18fc58f90ba2389bf86e9e`; `managed-needs-tool.mjs` `c05d5e3f30d4dd1bf3051695a39aaf56891f8b82fe6a869fcad55c8514f01d4c`.


## Portable command-classification fixture

The existing extracted-function harness `🧰️framework/🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts` loads the actual `machineTestFileNeedsPortsV1` implementation and its real helpers while replacing only the imported capture function in the test. The test-only capture wrapper prepends `managed-needs-tool.mjs` to the argv of `process.execPath` and immediately calls the real `captureOwnedCommandV1`; there is no production override, shell, shebang dependence, or copied production source. This reproduces the original machine classification and real owned subprocess against portable fixture cases for 0, 1, non-1, provision/recheck, preparation deadline and external cancellation. It asserts no setup except genuine missing, terminal states, progress, and that the direct child has exited. The Ajv and SQLite fixture oracle remains independent. The former POSIX executable/descendant test remains to cover actual production invocation and tree termination on this host.

Light run `20261229T174622670Z-47047-xusky0`: 6 tests passed / 54 assertions on macOS, including the portable test. No production source changed. Current test SHA-256 `dae11c0e22d6afe08d73368956dacc4b0f485f626d0aa9b6f3366b47b45971c1`; fixture executable SHA-256 `55ca32e6ab3024401cee783ebfa97d0710667cfb8f402a10136870dae8ac9601` (these supersede the fixture hashes above).

The portable test is written to run on Windows but has not been run there. It proves direct-child classification and cancellation only; the POSIX descendant test is still skipped there. The real owner `🎛️owned-execution/📥️capture/🟦️.ts:164–178,212–235` passes the supplied signal to `terminateOwnedChildTree` and awaits child settlement. On Windows `🪓️termination/🟦️.ts:30–38,118–121` calls `taskkill /pid <pid> /T /F` and falls back to the root signal if taskkill fails. These source facts do not prove actual Windows tree termination. A Windows host should run the fixture and the owned-process tree tests before claiming that gate; the official fleet typecheck attempt described by the coordinator waited 300 seconds without a worker, so no remote typecheck or Windows execution is claimed.

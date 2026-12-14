# Portable Hub Two-User Runner — 13 December

The ticket-owned `hub-two-user-runner.ts` starts only public Repo commands under `repo capacity run`, holds the release Hub owner with `--source-cut`, matches its retained-session and owned-ready run, source digest, origin and data root through the real ready reader, provisions the harness users with the exact ready binary and data root, then holds the real relay and Hub-linked host while running unfiltered English and German journeys. It checks all 13 named Hub verdicts in each language and refuses any additional or failed verdict. It terminates only the Repo children it started; credentials and child output are not logged. Browser artifacts are in a fresh attempt under ticket `🗑️generated`.

From the checkout root, after dependency publication and the required capacity are available:

```sh
repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/hub-two-user-runner.ts'
```

This is an implementation awaiting live qualification, not evidence that the full Hub or journey succeeds. No server, browser, or build was started by this work. The exact public capacity nesting, process cancellation, endpoint handshakes and both actual journeys still need a live admitted run. Avoid running during JS publication or React's priority window. Release owner, selected components and actor/compiler receipts remain mandatory.

The language-neutral roster and verdict JSON Schema are `hub-acceptance-contract.json` and `hub-acceptance-verdict.schema.json`. The focused Bun test checks complete results, missing/duplicate/failed and wrong-locale results, exact owner matching and cross-cut refusal, and compares the roster against the actual journey source. The initial test failed because the contract implementation was absent; the final command below passed 3 tests and 10 assertions. A Bun TypeScript transpiler syntax check of the runner passed. The published dependency state now provides Ajv; the later verification below supersedes this earlier limitation.

```sh
repo tools exec --light bun -- test './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/hub-acceptance-contract.test.ts'
```

The matching records are non-secret observations from a live process, not standalone authorization. The owner itself retains and validates the real source, broker, compiler and publication authority for the full run. Each harness account is provisioned locally by the existing helper, which supplies the password on stdin. The current runner intentionally emits only its stage names, never child diagnostics that might expose credentials; this also means a failed live stage needs separate authorized diagnosis.

## Published dependency recheck

With `SEMIO_DEPENDENCIES_STATE_DIRECTORY=/Users/ueli/Library/Caches/semio/sourcing-deps-state-01a26856/machine`, the focused test passed **4 tests / 36 assertions**. Ajv 2020 and the authored verifier agree for both locale-complete verdict sets and missing, duplicate, failed, additional fault and invalid-evidence cases. The producer comparison now inspects the full authored `hubSteps` function up to `journey`, rather than taking only the first 13 matches, so an added Hub step fails the roster law. The Bun transpiler accepted the runner syntax.

The capacity command's actual implementation obtains a retained exact grant, forwards its environment into the child and terminates the owned child tree on cancellation; the normal root command uses its inherited capacity. The sibling supervisor holds and signals its own Repo child as this runner does. The older presence wrapper separately admits its serve and browser; this runner additionally admits its owner and relay. Up to four 3072 MB / two-CPU requested admissions coexist during the journey, and the owner may need additional compiler capacity. Capacity can therefore queue or refuse the real run; this review does not establish available capacity or live cancellation behavior. No concrete portability or nesting defect was established and the runner was not changed.

No Hub, build or browser was launched. Actual release publication, held source and receipts, ready/session identity, user provisioning, relay/host, both journeys, cancellation and cleanup remain to be qualified in a suitable live window.

## Role-Sized Admission

The runner now supplies its role-specific JSON roster to every public `repo capacity run`: the release owner and browser retain 3072 MiB / two CPU each, the relay and local-user script use the registered script prior of 768 MiB / one CPU each, and the Vite host uses the registered service prior of 2048 MiB / one CPU. The old presence script admitted the serve and browser at 3072 / two and ran its relay without a separate capacity grant. The relay is a Bun TCP proxy plus a local HTTP cut endpoint; the serve entry calls Vite's `createServer` in serve mode and runs React transforms and dependency optimization. Its canonical WASM build plugin is explicitly `apply: build`; the service budget does not assert zero JavaScript transformation or measured peak.

The largest declared acceptance overlap is owner + relay + serve + one browser: **8960 MiB / six CPU**, down from 12288 MiB / eight CPU. User provisioning overlaps only the owner (3840 MiB / three CPU); the two browser locales are sequential. The native owner may request supplementary compiler capacity, and Vite's real peak remains unmeasured. If this overlap still cannot fit, the scheduler needs evidence-based phase sizing and actual admitted operation measurements; this patch does not hand off or shrink a held authority.

The neutral roster test checks script and service budgets against the authored Repo policy, preserves owner/browser values, checks the sum and verifies each real launch uses the intended role. Red was a missing capacity reader; final focused test passed **6 tests / 48 assertions**, including independent Ajv agreement. Bun syntax validation passed. No host, server, browser, or build was run.

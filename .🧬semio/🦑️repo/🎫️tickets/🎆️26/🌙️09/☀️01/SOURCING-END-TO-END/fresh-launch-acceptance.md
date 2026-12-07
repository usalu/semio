# Fresh Launch Acceptance

The strict launch path uses a fresh generated attempt directory, the prior browser receipt and prior lease owner and PID. Write the new endpoint's HTTP readiness JSON to that directory as `sourcing-dev-http-ready.json`, then run `check-sourcing-browser-retry.ts` with `SOURCING_BROWSER_ATTEMPT_DIR` set to that directory and capture its JSON output there. Supply its path as `SOURCING_BROWSER_RECEIPT`, the prior browser receipt as `SOURCING_PRIOR_BROWSER`, the old owner and PID as `SOURCING_PRIOR_OWNER` and `SOURCING_PRIOR_PID`, and the new exact endpoint as `SOURCING_URL`. Set `SOURCING_ACTIVATION_ACTION=launch` and `JOURNEY_OUTPUT` to a new directory within the attempt before running `run-all-journeys.sh`.

The boundary verifies one live lease, a different owner/PID identity, a changed main artifact, the current command ingress digest in the active source manifest, the four recomputed component digests, and both startup locales. It records the current lease, artifact roster and ingress digest and compares them before and after each of six bilingual suites. The existing refresh and default paths retain their defaults. Observations cannot rule out a change completely reversed between checks.

The Bun boundary fixtures cover launch identity, artifact change, ingress hash and drift; the Python runner fixtures cover all six strict suites and refusal of filtered launch runs without launching a browser.

## Supervised Continuation

After reviewing the controlled handoff, invoke the continuation once from the repository root through `repo tools exec bun -- <ticket>/supervised-launch.ts <new-attempt> <supervisor-exit> <supervisor-pid> <root-launcher-pid> <prior-owner> <prior-pid> <prior-started-at-ms> <prior-browser-json>`. The attempt must be a nonexistent direct child of the ticket's generated directory; the exit file must also be under that directory. The old lease was owner `a1f3bb0jk1n`, PID `81747`, start `1796494085392`. For a replacement, provide its actual supervisor and root PIDs and exit path from its guarded handoff receipt rather than assuming the earlier launcher's values.

The continuation waits at most two hours for the launcher-descended serving lease and matching source, checks for a 200 response with a five-second request timeout, and creates the readiness receipt exclusively. It runs the startup checker exactly once with a 15-minute bound, followed by the strict suite runner with a two-hour bound. It rejects a launcher exit file even when the exit code is zero, PID reuse, ambiguous selected leases, lease or source drift and a reused old process. It records only the parsed browser receipt and fixed runner status, with suite output confined to the attempt. The observation checks run periodically and at phase boundaries; they cannot detect changes reversed between observations.

The lease selection and process guard fixtures include the controlled same-owner restart, old PID, ambiguous candidates, ancestry loss, launcher exit and PID identity changes; the browser receipt fixture rejects missing JSON. The existing runner fixture verifies all six suites and strict bilingual verdict checks.

## Guarded Handoff Watcher

From the repository root, arm once with:

```sh
repo tools exec --light python -- -B '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/handoff-acceptance-watch.py' --run
```

The watcher must observe the live operational handoff process 50520 before it completes. It waits at most two hours for the handoff's single JSON record followed by the guarded `launched` marker. It refuses duplicate generated launch receipts, PID or receipt mismatch, a launcher exit file including zero, missing ancestry from root through supervisor to wrapper, and handoff evidence drift. It creates an exclusive persistent claim so a second watcher cannot duplicate acceptance; the claim is deliberately retained after failure. The selected acceptance attempt gets a unique generated `a-<hex>` directory. The continuation has up to four hours and twenty minutes, including its initial wait, startup and all six suites. The watcher writes no raw process output or credentials.

Run the fixture with `repo tools exec --light python -- -B <ticket>/handoff-acceptance-watch-test.py`. Its fake process observations cover successful custody and refusals for malformed or duplicate evidence, wrong PID, absent ancestry and an exit receipt. Neither the fixture nor creating this watcher starts a browser or signals a process. Timeout cleanup can stop the direct repo process but does not independently prove every descendant was reaped; inspect before retrying.

If acceptance fails after its attempt directory is created, `failure.json` records only the phase: `readiness`, `startup`, or `journeys`. The aggregate suite summary and per-suite diagnostics remain under that attempt.

## Explicit retained generation

Append `--source-cut=<full digest>` to the supervised acceptance command only for an officially launched retained Sourcing serve. Discovery, layout and the bilingual checker select the same cut-qualified product scope. The source verifier holds that managed generation, independently binds the physical command-ingress bytes to the held inventory, and requires the active Sourcing source manifest to carry the same value. All six boundaries check the same source cut, process, four recomputed artifacts and ingress. The final receipt includes `sourceCutDigest`. The unqualified live launch still compares against the live checkout.

The source and binding fixtures cover malformed digests, absent, wrong and duplicate ingress rows, mixed scopes and mismatched cut baselines. Python independently checks the neutral cases. The scope inventory test compares same-owner live and cut leases to an independent SQLite query. The preserved bilingual checker keeps its original source digest and replaces only the two exact scope calls. [Retained browser source cut](retained-browser-source-cut.md)

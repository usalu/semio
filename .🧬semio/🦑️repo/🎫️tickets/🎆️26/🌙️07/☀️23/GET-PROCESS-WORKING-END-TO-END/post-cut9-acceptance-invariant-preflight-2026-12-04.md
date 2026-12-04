# Post-Cut9 Acceptance Invariant Preflight

Independent static review of the current grouped Firefox controller, composite oracle, scenario batch, Viewer-size controller, Chromium controller, and reconnect and tutorial scenarios. This is a preflight, not a verdict on unfinished executions or an exhaustive final test-change audit.

## Finding: grouped Firefox does not bind the main preload

`run-forest-render.sh` reads `actions-preload.js` at each run and `verify-process-firefox-bidi.ts` records its actual `run.preloadSha256`. `composite-browser-oracle.py` checks the scenario, ordered steps, fixture receipt, pair identities and, specially, the reconnect preload, but never compares `run.preloadSha256` with the intended main preload. `browser-serial-batch.py` also omits that comparison. Thus a changed or unexpected preload can execute while the grouped oracle accepts the report; a scenario digest and staged fixture receipt do not establish which helper code supplied its assertions. The Viewer-size controller does compare its preload digest, so that separate gate is not affected by this specific omission. Bind the exact shell-transformed preload bytes to the grouped run and check every applicable case and World-chain report, including a negative test with a mismatched preload. Account explicitly for the distinct default preload used by non-action cases.

## Boundaries checked

The grouped composite requires distinct report tags, three complete World chains, matching Process and Robotic identities, scenario digests, step order, failure-free results and fixture receipt. The tutorial scenario asserts fresh downloaded recordings and concrete panel changes in both roles. The reconnect scenario exercises a separate folder-watch probe, then an editor operation; it does not prove a collaborative document reconnect, consistent with the existing inventory. Chromium checks the trusted drop and exact four-row permutation; it is a focused reorder gate. None of these static checks substitutes for the pending source-bound runtime receipts.

Repeat the independent audit on the final files and executed receipt set after all owners settle, including receipt custody, scenario and preload identity, negative cases and any assertion changes since this preflight.

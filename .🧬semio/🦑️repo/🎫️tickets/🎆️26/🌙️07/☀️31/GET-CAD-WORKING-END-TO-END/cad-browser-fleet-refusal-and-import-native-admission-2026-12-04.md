# Managed browser and Import Progress terminals

At 12:57 UTC, the ordinary Dev CAD launch remained active. Its predecessor graph generation reported 579 completed owner checks, 326 restored checkpoints, and 1,465,772 verified memo rows. Local port 6020 still refused the connection. The authenticated Hub release continued waiting for the same graph generation. Readiness requires the existing Dev HTTP probe to get an HTTP 200 from the intended owner.

## Managed browser

The remote browser route reached its selected suite on g1-m08 and reported source cut `9b01784ac5ac`. It emitted progress for 1,144 seconds, then the checkout transport returned HTTP 413 for CAS object `1343b0f4758289a2e774ae08d7a10ecb9b9e22ce33c09cf258bf5c0c2b657db2`. No signed executed-test census was returned from that worker. The available error gives no object length or limit at refusal time. A later authenticated sample reported a 1,288,437,760-byte static entry limit and a 4,575,763,038-byte CAS bound. That sample cannot establish the earlier request's size or the limit it encountered.

The CLI then ran its standard local fallback under `sha256:df9a53e15b2e`. Local worker 81839 waited 614 seconds for its owned Dev listener on port 61833 before exiting. Warden alarm `81839.4e8f3fcc` at 12:49:51.519 UTC proves a swap-triggered cancellation. The process held 214 MiB within its 2,685 MiB grant. The structured terminal reported one failed suite and zero passing files, with no executed CAD test count. The canonical watcher refused the missing managed pass.

Managed browser watcher 19965, session 41261, is armed from the exact failed watcher 63052. It waits for the current authenticated Hub owner and its guarded retry, then uses the normal managed browser suite on the local Mac with offloading disabled and a fresh live-checkout source digest. This avoids repeating the failed remote relay and lets the local Dev and Hub share the resident graph preparation. Canonical watcher session 20514 requires an executed managed-browser pass from PID 19965 before launching.

## Import Progress

Ordinary `repo test-file` remained responsive through the asynchronous fingerprint and admitted the genuine `cad_editor_import_progress` Cargo test target. Its child was killed during implementation-source admission. Warden alarm `14382.12064254@1796388814731` at 12:53:34.731 UTC proves compressed-memory pressure triggered the kill. The process held 750 MiB within a 1,663 MiB grant. Exit 137 carried no executed test count. The 294 reported source dependencies matched the live checkout in the source-bound result `sha256:45c58c88b1d1`.

Watcher 19967, session 6739, is armed for a fresh standard Import Progress run after the remaining editor-target queue. Engagement, Paid, Pane, History and Import Media already had ordered owners. Adding the retry at the end preserves that queue and avoids parallel editor links. All platform, browser and native completion gates remain open.

## Development speed

Ship independently verified artifact manifests early enough for Dev and managed browser to reuse them. Record effective object size limits and physical cache admission headroom alongside per-request refusal witnesses. Preserve signed test verdicts independently of diagnostic-log delivery so a presentation failure cannot trigger a duplicate native run. Keep pressure cancellation attached to the exact child and grant in structured test results so retry decisions use the correct failure category.

## Cache refusal diagnostics

The CAS server now includes the declared upload size, static entry limit, and observed CAS bound when available in an entry-size refusal. The status code stays 413. The cache's collection policy and admission rules are unchanged. This source change has not reached g1-server and cannot explain the earlier refusal retroactively.

The original aggregate wire test timed out while all cases shared one 60-second deadline. Each neutral HTTP scenario now has its own test budget and can be selected by name. The exact bounds fixture reproduced the missing values before the server change. Afterward the static-limit fixture and the live bounded-CAS handler test passed, with 19 assertions covering the TypeScript and Python wire clients and the CAS-backed storage path. Targeted git diff checks passed.

The full wire subgroup and bounded-CAS test passed in 14.43 seconds with 12 tests and 209 assertions. At 13:00 UTC, Dev's resident graph reported 598 completed owner checks and port 6020 still refused connections. The warden reported a local memory hold with active swapping. Three requested agent slots were previously rejected by the quota service, so work continues through Repo and the existing fleet and native lanes. There is no reliable completion time until graph preparation publishes the inputs, the Dev listener responds, and the managed suites execute.

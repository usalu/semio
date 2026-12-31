# R330 release audit

Candidate: 🗑️generated/r330-final-auth, supplied pin 86ad7891498cd97c5c6b10a0c1ada8b37a29209d7d00e9bf651ff5fa0456a928.

## Release gate: bound navigation when fallback is unavailable

The navigation deadline only bounds the initial race. In ifc-offline-shell-consistent-navigation-portable.ts, after the deadline expires, usableOfflineEntry() can return no entry if the cache is missing or incomplete. The subsequent await checked waits indefinitely for the same network body to finish. A response that sends valid HTML headers and a partial body then stalls leaves navigation pending, despite the 2.5-second fallback deadline. This can occur after cache eviction or cache storage failure during a connection shortage. The existing browser test covers the streamed response only while the complete cached release remains usable; its missing-cache case uses a prompt network response.

Focused reproduction: ifc-r330-incomplete-cache-stalled-navigation-audit.ts executes the exact generated worker in a mocked service-worker environment, with an empty cache and a network HTML stream that emits a prefix and never closes. Navigation remained pending at 3.2 seconds. Run via repo tools exec --light bun -- <script>. This is a worker harness result, not a browser interoperability result.

Gate: bound the entire no-usable-cache path at 12–15 seconds from navigation start, then abort the stalled request and return a clear unavailable response. This preserves a valid 3.2-second origin response covered by R329 while preventing indefinite waits. Bound cache verification within the same overall deadline. Cover incomplete cache plus stalled network, slow valid network, and cancellation in a real browser; preserve exact-release verification and explicit release-switch behavior.

## R331 focused Chromium check

The unregistered ifc-r331-bounded-navigation-browser.ts test reads an authenticated candidate through IFC_POC_TEST_DIR and IFC_EXPECTED_SITE_SHA256. It initializes the shell, evicts the entry and loader, then serves valid HTML headers and a partial index body that never completes. It checks a bounded, no-store 503 with actionable English and German notices, and reloads after restoring the exact healthy origin. Server-side stream closure is recorded as supplemental cancellation evidence.

R330 pin 86ad7891498cd97c5c6b10a0c1ada8b37a29209d7d00e9bf651ff5fa0456a928 failed by timing out at 17.5 seconds waiting for navigation commit. R331 pin 06e5ece4497a7acff92fab100dfb207f883d8e4414998cea5428e19e315a8dfc passed in Chromium: 503 after 12,013 ms, one stalled stream and one closed stream, followed by successful editor recovery. This test does not establish stock Firefox behavior.

## Combined R331 registered-ready proof

The unregistered ifc-r331-bounded-navigation-browser.test.ts uses bun:test, verifies IFC_POC_TEST_MANIFEST against raw or authenticated candidate contents, and asserts stalled-origin connection closure. Against raw r331-final-a pin b349ce7226b841930f8360630bdf77a6c873cc3bc87c0ab97b309d98b8cc452f, Chromium passed: bilingual actionable no-store 503 at 12,017 ms, closed stream, and successful recovery. The prior CLI audit remains available; the registered suite was not changed. Stock Firefox was not tested for this exact scenario.

# Authored browser recovery evidence

The verifier and Pages installer now require a localized failure from an intercepted core request, a positive request count, a successful retry, and the exact recovery path. The audited candidate records the direct core path or its first verified split part. The installer recomputes the runtime manifest hash and selects the recovery route from those bytes before promotion. It refuses a different part even when the audit and browser report have both been rehashed consistently.

The browser runner passes the independently authenticated core digest, uses the current checkout's test libraries and forces both saved-document routes. Inherited historical checkout, runtime diagnostics, media overlay and trace flags are stripped from the release run. Browser tooling paths such as the Playwright browser cache are preserved.

The prior implementation reproduced two failures. It accepted a status-only recovery row and inherited historical or diagnostic environment settings. The five focused suites passed 27 tests with 68 assertions after the change, including direct and split audits compared against an independent Node zlib/SHA-256 calculation and unresolved request, wrong locale, missing fault and wrong part refusals. The installer exercised only a ticket-owned checkout fixture. Run `20261228T101518901Z-53733-oywg6q`.

The release watcher still had five missing owner sources and no authored candidate at 10:15 UTC. This is coverage of the verification and publication path with test fixtures. The authored product browser journeys remain pending.

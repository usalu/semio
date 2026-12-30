# 🧰 Managed Pages installation, 29 December 2026

The managed installer now consumes only the reviewed `bim-pages-checkout/v1` inventory and requires its SHA-256 pin as well as the managed candidate receipt pin. The supplied inventory has 2,701 files, no canonical path aliases and SHA-256 `f9b8589c06436fa4e9a3011ca18ebb8cabf39abaf583c41d68a1bc24c960e97a`. It records the checkout root, HEAD, index digest, every file's size/hash/executable bit, and both four-tree cohorts. The installer preserves both cohorts and Pages metadata, rejects changed or newly occupied retained paths, checks the complete baseline before staging and again under lock immediately before installation, and verifies the exact final inventory and Git identity before the transaction commits. The candidate reader already allows retained extras at the destination. It still rejects release-mode candidates; this route does not accept the separate 1228 release format.

The shared static-site transaction now accepts an optional final verification callback while its journal and backups still exist. A failed callback uses the existing recovery path. Check mode refuses a pending publishing directory; apply recovers an owned interrupted transaction under the publication lock before checking the reviewed baseline. The lock protects cooperating publishers, not arbitrary external writers.

## Rehearsal

`SEMIO_LANGUAGE=en repo tools exec --light bun -- <ticket>/pages-install-rehearsal.ts` exited 0 (run `20261229T113822161Z-15848-lmc6yg`):

`Verified staged assets. Installing Pages release.`  
`Installed 3 of 3 Pages entries`  
`PASS: reviewed check, drift refusals, verification rollback and managed apply on disposable checkout`

The fixture exercises baseline pin, candidate pin and content drift, HEAD and index drift, unexpected and changed checkout files, retained-tree collision, a pending publishing directory, fault injection through the existing progress callback, and failed final verification. Both failure injections restore the old index page; the apply preserves both tree cohorts, metadata and fixture index. Git identity is mocked for this disposable fixture; no Git command mutates any repository. This is not a real checkout check or browser test.

## Remaining acceptance

An actual accepted managed candidate and its receipt pin do not yet exist. Before apply, exercise that exact candidate's previous-release upgrade against the committed cohort, including service-worker range behavior. The installed 17b worker references both cohorts while the frozen 17b worker does not; merely retaining files does not establish worker continuity. Pin the accepted candidate's receipt independently and run the installer's `--check` with the reviewed baseline, baseline hash and candidate receipt hash. This work performed no Pages write and no browser run.

## Compact candidate custody

The unpublished candidate now keeps digest-named objects under ticket output. It enumerates the same logical names later served and installed. The native ownership receipt still records the original logical path, byte count and full SHA-256 per file. The installer recomputes the receipt from the verified compact entries and requires that both recomputed bytes and the on-disk seal match the independently accepted digest. It refuses filesystem aliases, candidate content drift and retained-cohort collisions. The managed journal receives copies streamed from verified handles, then the official repository promotion reader checks the materialized tree before any Pages paths are changed. Final verification still runs before the transaction releases rollback data.

The installer separately admits every prospective path under the real Pages checkout and both journal branches. Thus compact staging does not change public URLs or waive the destination length rule. The complete historical raw Vite asset corpus measured 201 UTF-16 units at the actual Pages journal and remains below 256 there. Run the admission against the eventual new candidate again.

The three compact seal tests passed (`20261229T133737015Z-84445-6arj03`), including logical file paths longer than the ticket can materialize, a wrong compiled-component binding, and changed backing object refusal. The disposable installer fixture exercised compact install, stale baseline/receipt/objects, overlength destination refusal, named cohort collisions, HEAD and index drift and two native rollback injections (`20261229T133851836Z-87240-hfhk10`). It constructed the isolated Git fixture with ordinary fixture files and read HEAD through the real repository tool. The actual Pages destination was never used as a fixture target.

# 📏 Immutable asset ranges, 29 December 2026

`site/storage-worker.ts` now returns single satisfiable byte ranges from cached immutable responses with status 206 and Content-Range; unsatisfiable ranges return 416. It streams only the requested portion and stops reading when complete. New cached full responses record their decoded byte length. For existing entries without a length it counts their stream and reopens the cached response, without collecting the entire asset into an additional buffer. A cache miss or an If-Range request is forwarded to the network; partial network responses are not stored as complete files. HEAD and unsupported or multiple ranges keep the existing full-response behavior. Full-response cache population still uses the existing whole-buffer SHA-256 integrity verification; this change bounds range extraction, not initial cache insertion.

The ticket Pages host previously ignored Range. It now streams single ranges from the local file and returns 206/416 with identity representation, retaining full-response gzip and validators. The upgrade harness primes a smallest previous-cohort large asset, checks the candidate worker reports both cohorts, and verifies that a 16-byte request returns 206 with the original bytes. It also checks the previous file is physically present in the new served root. For `/Users/ueli/.sbct/pubtest`, inspection selected the 101,851-byte `/🖼️assets.15d3034b20842352/🪧️logos/🛡️emblem/🌙️dark/🔍️size-1920.png` (digest `e4b50741a2a2b39e`).

**Outstanding:** the new candidate is intentionally new-only, and the installer retains old assets from the reviewed checkout. The current upgrade harness serves only the new candidate after switching and therefore requires materialized old assets; it cannot yet prove the actual installed union. A narrowly allowlisted union host must serve only verified old immutable URLs from the old root when absent in the candidate, with no fallback for pages, workers or arbitrary paths. Do not treat this harness as passing the intended new-only handoff until that exists and the real browser check passes. The previous-release-without-receipt case logs that range continuity was not exercised.

## Verification

Language-neutral `site/range-vectors.json` preceded implementation; run `20261229T114947609Z-79303-ju3c6j` failed because the helper did not yet exist. These lightweight commands used `SEMIO_LANGUAGE=en repo tools exec --light bun -- <ticket>/site/<script>` and exited 0:

- `range-test.mjs`, `20261229T115412915Z-98037-7msavg`: `PASS: byte range vectors, bounded streaming, length and 416 response`.
- `range-oracle.mjs`, `20261229T115412908Z-98038-6cdqnv`: `PASS: byte range vectors agree with range-parser except the overlong suffix clamped by the gate`. The independent parser rejects `bytes=-99` for a 10-byte asset; the implementation correctly selects the entire asset.
- `range-worker-test.mjs`, `20261229T115412917Z-98039-syopn9`: `PASS: worker cached and uncached ranges, legacy length scan, HEAD, If-Range and full-cache population`. It also exercises content-addressed SHA-256 admission and rejection.
- `pages-server-test.mjs`, `20261229T115412908Z-98036-mz12k2`, passed containment, Unicode assets, root switching, gzip, 304, HEAD, 206 and 416 on loopback.

`node --check` on `site/upgrade.mjs` passed in `20261229T115418782Z-98265-9zb6oo`. These are fixture and syntax checks, not a browser or release acceptance run; no real checkout was edited.

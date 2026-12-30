# 🔗 Pinned immutable union gate, 29 December 2026

`site/pages-server.mjs` can now bind an old physical root, a new-only candidate and the reviewed baseline plus its SHA-256. It checks the baseline pin and committed tree names against the old release receipt, verifies every regular file and executable bit in those old trees against the baseline, rejects missing or extra old files and links, and rejects candidate retained-tree additions or unequal collisions. Candidate paths are served first; only an exact inventoried old immutable path may fall back to the old root after the switch. Files are rehashed before a retained-path response. There is no fallback for pages, workers, Git metadata or unrelated paths. The original host behavior remains when no union arguments are supplied.

The observed committed receipt has exactly the four `committedTrees` in the reviewed baseline; 1,343 files fall under those trees. The separately established `pubtest` checkout evidence covers 1,355 tracked blobs and modes (`20261229T113958732Z-24769-io6wpk`, `20261229T114010842Z-26234-9uxhj9`). This host simulates candidate plus that committed cohort; it does not simulate the other, unpublished 17b cohort retained by the real installer. The filesystem roots must remain stable during the test: pathname checks and hashes are not a sandbox against an adversarial concurrent writer.

`site/upgrade.mjs` uses the pinned baseline by default, waits for the host's validation before opening a browser, primes the committed asset cache, switches to the candidate, verifies a direct HTTP 206 and the original bytes from the union, confirms the new worker reports both cohorts and that the old cache entry remains, and verifies a 206 for the same range without a corresponding host request. The old receipt's candidate test asset must also match a baseline SHA-256 prefix. The gate requires a compatible candidate whose worker retains both cohorts.

## Invocation once a candidate is accepted

From the repository root, replace `<ticket>` with this ticket's path and `<accepted-new-only-candidate>` with the exact accepted candidate path:

`SEMIO_LANGUAGE=en SEMIO_OLD_BASELINE=<ticket>/🗑️generated/pages-resume-baseline-1229.json SEMIO_OLD_BASELINE_SHA256=f9b8589c06436fa4e9a3011ca18ebb8cabf39abaf583c41d68a1bc24c960e97a repo tools exec bun -- <ticket>/site/upgrade.mjs /Users/ueli/.sbct/pubtest <accepted-new-only-candidate> <ticket>/🗑️generated/upgrade-committed en,de`

The path and digest above are also the script defaults. A candidate pin and full acceptance must be established separately; this command has not been run on the real candidate. The earlier materialized-old-assets limitation in `RANGE-1229.md` is superseded for the committed cohort by this host.

## Fixture verification

`SEMIO_LANGUAGE=en repo tools exec --light bun -- <ticket>/site/union-server-test.mjs` exited 0 in `20261229T120005198Z-14830-k6lp96`:

`PASS: pinned union fallback, old HTTP and warm-cache ranges, collisions and unapproved paths`

The loopback fixture exercises a pinned old inventory, direct range before and after the root switch, a bundled worker's warmed-cache range without network access, candidate-first routing, missing/noncohort/Git/traversal refusals, changed old bytes, wrong pin, unequal and extra candidate collisions, candidate symlink and unexpected old file. The ordinary host fixture also passed in `20261229T115850975Z-11321-6f1agy`; Node syntax checks passed for the host and upgrade script in `20261229T120012879Z-15295-knneak` and `20261229T120012878Z-15296-hv35et`. An earlier rehearsal was interrupted while diagnosing fixture cleanup; its temporary directories were removed.

No actual checkout was written, no real baseline was served and no browser was launched.

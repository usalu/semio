# Pages PoC preflight — 2026-12-27 03:20 UTC

Read-only inspection; no Pages files, git refs, or remote settings were changed.

The Pages checkout `/Users/ueli/Documents/pdf.semio-tech.com` is clean on `⛳wip`, tracking `origin/⛳wip`, at `cad19c3ecf7ac9affb95ea08a93d3b69d5d4f84e`. GitHub's branch API reports the same current head. The root contains only .git, CNAME and README.md. CNAME is `pdf.semio-tech.com`. GitHub Pages API reports legacy branch publishing from `⛳wip` /, built, with the same custom domain. No workflow exists in the checkout. The API reports HTTPS enforcement false and certificate null.

A local HTTPS attempt failed DNS resolution with `ENOTFOUND pdf.semio-tech.com`. This is a point-in-time local observation, not proof of global DNS configuration. Verify DNS and certificate readiness from the intended client before promising that custom-domain URL; HTTPS is material for secure-context browser capabilities. The existing Pages status refers to the current small placeholder, not a deployed PDF app.

The retained R5 candidate is `🗑️generated/out3`, identified by `rel5-site-seal.json` (site inventory SHA-256 `c1f45e08f8e95238cb9467866f6a246976ff28c159faaf7950ff273981610bdc`) and `rel5-coreproof.json` sharing its capture identity. A fresh read-only `make-site.py` dry run against the actual checkout with that site seal passed: 241 install files, 120,546,938 bytes, 241 updates, zero removals. The installer generates .nojekyll, preserves the existing matching CNAME, preflights paths and installs a manifest last; an interrupted installation is not an atomic live-site switch.

After the coordinator's authorized installation, use both independent verifiers and their exact command forms in [PAGES-INSTALLED-VERIFICATION.md](PAGES-INSTALLED-VERIFICATION.md), then review the resulting checkout changes. Commit, push, and a fresh published-site browser check are separate steps. The candidate is historical; its acceptance and unresolved restore limits remain in [PAGES-RELEASE-2026-12-26.md](PAGES-RELEASE-2026-12-26.md). This preflight does not certify current source or that candidate's functional completeness.

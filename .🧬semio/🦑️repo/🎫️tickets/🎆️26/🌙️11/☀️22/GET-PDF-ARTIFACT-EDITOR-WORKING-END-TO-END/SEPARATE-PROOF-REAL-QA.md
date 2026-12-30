# Separate-proof custody QA against retained Rel5

[Read-only QA runner](separate-proof-real-qa.cjs) executes the candidate reconciler and watcher plan in memory. Its planning subprocess boundary is substituted with the candidate's actual non-launching `--plan` logic. It reads the real retained `rel5.json`, its referenced native receipt, `rel5-coreproof.json`, `rel5-site-seal.json`, the complete `out3` tree, and existing evidence. No proof, receipt, site, or tracked script is edited or copied.

Results:

- The receipt bytes matched the SHA-256 stated in the real capture. The candidate reader accepted the capture/proof binding and verified the complete exact out3 inventory against its seal.
- An in-memory path mapping supplied the exact existing proof and seal bytes under a synthetic alternate proof name, without creating an alias file. The same candidate reader routed the alternate name, verified the same capture/site, and returned the same site and component digests.
- The candidate reader refused the real Rel4 capture with the real Rel5 proof and refused Rel5's proof/seal when asked to use the different existing `r5-lg` directory as site.
- The existing historical job evidence does **not** satisfy today's full watcher plan: the reconciler reports `pass: false`. Custody success is not a new browser acceptance result.

The QA uncovered a reporting omission: the first draft's reconciler returned the original capture and site but not the selected alternate proof identity. The [updated r2 patch](🗑️generated/separate-proof-r2.patch) adds `proofName` to the reconciliation output only for a distinct name, preserving the default output shape. The in-memory alias run asserts that projection. The original source-anchored, syntax, AJV, SQLite and default watcher checks still pass.

No native capture/proof/site-seal schema change is needed for this filename distinction: the authoritative binding remains the existing capture digest and exact site inventory. Deployment `make-site.py` accepts an explicit `--site-seal`, validates its declared site and inventory, and `verify-installed-pages.mjs` accepts an explicit seal path; pass the new proof's actual seal, never the old one. Any offline inventory or release authority must be regenerated from that new sealed site and matching core proof: the site digest and compressed asset digest change even when the native capture is identical. Existing Rel5-specific smoke scripts and offline tests intentionally pin Rel5 and cannot certify the alternate site. A consumer imposing a closed schema on reconciler results must explicitly allow the optional `proofName`; no such consumer was established by this audit.

This test executes real evidence readers, but it does not exercise actual publication of an alternate proof pair, carrier validation on a new capture, shared staging, or a browser. The alternate filename is a test-only in-memory mapping, not an installed artifact. Before applying the patch, rerun anchor checks and the QA against the then-current ticket sources, and complete the ordinary profile, carrier, stage, sealing and browser gates for the new site.

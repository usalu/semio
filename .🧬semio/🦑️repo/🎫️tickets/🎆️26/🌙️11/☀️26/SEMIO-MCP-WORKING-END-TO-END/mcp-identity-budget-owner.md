# MCP Identity Budget Owner

The recovered native launcher reached a newer caller expecting an admission/computation budget and a two-argument admission callback, while the owner still exposed only the earlier computation timeout. That mismatch made the staging refresh fail before it reached Cargo.

The capacity schema and owner now declare separate 30-second admission and computation budgets. Admission receives the actual bounded queued signal; once admitted its timer is stopped and the computation timer starts. Original cancellation still propagates, and optional identity timeout returns no identity so the existing safe preparation path can proceed.

The updated neutral admission corpus and SQLite comparison passed: one test and nine assertions covering queue timeout, compute timeout, independent budgets and cancellation. The test first failed on the missing export. No Cargo build was started by this repair.

The next actual native launch passed the missing-budget exception and admitted the identity capacity phase. Its refresh then refused with `SEMIO_INSTALLED_DRIFT`: TypeScript appeared after the implementation capture while dependency restoration was active. That is a captured-installation mismatch, so the existing owner requires a fresh capture after the installation settles.

A later native launch reported `Finite MCP identity budget required`: the live schema had `identityAdmissionMilliseconds: 5000` and `identityMaximumMilliseconds: 30000`, while the owner read a nonexistent `identityComputeMilliseconds`. The owner now reads the existing maximum as the computation budget without changing the finite checks. The existing assertion first reproduced the undefined value; a focused neutral timing corpus passed one test and five assertions against SQLite when run outside the repository Bun preload. The repository preload itself currently fails to import the unrelated missing `leaseTimeoutHolderOfV1` export, so the full admission suite was not rerun successfully. The stock launch remains the integration check.

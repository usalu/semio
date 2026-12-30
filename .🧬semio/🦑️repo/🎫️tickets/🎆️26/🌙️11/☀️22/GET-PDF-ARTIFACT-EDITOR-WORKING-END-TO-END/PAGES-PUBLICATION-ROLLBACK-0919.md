# Pages publication rollback

An I/O error after the first asset write could leave the checkout with a mixture of release assets under the previous deployment receipt. The previous installer reproduced partial publication in six injected write or removal failures after work had begun. It had no recovery path for an intervening local edit.

The installer now stages and checks complete replacements, hard-links original managed files into ticket staging, and publishes the deployment receipt last. On a write or removal error, it restores the prior bytes and removes empty directories it created. If a local change conflicts with restoration, the local bytes stay in the checkout and the preceding asset remains at the reported recovery path. The installer also validates each backup before restoring it, preserving a changed backup for review when another process writes through a descriptor it opened before replacement.

Nine neutral fixtures inject failures at first and later asset replacements, first and existing entry pages, obsolete removal, first and existing receipts, an intervening local edit, and an edit through an open descriptor to an already replaced file. The actual installer passed all nine with SQLite's expected inventory, including successful retry where no edit intervened. Existing handoff and eight prepublication tests passed. A sealed dry run against the installed 241-file milestone reports zero changes. None of these tests modified the Pages checkout.

The exercised rollback handles operation errors in a live process on the local filesystem. Process kill, system interruption, and cross-platform filesystem execution remain unverified.

[Fixture](pages-publish-rollback.json) · [Failure-injection test](pages-publish-rollback-test.py)

# Online Kick Child Settlement

The Darwin kick uses bounded image inventory and temporary volume commands followed by cleanup; Linux uses bounded fstrim and a no-op dispose; Windows has no online port. The shared image lease and the online operation lease must remain held until all issued commands have settled, including when platform cleanup throws. Shard release callbacks are synchronous, so the port disposal must await command settlement before returning to the generic shard lifecycle.

A focused regression in the existing dismantle test invokes the actual shared port factory using a real issued process control and bounded child, checks that disposal remains pending while the child runs, and checks both successful and failing cleanup against an independent SQLite result. The test file SHA-256 after this addition is `5fb329b222fd8168cc9946b34881eb01c121ea03e67a4986e52b96d9d7dc42cb`.

Registered test run `20261210T204150356Z-92648-zxdeef` could not execute tests: its captured test-file implementation lacks the `testFileCargoWorkspaceV1` export. Direct managed Bun run `20261210T204214660Z-92866-0js0le` passed the four preexisting tests but correctly refused the new case without an Original invocation. The new case remains unverified until the registered route is repaired. No live storage operation was run.

The test-file routing module was restored from the previously verified held source after exact live preimage verification, SHA-256 `2459b79c3c001807668aff3640a29c647b028ab2bc53e6434ab8a91d66771ecd`. The rerun `20261210T204313375Z-93705-jh0mqd` bound to the same stale snapshot `2b62508afb67` and repeated the pre-test export error; it does not validate the current source. A fresh authoritative capture is still required.

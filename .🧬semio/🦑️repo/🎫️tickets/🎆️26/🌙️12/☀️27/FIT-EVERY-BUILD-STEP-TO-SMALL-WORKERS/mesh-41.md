# 🕸️ mesh-41: what the joined stage carries

> **27 December, 23:20: `mesh-41-stage` as it is now is BROKEN and must not land.** `meshCollectV1` lost its `return` line when the parts were joined; no test saw it (the only one that calls the whole function is the mesh's main test, which was not run on the joined text). It is joined again after `mesh-read-parts-stage` is frozen. Then: (1) compare every function of the joined text with its parts, (2) the mesh's main test green on the joined text, (3) take in `mesh-unknown-folders-stay-stage` (it already has the line; check that it is not there twice), (4) the test of the installed form calls every exported function once with stand-ins, so that a lost `return` is seen without the main test (main session's rule).

- **Three test cases must not stay forgotten:** the `hdiutil` image case, the gate verb `collect` and the real `sshd` end-to-end case are skipped in live's mesh tests and come back with ports of their own in `mesh-test-guard-stage`. None has been run.

## `mesh-41-stage`

Lowest first: `mesh-read-parts-next-stage`, `reclaim-request-type-stage`, `mesh-test-gate-restore-stage`, `emergency-ends-fleet-jobs-only-stage`, the mesh part of `retained-births-stage`, `sweep-keeps-content-stage`, `mesh-test-guard-stage`, `mesh-installed-form-stage`, version 41 with the field `installer` in `MeshState` and the test `🔢️gate-text`. Those single stages must not land on their own as well. Before it: `healer-check-before-replace-stage`, `entry-guard-stage` (start program 59), and the daemons restarted so that the healers run the check (`installer` in their `mesh.json` says since when). Lands only after the user's yes.

## For the joining (from worker-readiness, 28 December)

- `🕸️mesh/🟨️.d.mts` on live does not declare `meshHealDependencyLinkV1`, `meshPlacedImagesV1`, `meshReleaseImageV1`, `meshRemoveImageRemnantsV1` and `meshRemoveUnrecoverableImagesV1`; `meshRetireImagesV1` is declared with another number of arguments. The joined 41 declares every exported function, so that the type check of the joined text can fail on a lost one.
- `mesh-read-parts-stage`: fast type check without a new error (34 old ones of live). It is frozen after its full tests.
- The notice for unknown folders needs its display (`👷️worker-status/💽️storage/🟨️.mjs`, apps); 41 is not finished without it.
- **No field `installer` in `MeshState` any more** (28 December): the healer states its check in `<store>/v1/origins/<origin>/installer.json` (schema `Installer` of the healer, with the hash of its program). Leave the field out when joining; `rollout-59-and-41.md` part "Status" speaks of the old place.

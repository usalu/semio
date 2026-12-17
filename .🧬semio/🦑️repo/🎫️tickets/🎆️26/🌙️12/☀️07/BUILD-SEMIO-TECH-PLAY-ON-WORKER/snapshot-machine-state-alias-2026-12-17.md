# Snapshot Machine State Alias

The snapshot workspace link previously mirrored the live checkout `.cache` even when `SEMIO_MACHINE_STATE_DIRECTORY` selected a different physical state root. The receipt owner permits an overlay alias only when it resolves to the exact admitted physical artifact, so the stale alias caused otherwise valid external-state products to be refused.

`🏗️build/🚉️land/🪟️overlay/🟦️.ts` now resolves the cache through `machinePathV1` and refreshes the policy-declared mirror on each workspace link, including retained snapshots. Mirror traversal refuses an existing symbolic-link directory and unexpected physical leaf content instead of following or removing it. The receipt authority and alias identity check remain unchanged.

A neutral fixture and focused test in `🚉️land/🧪️tests/🪟️cache-alias/` cover default, external and retained mirrors, the real receipt-path function, stale physical identity rejection, and a foreign mirror-link refusal, with a SQLite oracle. The red run `20261217T014536313Z-34999-3w1v5b` reproduced the external mismatch. Green run `20261217T014932892Z-40929-l1ucrf` passed 2 tests and 10 assertions, bound to source `995c1d0efd9d`; an unrelated lease fence changed during the run.

## Products Created After Capture

A machine state may not yet have the Products partition at capture time. The mirror now prepares its exact policy-declared mount alias under physical overlay parents even when the target is absent; it does not create machine-state storage. Existing foreign symbolic parent paths and physical mount entries are refused. The existing receipt check still returns the external physical path until it can prove the alias resolves to the same actual artifact.

The red source snapshot `32867f5fce18` reproduced the missing alias. On live macOS the focused `repo tools exec --light bun -- test` suite passed 4 tests and 26 assertions, including fresh and retained late birth, pre-birth refusal, post-birth exact identity, and foreign path refusals. Native Windows behavior of a dangling junction remains unverified on this host.

Governed immutable run `20261217T020940107Z-65569-8enk9w` passed 4 tests and 26 assertions on unchanged source cut `55429f326dec`. An earlier immutable run exposed the scratch test inheriting `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT`; the fixture now isolates and restores this variable while production shared-root routing remains intact.

# Boot recovery foreign image classification

In the configured Dependencies recovery run, two operator-created APFS outer mounts were detached after boot recovery observed and committed two steps. The run did not retain per-image observation fields, so the exact kernel image paths behind the two planned steps remain unproven.

Before repair, the system-wide roster observer treated lstat paths other than regular files as absent and emitted these facts even outside the managed workspace and scratch roots. The planner scheduled detach for every absent backing before location or lease checks; the detacher could then operate without a known image lease. This permitted foreign images to be detached without proving ownership.

The coordinated owner repaired observer and planner. The isolated real-observer plus planner law `boot-image-custody-dec13.test.ts` passed 1 test / 3 assertions: directory-backed foreign sparsebundle and absent foreign dmg are retained; an absent managed scratch fixed.dmg remains eligible. The independent Python lstat oracle passed the same three neutral cases. The first valid observer run occurred after the production repair, so no pre-repair runtime red is claimed. No mount, detach, collector or build was run by this audit.

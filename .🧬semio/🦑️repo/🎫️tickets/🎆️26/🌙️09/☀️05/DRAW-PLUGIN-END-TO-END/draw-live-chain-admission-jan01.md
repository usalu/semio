# Draw live release chain admission

The exact native producer `20270101T103925219Z-15475-hldray` is running and unverified. Its output now records the initial 512 MB startup grant as admitted, followed by waiting for the actual 1,280 MB command grant. Recent progress says insufficient free memory or earlier queue priority; no command-stage build progress or transport failure is visible. The sampled compact ledger had eleven grants, nine waiters, and −1,449 MB headroom above the configured 2,457 MB floor; this is transient, not an ETA. Log inspection receipt `20270101T142516025Z-40187-u653cx`.

The ordered stage `20270101T105400628Z-14209-0d3qnd` is waiting for that exact producer; signed acceptance `20270101T105407042Z-14615-tsio5o` waits for stage, and promotion `20270101T105422746Z-16371-xvrldz` waits for signed acceptance. All four run records remain running/unverified. Their most recent messages name the expected upstream identities (`20270101T142530762Z-45546-z07hzo`). No independent actionable transport or preflight failure was shown by these observations.

The two retained ZIP exports identified by an earlier linkage audit now occur in the corresponding source (`20270101T142526082Z-44361-2aclc7`); presence alone does not establish a successful typecheck or fresh linkage. No job, process, policy, or production source was changed.

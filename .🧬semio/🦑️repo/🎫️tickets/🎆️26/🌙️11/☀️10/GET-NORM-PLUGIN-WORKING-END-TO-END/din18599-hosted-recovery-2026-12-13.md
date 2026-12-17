# DIN 18599 Hosted Test Recovery

The live hosted PV test owner had reverted to an earlier revision, dropping the operating-mode switch and the two cogeneration cases. A full diff against immutable source snapshot e6135d147512244a42e7cdb643b9f4c444bd63a1c12e8acb9a17cb4c8df4e601 showed the live version had the older workflow and no independent newer changes. The driver still exposes the snapshot’s required page and shell helpers.

The guarded recovery retained the live-to-snapshot delta in din18599-hosted-recovery.patch, checked live preimage SHA-256 7d962d3370b5c635513c537400b3343721eb4d81ee7741f87f3afe6dc168fcc9 immediately before writing, and read back snapshot SHA-256 b56421ea1d9ffd85e27893ee3077b45a2434ff6b8703950bcafa1c9a008f8789. This does not establish future replica convergence.

Managed Bun discovery 20261213T074921698Z-40796-9o3b58 found the four expected English and German PV-mode and cogeneration cases; all four skipped without a hosted origin. This confirms registration, not browser execution. The initial invocation 20261213T074908019Z-40589-am66om was rejected before execution because the relative test path lacked the required ./ prefix.

# Idle source snapshot custody

The two exact source-cut holders each consumed about one logical CPU while waiting for a termination signal. At 08:34 Berlin, the regression fixture observed 99.6% CPU for the old Bun holder in run `20261216T073438276Z-16446-3r6sen`. A macOS sample put the active thread in Bun timer and clock polling.

The holder now keeps a referenced timer while it awaits cancellation and always clears the timer before releasing its scoped lease. The language-neutral fixture and independent blocking Python reference agreed on idle use and clean signal handling. Bun and Python each measured 0.0% CPU for both SIGINT and SIGTERM in run `20261216T073540959Z-17352-layns8`. Both snapshots acquired replacement holders before the original helpers exited, keeping their custody continuous throughout the replacement.

| Cut | New holder | Old holder | Custody |
| --- | --- | --- | --- |
| Local native playground `7dae966e0863` | `20261216T073454997Z-16683-qv1sic` | Bun PID 7090 | Both exact holder records independently observed before retirement. |
| Hub `b06c17e0c480` | `20261216T073510430Z-16858-v4w9iq` | Bun PID 55903 | Hub coordinator verified exact replacement and clean old exit. |

The running Hub owner PID 85140 was left in place.

The completed local preview's replacement holder exited cleanly at 11:56 Berlin via `20261216T105648659Z-79497-icbizb`. The repaired Hub's independent backup holder for `92341095ddbd` was verified before release and remains in custody.

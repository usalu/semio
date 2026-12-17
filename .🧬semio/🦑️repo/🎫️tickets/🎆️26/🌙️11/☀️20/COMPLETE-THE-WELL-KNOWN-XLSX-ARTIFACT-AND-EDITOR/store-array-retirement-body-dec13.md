# Array Retirement with a Bounded Worksheet Body

The native inverse-output test exposed a deadlock in the staged XLSX owner. Factory retirement needed 6,552 bytes of fixed copy metadata, while the test supplied a 4 KiB worksheet-body limit. The enclosing effect granted enough copy bytes. The extra worksheet-body check prevented retirement from ever registering. The fixed ownership moves now use the effect grant and work allowance. Active worksheet traversal still observes the body bound, and retirement still passes that bound to the native child for any body-sensitive continuation.

I applied this distinction to the staged exterior comparison, group qualification, forward group routing, post-revision handoff and inverse-output close. The restore publication now reports the original retirement birth and control requirements from its typed close owner. When Store leaves a completed diff untaken, the guard seals the decision, refuses to release while the original callback is pending and forwards the recovery to the same owner.

| Verification | Result | Repo run |
| --- | --- | --- |
| Source comparison and restore qualification, including one-byte closing body and genuinely undersized copy grant | 16 passed | `20261213T105426603Z-88063-1n9egd` |
| Restore group reply and forward routing | 11 passed | `20261213T105426609Z-88064-8w0qnp` |
| Mounted XML patch view with modeled retirement callback, including untaken diff recovery | 2 passed | `20261213T105746356Z-92064-6kjhou` |
| Joined inverse-output fixture with the updated restoration law | 2 passed | `20261213T105800180Z-92331-2q4n4d` |
| Linked native Work and factory-retirement inverse-output test with modeled inverse payload | 2 passed | `20261213T105105021Z-84613-3c53w6` |

A separate linked smoke test admitted and cloned a nested tree built from the current XML declaration under native Work, transferred it through typed take, and retired the cursor, source and taken tree. It also passed the scalar case. See [restore whole clone research](restore-whole-clone-research.md).

## Status and Next Verification

The shared product files were left untouched while local replica convergence remains unverified. Candidates and their focused runners are isolated under this ticket. The registered product build, actual browser workflow in both languages, Windows and Linux coverage, and end-user performance measurements remain open. The next acceptance milestone is the registered array-paste and undo test with the candidate owners, including save and independent workbook reopen, followed by the bilingual browser test.

The latest host sample measured 1.18 GiB free against the 13.5 GiB hard guard, with 7.2 GB memory available, normal memory pressure, four active grants and one queued grant. Managed reclaim was active. Fleet status returned connection refused. A native fallback linked focused tests against cached dependencies, while parallel agents audited contracts and built isolated test slices. A full rebuild would exceed host admission, and there is no verified fleet runner from this host. A release-date estimate depends on verified convergence and runner availability, which currently have no reliable recovery time.

See [the broader progress and development-speed report](xlsx-progress-and-development-speed-dec13.md) for workflow coverage, earlier infrastructure fixes, and proposals for digest-verified fleet scheduling, bounded build/cache recovery and small native acceptance targets with reusable evidence.

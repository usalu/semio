# Native Retirement Backing Imports

The missing physical extent owner now reads the actual nonnegative bigint stat block count in 512-byte units. The existing raw backing identity remains its declared length. Whole retirement now resolves the real existing backend using the declared anchor observer and retirement reuse selector, requiring exactly one anchor and checking that it stays the same across selection; no path or estimated size creates authority.

The whole retirement module imports. Extent and anchored selection tests passed four cases (41 assertions), and the actual extracted retirement selector passed five neutral vectors against SQLite (10 assertions). The broader ASIF expectation case remains blocked: the current `ImageRetirementExpectation` schema and reader admit only raw size, and the actual physical retirement guard is likewise raw-specific. An ASIF contract and exact physical guard must migrate together before sparse-image retirement can be claimed. No physical image retirement or heavy build ran.

## Raw and ASIF request and descriptor guard

The retirement request schema, public internal type and reader now carry mutually exclusive raw size or ASIF format. The existing actual fixed retirement expectation guard verifies exact receipt hash, device, inode and 512-byte physical block count and reads ASIF magic twice from the same retained no-follow descriptor; it retains the existing time and identity rechecks. Raw retains the original exact size and declared-extent checks. The capture obtains the same stable physical identity before creating the request.

The retirement identity suite passed six tests (42 assertions), including neutral raw/ASIF/mixed cases checked with Ajv and SQLite, exact descriptor magic and block refusal. The existing whole raw/ASIF extent case passed (12 assertions), and the raw historical request test passed (25 assertions). The broader contract suite has two unrelated existing maintenance-method topology failures.

This does not complete mounted ASIF retirement. The mounted image `ImageReceipt` schema, both `🍎️image/🟦️.ts` retirement branches, and persistent receiver/publication source still require the raw size representation. These require one coordinated schema/receipt/receiver/owner migration; changing only the mounted guard would not establish a safe lifecycle. Consequently the later owner continues to refuse ASIF. No physical image retirement or heavy build ran.

# Checkout Snapshot Roster Retry Audit

The ticket-only `verify-snapshot-roster.ts` calls the actual `captureCheckoutSnapshotV1` with a separate physical state directory, explicit root allow-list, one-at-a-time observation and one deterministic `afterCopy` mutation. It creates only tiny synthetic files inside the ticket’s generated directory; no tracked source was copied or product file changed. `verify-snapshot-roster-oracle.py` independently walks the live source and resulting snapshot with Python, excluding only the two documented snapshot metadata files.

| Mutation after copied file | Capture result | Independent physical comparison |
|---|---|---|
| Create allowlisted top-level `new` after `anchor` | Success, one attempt, rows `anchor` | Source `anchor,new`; snapshot `anchor` |
| Remove `tree/old/swap` and its `old` directory | Success, two attempts, no file rows | Source has `tree/`; snapshot also has stale empty `tree/old/` |
| Replace `tree/old/swap` file with directory containing `child` | Failure `EEXIST` on `mkdir` during retry | Source has directory and child; no published snapshot |

The first mismatch arises because `🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts:334–355` fixes root entries before `observeStableTreeV1` enters its retry loop; changes at the workspace root are not observed by either roster. The second follows the retry cleanup at lines 368–376, which deletes unknown leaves but leaves empty directories. The third follows `mkdir(dirname(destination), {recursive:true})` before removing a previously staged file at the now-directory path (lines 335–346). The physical generation can therefore disagree with its declared file-only digest even when capture returns success; an error on replacement avoids publishing but rejects a stable subsequent tree.

Reproduce with `repo tools exec --light bun -- <ticket>/verify-snapshot-roster.ts`, then pass the emitted `result.json` to `repo tools exec --light python3 -- <ticket>/verify-snapshot-roster-oracle.py <result>`. The recorded synthetic result remains under `🗑️generated/qhWrwwa/result.json` for review.

## Maintained topology law and current correction

The maintained checkout-snapshot schema now declares `TopologyFixture`; `🧪️tests/topology.json` describes five mutations: root appearance, removed nested directory, file-to-directory, directory-to-file and symlink-to-directory. The existing Bun suite uses a separately implemented Python physical roster for the source, generation and external link target, and checks that the target sentinel and contents remain untouched. Link creation is skipped only on Windows when the operating system refuses the privilege.

Against the current implementation, all five new cases passed. The entire checkout-snapshot suite subsequently passed 27 tests and 227 assertions; the ticket-only oracle independently observed identical physical source/generation rosters for the three original reproductions after two attempts. One earlier full-suite run had an existing deleted-file-during-copy test fail because the old file remained; that same test passed in isolation and on the subsequent full run. The intermittent result is recorded rather than discarded.

## Quiet-wait retry

The observed intermittent stale file had a deterministic cause: a quiet-wait retry may invoke the snapshot body again with the same numbered attempt. The maintained neutral fixture now includes `quiet-wait-delete`: the test copies and removes a file, injects a real snapshot roster-edit signal through `afterCopy`, and sets `modifiedAgeMs` to zero. It verifies one quiet sleep, no ordinary retry announcement, returned attempt number 1, and equal source/generation physical rosters through Python. The full corrected suite passed 28 tests and 238 assertions.

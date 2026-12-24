# Birth of the compiler image never ends in a new checkout (g1-m18-816), by reading, nothing built

## Way around (read, not tried)
Put the new checkout on a case-sensitive APFS volume: `provisionDarwinCompilerSubstrateV1` (`🍎️substrate/🌱️birth/🛠️setup.ts`) returns before any birth when the checkout's own folder is case-sensitive. `dev playground` demands the lane as `dependencies ensure` does, so skipping that command does not help. No environment switch turns the birth off. Second choice: one command alone in the copy.

## Evidence from p6 (`.cache/f/runs/20261224T001155986Z-59763-vgmfe4/output.log`)
- `compiler-child:staging` 8.5 s, then `verifying`; no later stage. Silent until the kill at 2152 s.
- 13 times "Funded child without a creator claim ignored (a retirement stopped half way): ~/.l/f252/x/p-1d6af6d1" (notice `orphanNotice`, from `verifyChildRowsV1`): parent verification passes saw the child mounted and without a claim while it was being born; they stopped about 60 s after the first.
- Sample 01:47 (`failed-copy-evidence/p6/sample-60329.txt`): nearly all threads blocked, almost no file I/O, 22 % CPU then: a wait, not a tight spin, at that moment. The watchdog sample earlier in the run shows the main thread about half busy.
- Three processes lived (60329, 60330, 60764).

## Not settled
Which await never returns, and why a new checkout differs from the main one. The JS frames of the samples have no symbols and the verification publishes one stage for eight awaits.

## Patch `compiler-birth-steps.patch` (diagnosis, not a correction)
Publishes `compiler-child:verifying:<step>` before every await of `verifyFundedDarwinCompilerMountV1`; the last line of a hung run names the await. 2 tests pass on the copy; `git apply --check` on the live tree passes; no type check. The staging half (r4) is not covered.

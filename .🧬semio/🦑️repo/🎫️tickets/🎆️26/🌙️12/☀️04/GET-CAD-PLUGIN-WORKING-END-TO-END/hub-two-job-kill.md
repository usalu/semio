# Two-Job Authenticated Run Termination

Run `20261209T085429332Z-85159-m2ht62` ended with Hub test `status null, signal SIGKILL` after native compilation had started. The retained tail shows a warden danger admission hold at 3,139 MB available, but does not identify the sender. The outer output elided approximately 3.8 million diagnostic characters. Read-only inspection of conventional run and unit collector logs found no correlated warden cancellation, OS kill sender or crash report for the identified Vitest, worker Node or Cargo process. Signal and host pressure alone do not prove a sender.

The later run `20261209T100905804Z-28029-1393n0` reports zero entries removed and Rust image compaction failure; it is not evidence that q3049af was removed. The unit collector log tail records a one-lane removal of `q100c5c`, but those entries have no timestamps, so it cannot be equated confidently with the 10:07 scoped collector from this observation. Its reported active q3049af and separate one-lane removal do not by themselves establish removal of q3049af. The cause of the later missing lane remains unproven. No build, cleanup or system change was performed.

## Confirmed terminal sender

The completed outer session 31216 subsequently identified host warden alarm `90791.19b4b9dd` as the SIGKILL sender for Vitest PID 90791. The record reports a 9,830 MB class cap, 10,015 MB observed and a 5,556 MB grant. This supersedes the earlier lack of sender attribution; it does not establish a causal connection with the collector or missing lane.

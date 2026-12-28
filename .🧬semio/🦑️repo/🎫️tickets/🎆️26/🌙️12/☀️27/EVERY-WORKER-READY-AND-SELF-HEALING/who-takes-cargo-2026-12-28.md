# Who takes Cargo work, and what stops the others (28 December 2026, 05:25)

The numbers per machine are in `worker-table.md` (made by `worker-table.py`, published records plus the scheduler's list).

## What stops them
1. **No headroom, 11 of 16 workers.** A worker reports headroom only when its own admission would let in the *smallest* unit (256 MB). The size of the job asked for is not looked at in this step (`🗣️standing/🟦️.ts`, `if(!report.headroom)` stands before the comparison with the job's need; `🌡️load/🟦️.ts`, `megabytes: smallestMegabytes`). A lower price for a check therefore does not help these machines at that moment.
2. **Withheld after a failed check: m07, m21** (workspace, cargo and run), **m08** (native: tools, cargo and run).
3. **Draining: m11, m14.** Why m11 drains is not visible in the published records.

## What holds the memory (16 GB machines)
- Our own sync service, `repo replica run`: 2.1 to 3.9 GB on every worker. It is as large after 4 hours as after 91, so it does not look like a leak but like its normal size.
- With everything started by it: 3.0 to 5.0 GB, the largest or second largest holder on every worker.
- AI servers (`dev mcp`): m15 4.8 GB, m22 3.7, m17 3.1, m20 2.7, the rest below 1.5.
- The people's own programs: ChatGPT 1.9 to 3.1 GB, Claude up to 2 GB.

## m08
Its `🚦️ready/🟦️.ts` is an unpublished edit (23 lines added, 38 removed) on live's text of 24 December 01:48 (`c34ab1be`). Live's rule of 27 December, that a *held* stage withholds only what a probe disproves, is missing there. So the failure of 22 December still withholds tools, cargo and run. The edit makes memory admission stricter (full measured need, not fitted to the machine) and so contradicts live. A trial merge has 2 conflicts. The files are saved in `m08-unpublished-rest-2026-12-27`.

## m06 and m11, "stage-held"
No stage of ours. It is the hold of the holds file (native, fleet-host, worker-status: the macOS permission is not settled), the same on nearly all workers. On m06 it withheld everything only for the minutes after a restart, until its first round of probes was through; since 05:20 it withholds nothing.

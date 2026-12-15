# Run records (.cache/f/runs) as a budgeted cache: findings and wave-B draft

Measured 12/15 06:30 (read-only): `.cache/f` 24.2 GB, of which `runs/` 21.3 GB in 6062 run folders (oldest 12 Dec 04:15, so about 74 h; 2000 runs per day, 3.5 MB mean, 310 logs above 20 MB, largest 85 MB). Other `.cache/f` entries are small (lost 0.5, closure-content 0.35, owner-pool-closures 0.34, code 0.34 GB).

## Who writes, who reads
- Writer: every `repo` run creates `runs/<id>/{run.json,output.log}` (`🏃️process/🏗️build/📜️run-record`, TS `🟦️.ts` and Rust `🦀️.rs` supervise the child and tee its streams into the log).
- Readers: the printed line "output and log are kept on this machine in <dir>", `repo` failure summaries, the ticket folder `🗑️generated/run-references.jsonl` (a ticket holds only a reference to a run by id, not the log), the ticket-output collector and `repo fleet collect`.
- Nothing in a cache record or a terminal output holds a run path; only the ticket references and humans read old runs.

## Retention that exists
Registry area `run-records` (disk-recovery schema, priority 44, collector age-prune, command `repo cache gc`): a finished clean run goes after 3 days, a failed or crashed one after 14 days, the 32 newest never, a run whose process lives never (`selectRunRecordsV1`, TS only: no Rust twin selects). So nothing older than 7 days is there to delete (the oldest is 3 days): the store is already at its policy bound; freed now: 0 bytes.

## What is missing (the draft)
1. A byte budget beside the age bound, like the `task-views` area has (`maximumLogicalBytes`): `runRecords.maximumLogicalBytes` (proposal 4 GiB) in `disk-recovery/🧬️schema/🔣️.json`; `selectRunRecordsV1` keeps the newest runs within the budget and drops the oldest clean ones beyond it (failed ones last), never a live run and never the keepNewest.
2. The area appears in `repo cache status` with its size against its budget (it is a ledger area `run-records` in the `rust`/`diagnostics` partition accounting; today it is not measured).
3. A run referenced by an open ticket (`run-references.jsonl`) is kept until the ticket closes; today the age bound can remove a run a ticket still references (dangling reference). Same selection function, one more input.
4. Twins: selection is TS only; the Rust side only writes. If a Rust selection is added, shared vectors (clean/failed/live/keepNewest/budget/referenced) with a Python model decide both.
5. Texts en/de for the new bound in the registry row.
Test-first: vectors JSON + Python model of the selection, TS test, the existing `🧪️tests` of the run-record module extended. Apply after LANDED (closure crates and the disk-recovery schema are frozen now).

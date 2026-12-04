# Hub Observer Child Custody

The ticket-only `hub-child-custody.py` is prepared but not armed. It verifies observer PID 32544 and wrapper 32485, waits for one exact authenticated Hub scheduler submit, and requires the submitted request's exact process birth, live parent chain to that observer and wrapper, full expected command and workspace. It samples the journal once per second before the phase start, then every 100 ms; it refuses lost processes, any gap or unobserved compaction, duplicate target submissions and missing identity. It creates exclusive arming, event-journal and receipt files under generated only, and never starts a workload.

The `verify_receipt()` API independently rechecks the fixed arming status and event files by digest, contiguous event sequence, observer phase line, the submit event, stored live lineage, request identity and exact command, returning the job ID, key, sequence and receipt hash. Process ancestry is an observation the recorder makes while processes are live; after they retire it is not an OS-signed, independently re-queryable claim. The managed browser recovery must bind its exact Hub job ID to this receipt and recheck the verifier before and after its claim.

The closed `hub-child-custody-schema.json` and focused `test-hub-child-custody.py` passed Ajv, forged request and lineage refusals, evidence tampering, duplicate/gap rejection and successful deterministic receipt verification. A separate read-only arming check observed both expected live processes, no observer phase start, no current duplicate target, checkpoint 2700290 and journal through 2700669. These are control-plane checks, not a Hub execution result.

## Live arming at 18:29 CET

The coordinator armed the read-only recorder as Python PID 8319 under Repo wrapper 8298. The baseline file exists, the live process and its wrapper are verified, and the Hub submit receipt is absent while the observer still waits for priority owners. The recorder and browser-recovery focused tests were rerun independently and passed.

## Compaction recovery at 18:58 CET

The first recorder, Python 8319 under wrapper 8298, stopped when the scheduler checkpoint compacted beyond sequence 2700801. It had no submit receipt. The exact outer observer 32544 remained live and its log contained no authenticated phase start. Its data and the stopped recorder's journal, arm record, and diagnostic remain in place.

The revised recorder samples the exact flushed phase-start line immediately before and after each stable scheduler read. It can replace its checkpoint only if both observations precede dispatch. Once either sees the phase, it follows a continuous journal from the last pre-dispatch baseline and refuses a gap, overwritten phase evidence or ambiguous target. The observer writes and flushes this line before starting its child. Eight neutral phase cases agreed with independent SQLite and strict Ajv. The original ancestry, forged identity and journal checks passed again, and the managed browser recovery tests still pass. The recorder also defers a journal that contains only an incomplete first line.

The first revised launch failed before arming because the scheduler status was read as text for a binary evidence file. The coordinator corrected the byte handling and preserved that empty artifact and launch diagnostic. The corrected recorder is live as Python PID 93638 under wrapper 93610. It wrote a new binary arm record and opened its versioned journal, which remains empty before dispatch. The original observer has not started an authenticated retry and there is no new Hub receipt.

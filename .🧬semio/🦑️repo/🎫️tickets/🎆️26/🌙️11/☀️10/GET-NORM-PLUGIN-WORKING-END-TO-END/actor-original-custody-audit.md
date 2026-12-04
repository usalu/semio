# Original Actor Error Custody Audit

The recorded native build reported 19 non-exhaustive `OriginalActorCallError::Original` matches in the guest contract. The live reactor call and receipt sources already contain arms for those sites. A fresh native run was queued separately; its result is required to establish compilation.

The new arms preserve the owned failure in a slot or return `OriginalActorContextError::Original`, and preserve the original call input, receipt, and work count. Three acknowledgement and cleanup paths need additional custody review before claiming full failure safety:

- `close_jobs_step` may receive an `Original` failure before its retirement callback runs while `cleanup_fault` is already occupied. Assigning to that slot replaces the earlier failure. A failure from the retirement callback itself may have the same issue.
- `acknowledge_job_output_chunk_step` and `acknowledge_job_output_step` assign a new original failure to `value_fault` without first requiring that slot to be empty.
- The receipt word helper falls back to assigning `close_fault` when the other three failure slots are occupied; its ability to encounter an already occupied close slot needs proof.
- Moving the extra cleanup failure to `close_fault` alone is insufficient: `close_jobs_step` refuses while that slot is occupied, while `close_step` waits for registered jobs to close before retiring close causes. A complete fix must preserve both failures and allow paid retirement to progress without this cycle.

The actor context services a requested return birth before entering the dispatch body. A `birth.service` error therefore produces the `Original` case before the cleanup callback can retire an existing cause. A regression should induce that error with an allocated cleanup cause already held and registered jobs still active, verify both original allocation identities survive, and then verify both causes and the jobs complete paid retirement.

No native build was started by this audit and no source changes remain from it. The fresh queued EN1992 native run predates this audit.

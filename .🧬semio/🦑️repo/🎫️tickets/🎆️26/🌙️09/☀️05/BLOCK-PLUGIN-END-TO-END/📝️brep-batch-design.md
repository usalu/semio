# Original BRep local batch design review

Read-only source review; no product changes or passing batch proof.

The snapshot receiver batches up to 256 local actions, tests the 4096-work ceiling between actions, and stops at allocation, readiness, zero progress, insufficient demand, or nested Source selection. Its first action uses its selected work ceiling; the inter-action work bound does not bound every first action. The effect tracks measured work and the batch subtracts each completed receipt from remaining grant.

A first poll Pending returns no held tuple: retain the original issued action and quote. A later Pending returns Complete with prior progress and the exact tuple (remaining grant, body, remaining work, demand) for that continuation. The ordinal opener stores that tuple and resumes local polling with its exact values before choosing another batch.

Keep Pack and Source authentication and the nested path untouched. Only a new local selection may batch. Capture the held tuple outside the callback, including on Source refusal, and do not clear it when a complete batch contains prior progress. Resume any pending local action via step_local_poll, without reselection or rebudgeting. Preserve the existing confirmation and recovery distinction; explicit tests must establish recovery when Source settlement fails after returning a held continuation.

Post the aggregate receipt once and charge measured work once plus the existing Source invocation cost. A first Pending has no completed aggregate receipt; a later Pending retains the already completed aggregate but must not post it again when resuming. Failure and Source refusal must retain prior effects. Do not execute nested Source work in a local effect.

The quantum must fit actual turn issuance after scope overhead and meet the selected demand. Do not expand stock or issue an unbounded claim. The scoped capacity correction and producer preflight are separate work: no numerical batch quote or headroom formula is proven safe without an authenticated Source test. The held remaining work is not necessarily the originally selected work and must not be reconstructed.

Minimal tests:
1. Force a successful local action followed by a later Pending. Verify the exact tuple and aggregated receipt, constrain a resume turn to show no reselect, then resume exactly once and compare with the independent decoder. Cover first Pending, nested boundary, zero progress, error after progress, and scope refusal with held continuation. Observe Source work and receipts.
2. Cancel or fail at both first and later Pending; recover and close to terminal empty with paid retirement. Verify no premature publication, lost callback or duplicate posting. Reject a foreign Source and relocated Pack.
3. Run the existing mounted Block fixture with its unchanged 4096-turn and stock limits. It already closes receiver, picker and decoder through paid retirement and tests cancellation and stale revision before and after ready. Its early turn-4 cases do not prove a held continuation was reached. Add an observable deterministic held-Pending frontier if the Pack can induce it; otherwise use a lower-level fixture in addition to the mounted lifecycle. The direct stdio fixture uses cancellation after 3 turns and a 65536-turn limit, so it also does not establish held-Pending cancellation or the mounted timing gate.

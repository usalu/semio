# Targeted Repair Engine and Quiet Capacity Upgrade

The generation engine reads the retained parent by digest only for repair planning. The live pointer remains a tombstone throughout verification, inference and candidate qualification. A repair compares the live generation, null manifest, reason and parent when it publishes under structural custody. Publication conflicts return the live winner.

The fact planner verifies ordinary inputs against the retained parent and adds the receipt's forced owners to the dirty set. Existing streaming patching preserves unaffected fragment digests and fact rows. Missing base metadata or a wider plan requires full funding when the repair has an owner cap. The journal binds the tombstone and receipt. A sealed repair journal rechecks membership, facts and closure qualification before publishing. Interrupted partial repair waves are recomputed when another invocation resumes.

The repository capacity wrapper now offers exact peer reuse to the quiet-growth queue. A reusable publication ends that wait without booking rebuild capacity or recording that the grant grew. A failed exact restore can still request ordinary growth. The request marker stays present when another same-process caller is waiting, and the holder checks for withdrawal again under the ledger lock.

The private generation suite exercised two forced owners among twelve, retained facts and fragments, widened plans, a missing fact index, cancellation, sealed journal reuse, a stale journal and a peer publication. The capacity fixture reproduced a timeout with the old queue and passed after the change. The quiet-growth, wrapper and ledger fencing tests passed together with 18 tests.

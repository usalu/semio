# Managed overlay warm transition

Candidate: `🗑️generated/mq`. The stage-run mirrored-top set now uses policy and real roots plus only the current changeset; the prior staged and dirty paths remain in the restore/proof history. The existing overlay builder removes prior-only disjoint tops during a warm bring. Treating those tops as mirrored in the subsequent proof wrongly required their removed files to remain.

The staged regression drives two real overlay acquisitions and checks that an old-only top is absent and the new staged top exists. A neutral top-membership fixture is independently checked with SQLite. The staged regression and candidate have not yet passed a gate: run 20261229T124827551Z-76691-ly30xt was cancelled before execution while waiting for admission, and its inputs had changed after submission. Frozen candidate test run 20261229T125047695Z-83388-o6el93 is pending.

I mistakenly checked out the two Repo files into the pre-existing frozen `mn` stage and appended the regression there. This changed its manifest to SHA-256 `2be313bae988d7ed58c23d3d79e7c5849a2355bfe84b8adf4c629eb928960b67`. The owner was notified immediately and is restoring the stage; no further changes to mn were made.

Frozen candidate SHA-256: manifest `cbf4651c918a04e88cc3a13b6365a9e7099ccc75bf28fb272bad9d2e84f434d7`, stage-run source `9a652cde2140db58a78df312b45f67ec5120cdfb829758d2a2472b89927f4ad3`, test `be3429826c761062f9ea07b62add4200ae335d7c058e283ea372a692416afd3c`, fixture `e4021c79d4342960eeb7657922c7ecc209eb23f480f495985d68da47770c81a7`. The test is waiting for a managed overlay held by the md and lz jobs after fleet admission failed; no test result yet.

An isolated Repo-backed Bun run used the actual two-acquisition test against the live implementation. It reproduced `stage-run.proof.differs` for `prior/item.txt` in `20261229T125351169Z-93253-1rfbpw` while the SQLite cases passed. The same test with the exact staged implementation passed both cases and all eight assertions in `20261229T125400253Z-93739-g1ox5w`. The official full test remains queued.

The managed gate `20261229T125047695Z-83388-o6el93` passed all 13 stage-run tests, including the two warm-overlay cases and SQLite fixture. The staged manifest remains unchanged.

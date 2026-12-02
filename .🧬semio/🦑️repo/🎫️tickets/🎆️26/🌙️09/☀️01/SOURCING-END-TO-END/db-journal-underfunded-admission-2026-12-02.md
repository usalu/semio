# DB Journal Underfunded Admission

The durable group journal now checks the copy grant against the resident decision before moving it. Insufficient copy capacity returns Pending with the same NotSubmitted owner. Cancellation still wins over an insufficient copy grant and resolves Absent before mailbox handoff.

The existing real actor journal law now checks repeated underfunded turns, confirms the document frontier is unchanged, then admits the same decision and verifies the committed WAL contains the exact canonical Pack. Its cancellation law checks cancellation after an underfunded turn. Native execution is pending the coordinated check.

The remaining actor boundary is separate: the journal advance interface receives a physical grant but no original Work effect or per-turn physical receipt. Admission, actor ask/future custody, cancellation, and retirement therefore do not yet expose end-to-end Source Work and allocation/release evidence. This change does not claim that broader accounting is complete.

## Native Verification

The independent public-API Cargo target passed both laws against the actual actor. The corrected authored fixtures supply the canonical decision and anchor identities. Bun independently verified all three member Pack digests and the canonical unsigned decision digest, then checked the journal's matching decision and anchor identities. The actor tests verify that underfunded admission preserves the original decision, that a later funded attempt commits the matching receipt, and that cancellation after refusal keeps the frontier at zero.

The first funded retirement turn charges one Work unit before changing custody and returns the physical extent it releases. A zero-Work turn preserves the selected release demand. Both laws shut down their actual actor and WorkerPool. Their partially retired journal owners remain held in the test process because the original actor address and cancellation capability have no supported terminal retirement handoff.

The standalone `durable-journal-underfunded` Cargo integration target uses the public DB actor and the same first-party decision fixture, independent of the stale library unit suite. It checks repeated underfunded admission, the resulting actor frontier and receipt, cancellation precedence, and one paid preterminal close turn. Its explicit `ManuallyDrop` retains each partially closed owner until the test process exits; it does not claim terminal closure. The opaque actor Address can be the last `Arc<MailboxInner>` alias and the cancellation token can be the last `Arc<AtomicBool>`; their current API offers no bounded, receipted capability return, so safe terminal retirement needs an actor-owned alias/issuer port.

Coordinated command: `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-os-kernel-db-artifact --test durable-journal-underfunded --locked --offline`.

The shared fixture’s three `unboundOutcomeSha256` values differ from SHA-256 of their actual Pack byte strings. The integration test supplies independently checked hashes for the existing bytes to the real fixture constructor; the shared fixture and its dependent expected digests are unchanged. The retained close check now verifies denial under zero Work and a funded one-unit receipt. The coordinated rerun is pending.

# Draw Range Writer Custody

The isolated draft in .cache/drws/range-owned.rs starts from the digest in .cache/drws/base.sha256 and retains the unique actor receipt atomically in Pending at adoption. A paid stable writer slot requires the same source binding, operation, generation, window and receipt; closure requires the original binding and precedes candidate retirement. A foreign actor close blocks rather than borrowing a different exchange. Actor receipt and writer remain retained across pending turns.

A focused harness compiles the staged owner with stand-in framework and writer types. It passed one test covering foreign admission, foreign operation and source refusal, actor close blocking, and writer-before-candidate retirement (compile 20261212T111102692Z-23131-6ld859, execution 20261212T111110316Z-23343-b5beij). This is not a real cross-crate build, canonical Pack test, ACK integration, or mounted publication callsite.

The mounted operation already has source_identity.matches(cx), which must gate both writer advance and writer close. The stage still needs dependency declarations, a durable paid projection admission before writer placement, integration with the mounted completion and scheduler, and a real end-to-end test. The browser capability remains disabled.

The later .cache/drws/range-atomic.rs draft admits projection and writer together under the same retained effect from the already owned receipt, with no intermediate caller-held projection. The stand-in harness also checks a denied capacity grant preserves the receipt; it passed (compile 20261212T111335701Z-25613-i69jje, execution 20261212T111344588Z-25748-vowkk3). Production effect accounting and crate dependencies remain unverified.

The draft does not gate commit on the actual result-page ACK. Existing publish_with checks owned candidate scope but can be reached before Ready publication; an ACK-owned marker or equivalent authenticated receipt must be integrated before activation. A guessed candidate lease must not grant an early commit.

The later .cache/drack stages an exact QueryResult token registration and commit gate; the native MembersCtx accepted-ACK hook is a draft. The publication-side registration callsite and focused tests are not complete. Both repo and native fixture creation failed ENOSPC. The synchronous ACK hook has no StepContext, so it only seals a fixed boolean after the native page ACK succeeds; paid registration precedes presentation.

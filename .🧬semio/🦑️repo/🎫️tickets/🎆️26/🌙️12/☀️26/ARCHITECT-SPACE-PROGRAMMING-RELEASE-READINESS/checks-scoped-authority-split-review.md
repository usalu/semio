# Scoped authority split review

Read-only source review: the declaration job reexports the four canonical types from original-read; original-read declares the moved module and already has its direct dependencies. The moved tests resolve their relative fixture from the existing job directory and original-read declares their dev dependencies. The host reexports the canonical page constants from its existing kernel dependency. No definite cross-crate visibility issue or direct dependency cycle was identified. Rust compilation was not run.

`repo limits` receipt `20261229T162111436Z-41899-e4vd78`: actor-host host-test closure is 4,333 / 4,000 active lines; decl-app host-test source is 261,221 / 262,144 bytes. These are host-test measurements, not guest-only closure measurements.

A separate original-work accounting risk exists in `👷️job/📄️scoped-page-authority.rs` at the two `with_original_source_effect` calls in withdrawal and cancellation. An outer error after the callback exits through `?` before `consume_work`, while the ledger can fail after performed work and returns no work count on that path. This predates or is independent of the crate move. The existing scoped issuance actual-allocation and arbitrary-waker concerns remain unresolved.

### Declaration source headroom

The app declaration compiled a second copy of the reserved job outcome, bounded fault text and receipt helpers despite already depending on their tool-records owner. The two bodies below the owner-witness declaration compared byte-for-byte before the removal. The existing public app tool-contract path now reexports the same six items from the tool-records owner, with no dependency or lockfile change (`20261229T172518480Z-8693-ae4ht6`). The live source advisory now measures 253,625 of 262,144 production bytes and 254,454 of 262,144 library-test bytes (`20261229T172526760Z-8984-y9t9by`), down from 261,158 and 261,987. The deduplication is newer than the running native cc14 cut. It still needs native verification.

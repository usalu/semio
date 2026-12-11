# persistent builder: `branch_boundary_retains_each_row_and_releases_the_same_paid_owners` (2026-12-10)

Run: `cargo test -p semio-framework-value-persistent --test persistent-builder-resident` from `C:/semio/🧰️framework` (private lane `C:\t\pb`, deleted afterwards).

## Cause
- The failing quote is the builder's branch-phase quote: `2*size_of::<Roots<T>>() + size_of::<Option<Page<T>>>()` (persistent `📥️build/🦀️.rs`, `demand`). With 16 slots per page it is `2*16*size_of::<Option<PersistentList<u64>>>() + 16*size_of::<SealedShared<Page>>() + 16`.
- Measured: `SealedShared<u64>` = 80 bytes, `PersistentList` = 96. 2*1536 + 1296 = 4368. At 72 bytes per `SealedShared` the quote is 3984, under 4096.
- The 8 extra bytes per sealed row are the `cold` function pointer that the cold fast path (`ColdOp`, `retirement_cold_bytes`/`cold_release`) added to `SharedIssuer`, which `SealedShared` embeds by value. `SharedIssuer` carried seven pointer-wide fields in every sealed shared row, so each added issuer function grew every page and every builder quote by `16*8` (pages) and `2*16*(8)` (roots). Not related to RetirementFieldsPair, the BTreeMap retirement, `Leaf<T>` or the cold-run coalescing.
- The 4096 bound is not an arbitrary assertion: the builder schema declares `interactionQuantum.copyBytes = 4096` (`📥️build/🧬️schema/🔣️.json`, fixture `🧪️tests/🧫️fixtures/🔣️.json`). The production quote grew past its authored contract, so the production code is wrong, not the law.

## Fix (production)
`C:/semio/🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/🔒️sealed/🦀️.rs`: the per-type functions `cold`, `ready`, `work`, `demand`, `admit` moved into a new `SharedIssuerTable<T>` reached through one `&'static` pointer (const-promoted from the literal in `SharedIssuer::owned`). `SharedIssuer` is now `{table, native_admission, pub transfer_copy_bytes}` and implements `Deref<Target=SharedIssuerTable<T>>`, so every `issuer.cold`/`ready`/`work`/`demand`/`admit` call site is unchanged. `SealedShared<u64>` shrinks from 80 to 40 bytes, so the branch quote falls from 4368 to about 2450 and any later issuer function costs nothing per row. `native_admission` stays inline because it comes from a trait call that cannot be promoted. No law bound was changed.

## Second red found while verifying (shared-issuance crate)
`semio-framework-value-shared-issuance` lib test `sealed_shared_original_aliases_preserve_exact_payload_and_funded_header` was red (`originalPayloadOwners` 0 vs 1, `releasedHeaders` 0 vs 1). Independent of the layout change (`birth_bytes()` is the Arc allocation size only): the cold fast path now releases header and payload of the last handle in one step, so the step's `released_bytes` is `birth + original_bytes`, not `birth`. The accounting identity `cursor_releases == birth + original_bytes + cursor_births` still held. Law side fix, premise obsolete: the counting predicate in `🧪️tests/🦀️.rs` accepts `released_bytes == birth || released_bytes == birth + original_bytes`; every assertion and the fixture expectation stay unchanged.

## Verification
- `persistent-builder-resident`: 5 passed (was 4 passed, 1 failed).
- `original-ranked-updates-and-reads`: 2 passed. `original-vector-concat`: 3 passed.
- `semio-framework-value-persistent --lib`: 25 passed (the two traversal laws waited about 11 minutes on another process's repo promotion, then passed).
- `semio-framework-value-shared-issuance --lib`: 17 passed (was 16 passed, 1 failed).

FIXED

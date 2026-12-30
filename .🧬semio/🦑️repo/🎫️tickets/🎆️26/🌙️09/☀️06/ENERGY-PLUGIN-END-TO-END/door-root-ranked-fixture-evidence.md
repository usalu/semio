# Root-ranked identity and traversal fixture

The detached [fixture](door-root-ranked.fixture.json) and [SQLite oracle](door-root-ranked-oracle.mjs) passed seven cases in the Node REPL using Node's `node:sqlite` binding to SQLite. The oracle independently groups symbolic backing addresses in SQL and uses a recursive CTE to count the height + 1 page levels. It checks unique and duplicate rows, a symbolic zero-sized same-address case, a multilevel tree, exact grants, one-short depth and work, and an out-of-range rank. The source fixture is language-neutral JSON. This is a finite model, not an execution of native pointers, ownership or effects.

For the selected rank the conservative address-unique model refuses whenever another enumerated rank has the same backing. It is intentionally stronger than a single-rank comparison and is not an efficient implementation proposal: a complete uniqueness census must itself be bounded, paid, and valid for the entire authenticated snapshot. Even this model does not detect aliases outside the enumerated list, and cannot prove the indexed constructor's field identity law. The separate occurrence model observes distinct rank + 2 discriminators even at the same symbolic address; its `occurrenceDistinct` result is *not* permission to call the current unsafe constructor or publish an alias. An owner-approved law and actual lifetime proof are prerequisites.

The cost fixture models only the current persistent rank quote: work `16 * height + 6` and depth `height + 1`. Its budget verdict deliberately excludes binding and header copy, Source authority, receipt settlement and close costs. It is not a full admission quote. The immutable e4 source owner is `🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/🦀️.rs`: `PersistentList<T>` owns an optional `SealedShared<Page<T>>` root and `Page::Leaf` stores `Option<SealedShared<T>>`; `admit_leaf` checks a dense occupied prefix. `admit_branch` accepts a nonempty dense matching-height prefix, so a small multilevel tree is possible. `rank_observation_demand` and `rank_observation_work_demand` establish the modeled depth and bound. The proof draft's concrete root and row are `EnergyModelSnapshot` and `StateSurface`, selected via `model.geometry.get().surfaces`, with root-parent and checked rank + 2 identity.

## Narrow proposed API and law

This is a specification sketch, not an existing API or a compiled patch. A generic retained framework must not accept an arbitrary safe root-to-list callback as proof. It needs a sealed typed path witness minted by the owner of the actual root structure and validated by the framework/list owners. A possible surface is:

```rust
// Proposed signatures only; RootRankedPath does not exist in e4.
fn quote<S, T>(
    path: &RootRankedPath<S, T>,
    source: RetainedCloneRef<'_, S>,
    rank: usize,
    output: &RetainedOwnedProjectionAdmission<T>,
) -> Result<(RetirementDemand, u64), ValueError>;

fn admit_into<'r, S, T>(
    path: &RootRankedPath<S, T>,
    source: RetainedCloneRef<'_, S>,
    rank: usize,
    output: &mut RetainedOwnedProjectionAdmission<T>,
    effect: &mut RetainedAllocationEffect<'_>,
    reply: OriginalEffectReply<'r, RetainedCloneStep, ValueError>,
) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, ValueError>, ValueError>;
```

Required law: the path witness identifies a specific immutable list structurally owned by the authenticated root, without allocation, unwinding, user callbacks or unbounded traversal. The list owner selects the actual original rank through live sealed pages and retains the root lease transitively for the row alias's complete lifetime. Root identity, list/path identity, rank and selected address are immutable throughout the retained lease. The owner defines how repeated row addresses and zero-sized values interact with projection identity; a tuple containing rank is acceptable only if all retained-projection and proof invariants are shown to support occurrence identity rather than physical-field uniqueness. Otherwise, a funded, authoritative uniqueness proof must precede any admission. No local wrapper may assert this law for the existing unsafe indexed accessor.

The quote must cover checked rank and discriminator arithmetic, bounded traversal with depth at least `height + 1`, original binding and published header, all work, and all intermediate copies actually made. Owners must specify which physical demands combine by maximum or sum and how the reply records each receipt exactly once. Source authority, sufficient work and the full physical grant are checked before traversing or publishing. Refusal and short grants do not publish; any yielded Source reply retains the same flight and original owner for recovery. A projected host is a child of the original root, and the proof is a child of the host; retire in reverse order using real close loans and birth steps. Out-of-range and overflow are refused, not wrapped. The final type and exact signatures depend on establishing these laws and cannot be inferred merely from the sketch.

The next native test should exercise actual `RetainedCloneRef<EnergyModelSnapshot>`, `StateSurface`, `RetainedOwnedProjectionAdmission<StateSurface>`, original Source replies and captured effects against these cases, including alias and zero-sized witnesses where applicable, plus replacement lease, pending/recovery, cancellation and final handback. It must compare all work, depth and copy receipts, not only the fixture's rank component. Do not mount this sketch or open preview output on the model result.

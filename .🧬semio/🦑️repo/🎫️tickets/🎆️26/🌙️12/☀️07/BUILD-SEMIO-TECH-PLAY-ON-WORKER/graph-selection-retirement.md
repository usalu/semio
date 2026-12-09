# Retirement class for selections of the graph image

## Design
A selection is retired as one unit: `inference/selections/<id>` (publication, receipt, source analysis store `sa/`, optional leaves, member index) together with its owner checkpoint scope `inference/progress/<id>`.

Schema first (`closures/🧬️schema/🔣️.json`):
- `Protocol.retirementSelection`: the directories, the member role patterns (`publication`, `receipt`, `analysis`, `progress`), the order (newest write ascending, identity ascending), the reference kinds (`plan`, `pin`, `lease`, `idle`, `foreign`), `lowWaterBytes` (1 GiB) and bounds.
- `RetirementPlan.members.kind` gains the roles `publication`, `receipt`, `analysis`, `progress`.
- New definitions `SelectionUnit` and `SelectionPlan`.

Names (`🏷️names`): `selectionRole(path)` builds its regular expressions from the schema; `spill()` knows `inference/progress/<scope>/<2 hex>.pack`, so the closure proof no longer lists those packs as refusals.

Policy (`🪟️policy`): pure `planBuildGraphSelectionRetirementV1`: units least recently written first (ties by identity) while all selections hold more than the target. A unit with any reference, or with 0 bytes, is never selected.

Scan (`🗂️members/🔎️scan`): `retireBuildGraphSelectionsLruV1(root, port, control, options)`.
- References: `plan` is any retirement intent in `retired/` naming the selection (an unreadable intent references everything), `pin` is an in-flight or dead-grace pin of the group, a pin since a live builder began, or an `np` record pinned by the newest generation, `lease` is the non-blocking namespace writer (taken: skipped, never waited for) or the caller's own namespace, `idle` is a write within the protected idle time (10 min), `foreign` is an entry that is no regular file or directory.
- Retirement runs under the writer of the selection and re-checks idle time and entries under it. Removal order: optional leaves, `sa`, progress packs, receipt, publication, index; empty directories bottom up; a cancelled unit compacts its index.
- Reports bytes per role, busy and referenced units, dry run, cancellation and progress.

Reach:
- `repo cache gc` (area `graph-inference`): new `selections` port after the optional LRU, texts `gc.graph.selections.{within,plan,done}` in English and German.
- Headroom ladder: `retireBuildGraphOptionalGroupsHeadroomV1` (closures) now retires unreferenced selections under the genuine maintenance writer of each selection when the optional groups left the floor missed: first to the low-water mark, then, while the floor is still missed, every unreferenced one (the floor outranks the quota of a recomputable class).

## Files changed
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧬️schema/🔣️.json`
- `.../🧾️closures/🏷️names/🟦️.ts`
- `.../🧾️closures/🪟️policy/🟦️.ts`
- `.../🧾️closures/🗂️members/🔎️scan/🟦️.ts`
- `.../🧾️closures/🟦️.ts`
- `.../⚡️caching/💾️storage/🧾️ledger/📖️texts/🔣️.json`
- `.../🏗️build/🧹️cache-gc/🚰️reclaim/🟦️.ts`
- `.../🏗️build/🧹️cache-gc/⌨️command/🟦️.ts`
- new: `.../🧾️closures/🗂️members/🧪️tests/♻️selections/🟦️.ts` and `🐍️.py`

## Reclaim
`repo cache gc --area=graph-closures,graph-inference,graph-generations` (nothing hand-deleted):
- Retired 25 least recently written selections: 47991 files, 441.97 MiB (publications 387.66 MiB, receipts 40.22 MiB, analysis 13.85 MiB, progress 0 B).
- 14 selections stay: referenced by a plan, pin or write within 10 minutes (1.23 GiB remain against the 1 GiB mark). Their progress scopes stay with them.
- Graph image: 1.52 GB free before, 2.33 GB after (+791 MiB including the other phases); the collector reports 2.22 GiB free against its 2.00 GiB target.
- Closure inventories were kept (the collector asks for another run after indexing).

## Tests
- `repo test-file .../🗂️members/🧪️tests/♻️selections/🟦️.ts`: 7 pass, 0 fail (names against the independent Python model of the schema patterns; plan/pin/lease/idle/foreign references never retired; np pinned by a generation; in-flight pin of the live process and its release; dry run, within-target, cancellation, closed plan; 60 seeded images against `🐍️.py`: retired set, remaining bytes and bytes per role equal).
- Regression: `♻️lru` 14 pass, cache-gc `♻️quota` 3 pass. The ledger test `🧾️ledger/🧪️tests/🟦️.ts` has 15 pass and 1 fail ("compact Rust image has an explicit disjoint ledger root": reaches the live repository store, unrelated to this change).
- `repo typecheck` of the touched sources: the closure index passes after narrowing the custody to `kernel-ex`; no error remains in a touched source (errors elsewhere were not counted).
- Not run: the image-backed closure fixture suites (heavy); the headroom wrapper is covered by typecheck and the scan-level tests only.
- Promotion: `SEMIO_REPO_SEAL=promote repo test-file --dry-run <test>` promoted the test-file entry to `039f677d912cbb70ca8fb133001577f0163c8fed02a2e7fadd84d09bdbe79227` (it holds the final hashes of the scan and closure sources).

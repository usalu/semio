# Reset custody and publication audit

Read-only source audit, 2026-12-04. Paths are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`. No live reset was run.

## Public route and backend effects

`🏗️build/⌨️command/⚙️runtime/🟦️.ts:20,83` selects the backend under issued invocation and resource control, ensures dependencies, enters Dependencies Store, and dispatches reset only after rejecting extra arguments. Native success must cover the real backend effects and public invocation lifecycle.

* Semio (`🏗️build/🔧️tools/🐙️semio/🔌️backend/🟦️.ts:35,155`) opens Products with canonical root validation, clears `semio/actions/{ac,cas,tmp}`, then invalidates Graph. `🏗️build/🔧️tools/🐙️semio/🗄️store/🟦️.ts:248` removes those three roots; it preserves `locks` and does not acquire individual action locks. Do not claim reset is atomic against action writers.
* Nx (`🏗️build/🔧️tools/🧶️nx/🔌️backend/🟦️.ts:14`) invalidates Graph first, then invokes owned `nx reset`.
* Bazel (`🏗️build/🔧️tools/🏗️bazel/💾️storage/🗑️reset/🟦️.ts:16,22,33`) enters Graph invalidation and, within its callback, queued Products maintenance, validates a bounded census and deletes the three schema-declared namespaces. Its nested custody and prevalidation differ from Semio. Do not release Graph before Bazel Products maintenance.

## Graph state and generation

`🏗️build/🕸️graph/🛑️custody/🟦️.ts:31,68` validates Original control, enters Graph fact writer and the exclusive queued `build-graph-state:<store.root>` scope, checks the Store, then selects the reset schema names `canonical.json` and `authority.json` and their UUID suffixes. It validates bounded regular same-device, single-link files, rechecks and unlinks them. It then invalidates the generation pointer; backing fragments and other fact data are retained.

`🏗️build/📥️inputs/💾️storage/🟨️.mjs:275` opens the lease partition and command custody; it opens the Graph Store, tries the queued exclusive `repository-graph-facts:<resolved workspace>` lease, and rechecks the lease, Store and original ledger before executing the writer. On contention it releases the Store before waiting and retries (`:285–307`); this ordering matters for deadlock and unmount safety. Both the writer and `build-graph-state` scopes must remain alive through publication.

`🏗️build/🕸️graph/🕰️generations/🟨️.mjs:207,625` re-reads the pointer, compares the expected generation, and writes the next canonical pointer with null manifest, the previous manifest as parent and reason `reset`. The invalidate caller supplies the surrounding writer hold rather than a separate generation lease. Publication can report a failed compare-and-swap; the existing reset call does not inspect that boolean. A native implementation must explicitly handle that failure and must never report success after a failed tombstone. Deletion and pointer publication are separate effects; interruption may leave a partially reset state and retries must be safe.

## Graph and Products are different receipts

`⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts:175` opens and rechecks the physical image, enforces the Graph format only for Graph, and obtains a partition-specific reservation before exposing the Store. `.../🏪️store/🎟️reservation/🟦️.ts:20–64` derives receipt and owner from the partition: `graph.json` / `repository:graph-store` versus `products.json` / `repository:products-store`. Both require the correct committed allocation, physical image and lease checks. Products uses `persistentStateArtifactBudgetV1(filesystemBytes)` as its maximum artifact budget; Graph uses its declared `maximumArtifactBytes`. Receipt publication is serialized by the image charge lease and uses a temporary, synced write and rename; observing one receipt is not authorization for the other.

The Rust reader (`.../🏪️store/🎟️reservation/🦀️.rs:17–24`) currently admits only `Charge::Graph` and `Charge::Diagnostics`. The settled Graph read API is a read capability for a settled Graph image, not Products admission, receipt creation/recovery, nor exclusive mutation authority. Extending an enum or changing the filename alone does not establish Products custody or its budget semantics.

## Narrow sound native vertical slice

Implement the real public Semio reset first, leaving Nx and Bazel on their existing complete routes until each backend is migrated. Reuse the current invocation, dependencies, partition mounting and lease owners; add native Products admission with its actual charge policy, receipt and journal/identity checks, plus the required mutation capability. Under live Products custody remove only the three Semio action namespaces, preserving locks and unrelated siblings, then enter the existing Graph writer and state-exclusive scopes, perform the admitted file checks and publish the reset pointer. Keep cancellation, progress, Store/lease rechecks and error propagation across both phases. Do not add a standalone worker or link Graph receipt authority to Products.

Test using isolated private image/lease fixtures only: independent language-neutral vectors for each backend order and namespace, Products versus Graph receipt owner and budget rejection, pre-existing versus newly settled reservation, changed Store/device or symlink refusal, held writer contention, pointer compare-and-swap conflict, cancellation between phases and retry after partial effects. Compare successful and failed outcomes with the retained implementation, including Nx and Bazel routing; never exercise reset on the shared live Store. Existing Graph generation head-only and reservation test fixtures provide useful custody setup, but read-only Graph tests alone do not prove write or Products authority.

## Products observation implementation

The existing native Store now exposes `observe_existing_repository_products` as a scoped read-only Products receipt observation, reusing image, mapping and journal read custody and rechecking their physical identity. It selects the Products owner and receipt and derives allowance by subtracting the persistent-state `chargeBytes` in the authored schema from Products filesystem bytes. It neither creates a receipt nor authorizes mutation. A private filesystem test exercises the Products receipt and journal, wrong allowance and owner, and receipt replacement. The coordinated locked Store library suite passed 16/16, including this private Products receipt test (`🗑️generated/native-store-split-rerun.log`).

Independent SQLite arithmetic against the actual policy schema: `25,768,755,200 - 1,075,838,976 = 24,692,916,224`; the schema charge also equals its maximum backing plus metadata.

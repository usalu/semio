# Retained transition comparison recovery

The descriptor emitter failed with unresolved `RetainedTransitionRowComparison` in run `20261229T142032330Z-42466-lx710d`. Local causal crate lacked both the comparison and its export. Authenticated peer `g1-m01` provided the exact missing source, language-neutral fixture, and crate wiring. Restored source SHA-256: `8ce109714a27a2e1e3b6b94c9978ad69e8e06b3800c5e3b0c922398f87aa5dbf`; fixture SHA-256: `bc2921926eb0c24213d17fdcb140741b1e59f374f7b71d2d4c57322d819f6351`; resulting crate glue SHA-256: `72469064237e98ca7d04cc84652850ccbd937109765b981ca919bb1f58b0875b` (matches peer).

The retained comparator covers complete causal rows and pins both inputs. Its existing embedded test consumes 17 neutral fixture cases and uses SHA-256 as an independent payload oracle. A light Node SHA-256 check confirmed the 17 fixture expectations, manifest dependency paths, required dependencies, owner declaration and export. This does not execute the Rust comparator; the live descriptor build owns compile verification, and the focused Rust test remains unrun to avoid competing build work.

## Scoped consumer recovery

The next emitter attempt compiled the causal crate and found E0106 in the store candidate. Authenticated `g1-m01` provided a newer comparator source (SHA-256 `3ecf59b8dc934ced368a34deb075835e5aa711de0934ce71dcbc43f24b8d5e76`) with a scoped cursor and fixture-driven comparison against the borrowed cursor. The exact peer consumer differs in three lines and now matches locally. Exported the scoped cursor through causal and replication; SPR forwards the replication causal module. The candidate reauthenticates row and ledger identity on each turn. No separate Rust test or competing build was started.

A concurrently synchronized component also contains a distinct address-based `RetainedTransitionRowComparison`. The explicit package-root export shadows the component glob and the component module is private. Both sources were preserved for their owners; compilation and reconciliation remain pending.

## Native pass source drift

The E0433/E0425 pass admitted replication facade SHA-256 `47a172cb2399aa8153ac1e4d497153b2175eb95a9791b0f3449f42bfe7975bb0` (38994 bytes), then reported observed SHA-256 `86a5d28e6aa1dc6290f11dd33723002b095b5b702ffeaccaf95d55e31003ae9c` (39025 bytes). The latter matches current source including the scoped export. The native operation detected drift and started another pass. Store-derived Cargo.toml resolves the local SPR package directly; root Cargo.lock contains a single SPR 0.1.0 entry depending on replication. Current SPR reexports `protocol::causal`. No export change was made during this inspection; the new pass must confirm the complete path.

After the stale-pass E0425 diagnostic, the next descriptor compiler pass emitted newly compiled artifacts for `semio_framework_replication_causal`, `semio_os_spr`, and `semio_os_store_engine_derived`. The coordinator read those three `fresh=false` Cargo artifact records from the active run in `20261229T155425028Z-78085-mv5zy4`. Execution of the Rust comparison fixture and final descriptor publication remain separate pending checks.

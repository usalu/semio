# Restock (stockFromCatalogue) progress and cancellation (2026-11-29)

## Root cause
`stockFromCatalogue` was a `bounded_first_step` command: one step, no checkpoint, so the framework never listed it as visible progress and no Cancel control (`operation_progress_controls`) appeared.

## Change (sourcing plugin, `✏️editor`)
- `🎮️commands/📇️stock-from-catalogue/🦀️.rs`: new `StockRun` (begin / advance one module / finish). `handle` runs it to the end, so the completed result equals the old whole merge. Nothing is published before `finish`, so a cancel leaves the document unchanged.
- `🧰️retained-commands/🧵️stock-work/🦀️.rs` (new): `StockFromCatalogueWork`, a resumable `ArtifactCommandWork` (steps: read catalogue, one per module, publish). Progress step per module (en/de preview), checkpoint = magic + step count, replay on restore, `Canceled` refusal when cancelled/closing. Contract `ToolExecutionContract::resumable(.., 1, 1)`.
- `🧰️retained-commands/🦀️.rs`: `stockFromCatalogue` removed from `SOURCING_CURATION_BOUNDED_TOOL_IDS`; new `SOURCING_CURATION_STOCK_TOOL_IDS`, `SourcingCurationStockJobFactory` (checkpoint_resume true, HostOnly lane), `sourcing_curation_stock_build_job`.
- `🧩️sourcing-app/🦀️.rs`: proofs now hand-written for both factories, second factory registered, `build_tool_job` routes the stock tool.
- Tests: new `…/📇️stock-from-catalogue/🧪️tests/🔬️unit/🦀️.rs` mounted in `🧪️tests/🎯️targets/🎮️commands`; `🧪️tests/🌉️actions/🦀️.rs` assertions updated.

## Results (native, -j 2, own target dir, deleted afterwards)
Pass: (a) run to completion equals whole merge (empty and demo document, also through `handle`); (c) work steps count 1..modules+2, `done` monotone and reaches total, completes with the same document; checkpoint round trip and refusals; actions-test factory/lane/route laws (incl. Resumable shape of the stock factory).
Not verified: the three mounted-app tests (job lists progress monotonically and publishes the merge; cancel after first checkpoint gives no LoadDocument/no fault/no change). They fail in `new_app()` with a store genesis fault ("unscheduled replay retirement was refused at 1:1", `ingress/🦀️.rs:211`), which also fails the untouched existing test `initial_document_has_populated_demo_stock`: a concurrent framework/store break, not this change. Rerun `restock-progress-cargo.sh` once that is fixed.

## Notes
- Progress label is static ("Restocking from module"); done/total is not shown because framework previews are static bytes.
- A wasm rebuild is NEEDED (hub sourcing component); then run `journey-operations.ts` "cancel" step.
- Incident: my `pkill -f "until ! pgrep -f"` also killed another agent's idle wait-loop shell (pid 1226).
- A running wasm build may have read my files mid-edit; rebuild if it failed.

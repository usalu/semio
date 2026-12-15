# Note export: "UnsupportedOwner: scalar result is not frozen" (2026-12-14)

## Where
`OwnedRuntime::with_original_scalar_escrow` in `🧠️interpreter/🏃️runtime/🎟️call/🦀️.rs` (host-side interpreter that runs the guest; not compiled into the note WASM). It refuses unless the instance has no `original_unit`, the scalar phase is Ready and the export is a frozen-header export.

## Why
The guest fails admitting the export input (the `Failure` receipt of the two earlier reports, now settled as a failed input disposition). A failed input keeps its donor (`original_unit` in `AwaitBudget`, `failed`) until cleanup is authorized, and its actor-failure services (Publish/Read/Borrow/Acknowledge ActorFailure) run as scalar calls while that unit is still present (`failure_service_allowed`, fixture `🧪️tests/🧫️fixtures/failed-input.json`). Borrowing the frozen header of such a service hit the blanket `original_unit.is_some()` guard, so the poll refused with "scalar result is not frozen" before the failure could be read, acknowledged and the input cleaned up.

## Fix (host side)
- `failure_service_export` and `failed_input_serves` in `🧮️unit/🦀️.rs`: a frozen scalar header is borrowable while the unit is a failed, awaiting, unstarted input and the export is one of the five actor-failure services.
- `with_original_scalar_escrow` uses `failed_input_serves` instead of rejecting any live unit.
- Law test `original_unit::tests::only_actor_failure_services_borrow_a_frozen_scalar_while_a_failed_input_holds_its_donor` (iterates every `OwnedSemioExport`).

## Rebuild
Gateway only (`repo run @semio-tech/framework-os-mcp-rs:build`). No note component rebuild.

## Still open
The first cause remains: the guest's input admission for the export fails. After the failure service can be read, the real refusal text should surface in the gateway reply.

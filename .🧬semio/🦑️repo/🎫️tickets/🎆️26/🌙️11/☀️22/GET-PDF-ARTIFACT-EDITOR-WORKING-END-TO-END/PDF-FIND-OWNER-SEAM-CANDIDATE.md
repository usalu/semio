# PDF Find owner seam candidate

The ticket-only `pdf-find-owner-anchors.mjs` checks the current anchors below. It passed via `repo tools exec --light node`. It is a source predicate, not a Rust typecheck, binder test, or implementation of Find.

## Exact retained-work handoff

In `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔖️checkpoint-and-work-contract/🦀️.rs`, insert the following field adjacent to `pub operation: &'a AppOperationContext,` in `ArtifactCommandInputs`:

```rust
pub instance_owner: Option<&'a semio_plugin_decl_tool_contract::ArtifactInstanceOperationOwnerHandle>,
```

Use the actual existing imported/exported path for this handle if the crate exposes it differently. In `🧵️retained-command/🧵️retained-command-job/🦀️.rs`, at the sole `ArtifactCommandInputs { ... context: self.context.as_deref(), operation }` construction, add `instance_owner: self.producer_instance_operation_owner.as_ref()`. The retained producer already transfers `Some(instance_operation_owner)` to that field of its payload in `🧵️retained-command/🏭️producer/🦀️.rs`; the retained job already owns and retires it. This change only borrows it for the work step. Update the exhaustive input destructures in the work-contract module and two plugin test fixture files to ignore the additional field. Do not construct a fresh owner, clone one into PDF state, or synthesize an ID if it is absent.

In PDF `✏️editor/🫧️transient/🧵️work/🦀️.rs::ViewCommandWork::step` and `✏️editor/🫧️transient/🔭️reader/🦀️.rs::ReaderCommandWork::step`, require the borrowed owner for all Find entry and continuation paths before index access; a missing owner is a typed fault. Carry `&input.operation.parent_document_id` and the complete `input.operation.canonical_base_revision: [u8; 32]` alongside the borrowed owner. Refactor `read_step` and `retained_view_step` to accept that explicit source context where Find needs it; do not silently use the previous optional u64, zero revision, pointer address or a global cache. Other view intents may remain independent of Find ownership.

## Exact render handoff

`ArtifactView` already exposes `instance() -> Option<&ArtifactInstanceOperationOwnerHandle>`, `parent_document_id() -> Option<&str>` and `render_operation() -> Option<AppRenderOperationContext>`; the latter contains the full canonical revision. In the actual PDF editor/viewer body entry, construct a borrowed Find source only when the body needs search. Require all three values and return an explicit UI assembly error on absence. Pass that source through `render_page_body_peers`, `render_page_body_of`, `render_view_body`, `render_reader_body`, and the 1.4 lifted and 1.7 direct/kit callers. In the reader, `👁️viewer/🦀️.rs::render_reader_body` currently passes only snapshot and truncated publication revision; change that call to pass the source constructed from its `doc`. The two direct editor peer-render callers similarly have `doc` and must pass it. The lifted 1.4 caller must use the original `doc` owner and full revision while passing the lifted page snapshot, not an address of the temporary lift as identity.

The host projection binder in `🧵️instance/🖼️render/📥️staging/🪟️projections/🦀️.rs` uses `.with_instance(self.tools.instance_operation_owner.clone())`, while the retained producer receives the instance operation owner from the typed request. Confirm by an actual integration test that the same live owner is supplied to both paths, including reader, lifted 1.4 and close/reopen. The pure source check does not prove that lifecycle binding.

## Typed session and lifetime

Use a typed controlled-retirement session in the existing instance owner. Its source key must include the complete revision, parent document identity and a mount lifetime that cannot repeat across replacement; the borrowed owner itself supplies instance scope only if its registry is actually retired or refreshed on replacement. Distinct query/case/epoch state belongs inside the session. A complete key comparison occurs before scanning; never fall back to a thread-local or shortened revision when owner/source is missing, busy, closed or changed.

The current `with_inference_session` is stepped and takes a live `StepContext`; its controlled-retirement requirement and access state must be respected. The cold facade can allocate and mutate, so calling it from render is not a safe bounded read design. Add or use a read-only paid projection of the existing session for rendering, with an explicit unavailable/busy result; advance in bounded work steps and publish progress, avoiding synchronous cold reconstruction. A mount replacement with a reused owner/parent ID and equal revision must still retire or distinguish the previous session. The source handoff alone does not provide this lifetime proof.

## Required verification

Test real host-created editor and reader owner identity across retained work and rendering, exact 32-byte revision and parent propagation, absent owner refusal before scanning, busy/cancelled/closed access, two documents and two simultaneous app instances, in-place document replacement, close/reopen, different revisions with equal first eight bytes, and a pending scan rendering without extra pages scanned. Include A→B→A and case-change stale continuation tests after the separate declared generation action is implemented. No product file was modified by this candidate.

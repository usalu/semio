# 🎟️ Core extension handle claims

## Protocol
- Reserved capability `extension.claims`, payload `{"session","handles"}`; empty `handles` means the session holds nothing / closed. Handlers may not register this name.
- The router (not the guest) stamps `"session":"<pluginId>#<instance>"` as first member of `evaluate`, `tessellate` and `extension.claims` requests (`🎠️kernel/🔀️extension-routing`, Rust + TypeScript twin, one fixture).
- `ExtensionInvocation::notify` (no `response_action`, request id 0) is fire and forget; an empty extension id reaches every extension the session reached.
- Instance close is router side: each reached extension gets the empty claim.

## Receivers
- SDK: `ExtensionBundle` → `ExtensionResourceOwner::{begin_claim, claim}`; `ExtensionClaimLedger` and `ExtensionSessionTickets` in `🧩️extension/🎟️claims`.
- draw: per-session owner on the drawing store (`begin_drawing_claim`, `claim_drawing_handles`); in-flight results of other sessions are protected.
- brep: ledger over authority claims → `retain_geometry_handles`; dead mesh cache entries are extracted.

## Senders
- `FlowEvalSession::claim_request` = every `handle` string in outputs, inputs, node cache and shown previews; `None` while the cache is locked or while nothing was ever held.
- Sent after a converged evaluation by the flow tick, the retained flow evaluation job, and procedural 2d/3d preview-eval.
- The in-process sweep (`claim_live_drawings`, `holds_drawings`, `release_drawing_claim`, drawing-only collectors) is gone.

## Verification
- TypeScript `🏛️ShellHost/🧪️tests/🎟️extension-claims`: 3 pass.
- `🪝️extension-invocation` test updated for the stamped request. Under bun it fails on `toHaveBeenCalledExactlyOnceWith` (not available) and on a `retainedProgress` fault field; the run did not finish and was stopped; `📥️inbound-request` did not run.
- No Rust was compiled or run.

## Open
- Native wgpu delivers close releases at the next dispatch; MCP sends none when a channel drops.
- Claim processing in the extensions allocates without receipts; ledger maps are dropped unfunded on close.
- Objects made outside an `evaluate` (inference service) are released by the next claim.
- `semio-os-flow-drawing` may now be a test-only dependency of the flow host.
- Tests that count extension invocations after convergence may now see one notification more.
- No Rust law yet drives a whole draw or brep extension with many parameter changes in two sessions; the bound is covered by the ledger/store laws and the shared fixture.

## Preview of lists
- The procedural previews walk nested lists of the evaluation document per item (3d `collect_preview_channel_side`, 2d `collect_evaluated_drawings`). The Flow app has no such preview yet.

## Second round (2026-12-22)
- Correction: `FlowPreviewCompletedReceiver` IS used in production (generation3d `preview-eval/📥️tessellation`); it stays.
- Deleted (checked unused): `FlowSourceReadTarget` (request now has `target_kind`, `target_port`), list walk and `EndOfList`, `into_preview_source`, `FlowPreviewSource`, `📨️request` (tessellation writer + schema), `FlowInvocationOrigin.preview_source`, their Rust/TS laws and fixture rows.
- New laws (not compiled): draw `🧪️tests/🎟️claims`, brep `🧪️tests/🎟️claims`: two sessions, 12 rounds, over the real extension bundles. Draw dev-dependencies got `serde_json` and `semio-framework-job` `testkit`.
- TS: `🔎️read` 10 pass under bun. Vitest (react config): `📥️inbound-request` and `🪝️extension-invocation` 54 pass, 1 fail ("preserves a typed extension fault": the completion fault carries a zero `retainedProgress` the fixture does not have; code outside this change).
- NOT built: the Flow Preview window. Already present in the Flow app: `setPreviewOff` per window config, its en/de context-menu toggle, a text-only generate-mode preview window. Missing: preview window in edit mode, key binding, 2D/3D rendering, selection sync, and lifting from procedural (2d drawing-layer projection in `io/text/snapshot`; 3d items/meshes in `preview-geometry`; tessellate receive custody in `📥️tessellation`).

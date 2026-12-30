# Layout core size audit — 2026-12-27 06:26 UTC

The retained managed guest has `semio_hub_layout_component.core.wasm` at 197,483,986 bytes; its receipt reports 219,599,138 shipped WASM bytes. The artifact has no font files; fonts appear in source-tree rows, while shipped payload is core plus split cores, JS, bridge, interfaces and descriptors.

The repository `.cargo/config.toml` already uses a size-oriented wasm-release rationale: `opt-level = "s"`, thin LTO, `codegen-units = 1`, symbol stripping, non-incremental output, trim-paths, and `-Z share-generics=yes`. A further profile knob is not a safe first fix.

The concrete closure owner is Layout IO: `✏️s/🔌️plugins/📏️layout/.../🚪️io/📦️packages/🦀️rust/Cargo.toml` directly links STEP background geometry, Semio PDF/STEP/IDML/PNG artifacts, XML/ZIP, drawing import/export, and Semio document/image/presentation/drawing artifacts. The descriptor advertises DWG, DXF, STEP/STP, PDF, IDML, PNG/JPEG/GIF/WEBP and model formats, matching this broad closure. Removing these would break public export/import contracts.

One safe long-term reduction is component-level lazy format isolation: keep editor/model, SVG/PNG/PDF preview, Semio archive and linked-image/drawing dependencies in the primary guest; move CAD/STEP/DWG/DXF and IDML codecs behind separate export/import components loaded only when commands are invoked. Preserve command/descriptor contracts and verify each isolated component with the existing export journey plus blank/Preview SVG-PNG-PDF oracle. This is an architecture change, not a profile toggle for the active retry.

## Managed binary section census

The approved Pages release’s optimized primary core is 197,483,986 bytes. The browser transfers 30,353,381 gzip bytes. A bounded section-header scan read 180,363,428 code-section bytes across 550,964 defined functions, and 15,648,107 data-section bytes across two segments. There are no custom sections. The two adapter cores add only 1,528 raw bytes and 762 gzip bytes. See repo run `20261227T062651344Z-66697-35xvly`.

The roughly 91% code share rules out custom-section stripping as a first improvement. The primary browser code path should keep its static rendering and local authoring features while moving optional documented format capabilities to independently loaded guests. Future release coverage needs explicit small-path startup timing, link and codec demand timing, and archive and export parity before that split can replace the current monolith.

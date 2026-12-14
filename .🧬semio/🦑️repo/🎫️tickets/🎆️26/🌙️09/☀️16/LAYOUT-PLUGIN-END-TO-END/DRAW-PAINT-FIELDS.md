# Draw Borrowed Paint Fields

The mounted scene JSON source now projects borrowed fill, gradient stop, stroke, and path segment fields in the Draw model's wire shape without constructing a whole value tree. Stroke dash omission and empty dash are distinct; arc largeArc and all path variants are included. Invalid field and element paths return a ValueError.

The child module contains an owned test that walks its actual borrowed output and compares it with serde_json serialization of the Draw model. It uses the existing neutral Draw fill fixture and adds direct stroke, segment, solid and empty-gradient cases. This test has not yet been compiled or run; the parent owns the native build slot.

Rust syntax was parsed by the repo-managed nightly rustfmt --check; it returned 1 for formatting differences. Run the focused native test with the repo test route for package semio-s-artifact-draw-drawing-scene-mounted, filtering borrowed_fields_match_serde.

Changed source: ✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🧵️mounted/📃scene-json-source/🎨️paint-fields/🦀️.rs.

## Mounted API Audit

Read-only inspection confirmed the framing work consumes prepared geometry in min/max form and mirrors the existing visible-node bounds calculation, including transformed stroke radius. The artboard traversal uses the geometry owner segment bounds and the same chunked text fallback calculation; model types and borrowed PagedList lookups match the new modules. The mounted artboard record matches the existing viewer shape and colors.

The mounted viewer intentionally embeds image src: it currently has only the borrowed Layers lane. The canonical view owner emits assetId instead, which requires a separate raster-source lane. The existing borrowed-page helper accepts one borrowed lane plus inline layers, and rejects a prepopulated raster source or lane list, so an all-paged dual-lane viewer requires a new multi-lane authority and retained owner. No native compiler was run in this audit.

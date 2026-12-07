# Raster Integration Audit

- The Raster manifest declares `circle-dashed` and `wand-sparkles` for ellipse and wand. Neither exists in the built-in generated icon catalog (`🧰️framework/🔨️modules/🖼️assets/🔣️icons/🤖️generated/🖼️icons/🟦️.ts`); the React resolver falls through to a catalog key. These icons need supported IDs or catalog assets. The other eight Raster icon IDs are present.
- The inspected Rust `Paint2dScene` literals in Raster, UI scene and WGPU renderer all explicitly include `selection_cancellation`, `selection_merge`, `composite_window_id`, and `composite_camera_json`. This is a static inspection, not a compilation verdict.
- Composite and Navigator config owners both use the same `RasterCompositeWindowConfig` state and mutation types, so `current_for_window` and `from_snapshot_for_window` match their declared return types. Their window-kind IDs remain distinct. Runtime routing and registry admission still require the in-flight native checks.
- The tracked component descriptor remains stale until regeneration, as noted in the existing progress report. No tests were run in this read-only source audit.

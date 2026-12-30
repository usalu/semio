# Ruler guide source audit — correction

The initial claim that the active Draw Inspector exposes persisted guides was incorrect. The apparent guide Inspector and command implementation are disconnected source files, not registered active controls. No live-browser guide behavior has been established.

The active canvas imports `DrawingSnapshot` from `semio_s_artifact_draw_drawing_model::snapshot` in `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs:8`. Its definition is `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs:18`. The snapshot fields are schema, id, title, layers, assets and artboard; it has no guides field. The `DrawingLayerNode` variants in the same schema root are shape, path, text, image, group, boolean and trace, with no guide variant. A normal line layer can be drawn, but this audit found no active separate persistent guide representation.

The active properties panel `✏️editor/📌️panels/🔍️properties/🦀️.rs` does not declare or call its sibling `📏️guides/🦀️.rs` section. Across the Drawing Rust source, `guides_section` appears only at that unused function definition, while `addGuide` appears only inside that unused section; the unregistered command also references the nonexistent snapshot field. `CanvasGuideSessionV1` in the renderer likewise has no current Canvas2dHost caller. These artifacts are not proof that the requested release included a persistent-guide feature.

The active canvas does offer rulers and a grid: `canvas/🦀️.rs` projects `rulers` and `grid` from window configuration. Its `overlay:snap-guides` is a transient gesture preview; the snapping session builds candidates from artwork/artboard geometry and optional grid. This is separate from stored, editable ruler guides.

A tentative metadata/painter wire and test were removed immediately once the missing snapshot field was discovered; no guide production change or guide test remains. The attempted single-worker Vitest run was stopped by the memory warden before execution. This is source evidence, not a native build or browser observation.

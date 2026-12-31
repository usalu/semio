# Map large-selection capacity audit

Read-only source trace. The n4 browser observation supplied to this review was a 4,000-point import that saved, followed by Select All reporting 4,305 selections and a `gis2d.play.composite: ui.fixed-capacity` map fault. The exact fault stage and selected-ID byte size were not captured in this review.

`gismap/.../✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🦀️.rs` assigns `interaction.feature_selection_json(document)` to `TiledMapScene.selection_json` and passes the scene to `scene_surface`. `gismap/.../✏️editor/📋️constants-and-io/🦀️.rs:67-69` serializes every selected matching ID into the positions, routes and regions arrays. Its `bag` also performs a linear feature scan per selected ID.

`🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🗺️tiled-map-scene/🦀️.rs:61-87` says the surface spine is fixed at 32 KiB and lists only `mapDescriptor` as an external lane; selection remains in the spine. The JSON string and its encoded representation grow with selected IDs, so fixed-surface admission is a strong candidate for this failure after Select All. The source alone does not establish its exact encoded byte count or prove that this particular fault came from `scene-surface.encode`. Capture the complete structured failure and serialized spine/selection sizes to confirm.

The shared Rust tiled-map lane declaration and TypeScript lane table in `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🛤️lanes/🟦️.ts`, along with their language-neutral lane fixture, jointly define transport. World3d already declares selection as an overlay lane; any tiled-map transport change must preserve full selection and update both sides and the fixture. No build, browser or product change was made in this review.

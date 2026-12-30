# Component example release journey

`🧪️component-journey.mjs` opens the normal Example selector, selects each authored component, waits for a new result mesh and visible canvas, exports GLB through the Export panel, and uses glTF Transform NodeIO to compare decoded geometry extents and triangles with the shared JSON fixture. It checks all four German option labels in a separate browser context. Output must be placed under this ticket’s generated directory.

Run against the candidate after it is served:

`repo tools exec --light bun -- ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🧪️component-journey.mjs" http://127.0.0.1:51817/ ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/component-candidate"`

Installed build on 51816: selector and existing options verified; empty example export disabled; finished sample loaded, GLB exported, and glTF Transform parsed one mesh. Its scene instance JSON remains unchanged across geometries, so the journey observes the mesh content instead. The old installed build has no component options. Candidate execution remains pending.

## Candidate 51817

The full Chromium journey passed for all four components: selector, mesh content change, visible canvas, GLB export, glTF Transform decoded extents and triangles, and all German selector labels. Window: 60 triangles; door: 48; timber wall: 84; ribbed plate: 60. All four screenshots were inspected and show the intended distinct component geometry.

An opening notice appeared in the screenshots taken during loading; a separate window selection observed it clear automatically after 4.46 seconds, within a 30-second limit. No persistent notice was reproduced.

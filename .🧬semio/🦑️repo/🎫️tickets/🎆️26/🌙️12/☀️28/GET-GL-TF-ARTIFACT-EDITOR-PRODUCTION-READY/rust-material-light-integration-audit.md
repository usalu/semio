# Rust material and light integration audit

Source audit only; no native or browser execution. No new actionable defect was established in this limited pass.

- `🚪️io/🎬️scene-assembly/🎨️material/🦀️.rs:172-195` resolves `KHR_texture_transform.texCoord` ahead of the base texture coordinate, checks that the primitive has the selected set, and projects offset, rotation and scale per texture. `🧵️body/🦀️.rs:219-232` emits the UV sets used by that projection. `mixed-texture-stroke-emission.md` records independent browser-material checks, but explicitly does not execute this Rust producer; an end-to-end neutral glTF fixture through the real Rust assembly and browser remains useful.
- `🎨️material/🦀️.rs:201-202` carries unlit extension presence; `🦴️rig/🦀️.rs:148-171` carries placed punctual light type, node, color, intensity, range and cone angles with extension defaults. This is projection evidence, not proof of final rendered lighting. `👁️viewer/🧩️surface/🪟️viewport/🧪️tests/🔬️unit/🦀️.rs:31` has a minimal punctual-light document but is not a pixel-comparison test.
- `stroke-alpha-fix.md` and `stroke-texture-preview.md` already document triangle/stroke alpha handling and focused WebGL checks; this audit did not duplicate them.

Suggested test boundary: feed one real Rust-assembled scene with separate UV sets, a transformed texture, unlit and lit materials, and a placed spot light into World3d, and compare the resulting rendered properties and pixels against an independent glTF loader. This would connect the existing producer and consumer tests and cover defaults; it is a coverage gap, not a confirmed rendering defect.

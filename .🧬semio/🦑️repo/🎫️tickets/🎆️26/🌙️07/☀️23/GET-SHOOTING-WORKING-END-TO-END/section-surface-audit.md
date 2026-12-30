# Cutting surface and projection audit

Read-only source audit of the live tree. No product files changed and no tests executed. This is static wiring evidence, not proof of a functioning browser session.

## End-to-end controls

- The native inspector at ✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs:213 offers preset, hatch, fill, origin and normal coordinates and removal; lines 372–399 offer projection, framing, zoom, FOV, position, target and up. Commands at …/✏️editor/🎮️commands/📷️shot/🦀️.rs:178 validate section values and emit SetShotSection; lines 767–824 derive preset planes from model bounds and clear them. Camera patching at line 397 accepts orthographic and perspective.
- …/🚪️io/📝️text/📸️snapshot/🦀️.rs:371 sends camera pose and projection to icon render, and lines 443–452 send section width, origin, normal, hatch and optional fill. Scene camera conversion at line 481 constructs World3d orthographic or threePoint projection and preserves camera framing. The typed browser request is 🧰️framework/🔨️modules/🖱️ui/🎨️styling/🌓️theme/🧊️icon-render/🟦️.ts:95 (normal points into removed half).
- Browser 🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🟦️.ts:67 passes section through geometry cutting and cap/hatch drawing; …/🖋️drawing/✂️section/🟦️.ts:111 uses the requested fill and hatch patterns, and …/🖼️raster/🟦️.ts:84 clips raster surfaces while the plan at line 22 overlays section vectors. Camera construction is in …/🔌️host-ports/🟦️.tsx:338,435.
- Native scene editor …/✏️editor/🎭️modes/✏️edit/🪟️windows/🎥️scene/🦀️.rs:179 sends origin and normal as a capped World3d section; viewer equivalent is …/👁️viewer/🎭️modes/👁️view/🪟️windows/🎥️scene/🦀️.rs:86.

## Small high-impact gap

Both scene paths hard-code World3dTone::Neutral for the cap and do not forward section hatch or fill. Thus changing the cut fill or hatch can alter the SVG/raster shot but cannot alter the 3D scene cut cap. The smallest isolated improvement is to make the scene cap reflect the authored fill where the World3d contract can represent it, with explicit behavior for hatch if the contract cannot; otherwise label the scene as a neutral geometric preview. Verify any change on both editor and viewer and include a language-agnostic fixture with two visibly distinct fills, plus a browser comparison. This gap is established by the source wiring, not a measured browser regression.

## Existing test evidence

- …/✏️editor/🎮️commands/📷️shot/🧪️tests/🔬️unit/🦀️.rs:151 checks saved orthographic projection and line 282 exercises plane presets using JSON vectors.
- …/✏️editor/🎭️modes/✏️edit/🪟️windows/🎥️scene/🧪️tests/🔬️unit/🦀️.rs:62 asserts the default threePoint request and preserveCamera.
- 🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🗂️layers/🧪️tests/🟦️.test.ts:21 constructs a section request and line 37 iterates projections. These are source observations only; no test run was performed for this audit.

## World3d cap color follow-up

Arbitrary authored RGB is unsupported by the current World3d cap contract. The exact Rust payload is 🧰️framework/🔨️modules/🖱️ui/🎬️scene/📏️world3d-modelling/🎯️interaction-options/🦀️.rs:30: cap contains only a World3dTone enum, with deny_unknown_fields and closed FromValue fields at lines 72–83. The TypeScript shape and parser in …/📏️world3d-modelling/🟦️.ts:48,193–201 likewise accept only tone, so sending a color today is rejected rather than ignored. Section's fill is a string in the Shooting artifact and icon request; it cannot be encoded as any of the eight theme tokens without losing the authored value.

In the React host, 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🌍️scene-lanes/🟦️.ts:244 resolves a cap tone through surfacePaints. …/📏️modelling/🟦️.tsx:641–644 specifies neutral as a theme-responsive poché, 70% foreground mixed with panel in OKLab; other tones are their theme colors. Lines 677–735 construct a solid double-sided MeshBasicMaterial on a stencil-masked plane with a separate neutral outline; it is unlit and does not render hatch. Native host …/♾️infinite/🌍️world/🎛️host/🔄️sync-and-overlay/🦀️.rs:466,519 resolves cap tone through world3d_tone_rgba; …/🌉️bridge/🖌️overlays-and-gumball/🦀️.rs:85–98 maps neutral to foreground, so native and browser neutral are presently visually different (foreground versus browser poché mix). This is source evidence, not a visual comparison.

A coherent RGB implementation needs a schema/contract change for optional cap color with defined accepted color syntax and explicit precedence over tone; update Rust cap construction, validation and both serde and DSL codecs, the TS type and closed parser, plus shared contract vectors. Pass the section fill in both Shooting scene adapters and preserve neutral when absent. In React, resolve the explicit color before the tone in scene-lanes and retain the existing unlit cap material. In the native host, parse the same defined color syntax and use its RGBA before falling back to tone. Include cap serialization/parsing rejection and precedence vectors, editor and viewer payload tests, and distinct RGB pixel/render evidence in both hosts. Hatch remains a separate rendering feature: an RGB property alone does not make the 3D cap match patterned shot output. Choose and test the intended neutral appearance across both hosts as part of parity; do not claim RGB support solely from passing a CSS color into the browser.

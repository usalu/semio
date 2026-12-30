# World3d instance opacity

`WorldInstanceRecord.opacity` is normalized to [0,1] and multiplied by view shading and style opacity. Translucent instances stay individually drawable, retain their picking handlers and do not cast hard shadows. Inline authored materials are cloned only when needed and preserve source alpha. GLB neutral authored clones and selected/highlighted replacements multiply authored alpha; unauthored theme materials apply the instance multiplier once. Opaque defaults keep their prior batching/material path.

Production source pins under `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost`:

- `🔭️scene-schema/🟦️.ts`
- `🧱️instance-layers/🟦️.tsx`
- `🧱️instance-layers/🧊️instance-node/🟦️.tsx`
- `🎨️mesh-render/🟦️.tsx`
- `🎨️mesh-render/🌫️instance-opacity/🟦️.ts`
- `🧩️glb-surface/🟦️.tsx`

The shared neutral opacity fixture and Three.js material checks passed, as did a real GLTFLoader authored-alpha check across neutral, selected and highlighted styles, draw partition with 600 instances, scene-lane opacity update, and direct module loading. These do not establish pixel output. Native repo test-file requests for GLTF material, partition and the new Chromium `🧪️tests/🪟️surface-look/opacity-pixel.test.ts`, and a scoped typecheck, were queued while host capacity was negative. A focused Chromium run through the light tool registry passed the production GLB compositing and ray-picking test with six assertions. The complete material and partition files also passed directly with 27 tests and 55 assertions. Scoped typecheck and execution on the latest packaged app remain outstanding.

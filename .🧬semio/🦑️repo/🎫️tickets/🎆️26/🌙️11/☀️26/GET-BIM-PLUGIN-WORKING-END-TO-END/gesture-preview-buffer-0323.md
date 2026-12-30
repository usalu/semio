# 3D gesture preview geometry and materials

The BIM gesture overlay submits endpoints as the pointer moves. The shared renderer formerly created, uploaded, and disposed a new buffer on each changed segment. All segments now reuse a two-vertex buffer and apply the endpoint delta as an object scale. A diagonal, reversed horizontal segment, and coincident endpoints are recorded as language-neutral fixtures. Three.js independently transforms the submitted line's actual buffer vertices back to the expected world endpoints.

Box previews keep the shared unit box and edges as geometry properties. Removing the recursive disposal opt-out allows React Three Fiber to retire each owned material when its node unmounts. The installed reconciler disposes the owned object and its declared children. The shared geometry property is outside that child list.

Both regressions failed on the previous implementation in `20261228T032204527Z-98443-xh9a2v`. The updated box, gesture, section, and line-picking suite passed all 23 cases in `20261228T032303605Z-1638-619r8w` and repeated green with the existing line-width option retained in `20261228T032545684Z-7649-kasicj`. This offline suite verifies the draw geometry and resource ownership. The fresh browser run is pending the managed release.

Changed files

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎯️marquee-and-bridges/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧩️component/preview-box.test.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/📦️preview-box.json`

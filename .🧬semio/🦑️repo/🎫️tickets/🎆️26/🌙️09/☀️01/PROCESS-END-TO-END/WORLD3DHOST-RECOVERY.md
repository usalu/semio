# World3dHost recovery

The live World3dHost imports shot-frame and both surface-drag modules; the standard-view-chords test imports the fixture. The surface-drag module imports sliced-index, which was also absent. The sliced-index module has no imports. All five files were absent immediately before exclusive creation.

Authenticated fleet mesh read from g1-m01 supplied the bytes. g1-m02 and g1-server matched all five hashes; g1-m06, m10, m11, m14, m15, m17 and m20 matched the four initial files. The hook differed on m08/m21 and m16; the matching majority version was used.

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔲️shot-frame/🟦️.ts`: SHA-256 `34f3cf766f0f0ce1442c386fa546dea14f3c2d83907da71b50dee629a4c13262`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🌪️vortex-markers/🧲️surface-drag/🟦️.ts`: SHA-256 `8330e325008a709446958b01a2fe24d2897455b202aabcd60bb87c4722e51d68`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🌪️vortex-markers/🧲️surface-drag/🪝️use-surface-drag.tsx`: SHA-256 `7995fb90b9fd3dd51ad432aa5e84411a82107bc4e9b3a62bbca123f482a476f8`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧫️fixtures/⌨️standard-view-chords.json`: SHA-256 `a2fe257555a07775d06be791304aa26ef87edb86c9ba43fed98f0006282b38d0`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🌲️surface-raycast/🍰️sliced-index/🟦️.ts`: SHA-256 `b1abfdcc803075d728dff1ff52f5393c6510426767d90ac029d8c571f965b6e2`

After creation each local hash matched, all relative imports in the recovered files resolved, and the fixture parsed with 10 events and 4 chords. Heavy tests were deferred while the canonical release is queued.

Focused Bun fixture test: 10 passed, 0 failed, 30 assertions. Direct Bun import of sliced-index confirmed worldSurfaceIndexV1 and raycastWorldSurfaceIndexV1 exports. No browser build was run.

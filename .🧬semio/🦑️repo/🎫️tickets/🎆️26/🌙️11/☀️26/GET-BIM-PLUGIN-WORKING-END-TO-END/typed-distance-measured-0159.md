# Measured typed-door browser acceptance

The existing editing scenario now exports the authored native JSON after the initial model, each placement and the selected-door edit. It identifies openings by inventory difference, verifies the expected directed north wall, measures 0.5 m from each jamb to the corresponding host end using the actual door width, rechecks previous openings, and verifies the original selected door is 1 m from the south-wall start on the same host. Values are metres and the numerical tolerance is 1e-6 m. Existing count and pixel assertions remain.

The tool initializes `far=false, touched=false`; the first Tab focuses the first dimension and the second selects the opposite end (`🪟️opening/🦀️.rs:218–220,281–285`). The scenario now sends two Tabs. The exported `Opening` schema stores center offset, host, optional width and door type; `🪟️opening/🦀️.rs:146–148` defines jamb distances. The independent Three.js Vector2 oracle checks the neutral metre vectors. Fixture tests cover wrong distance, wrong end, width, host orientation, changed prior opening, edited offset, missing geometry and degenerate axis.

Red fixture run: `20261230T015727028Z-40095-9n1u27`. Green focused plus existing gap suite: `20261230T015911773Z-51780-24f1m9`, 24 tests and 130 assertions. No browser, build, product, stage, or Pages operation was performed. Real exported models and the input sequence still require candidate browser acceptance; this fixture does not establish a released runtime result.

Current SHA-256:
- `bim-acceptance-gaps.ts`: `76baadf5796adb9ca97c3f46a15ea6a7e09f8a337967628081436e93d8d1524c`
- `bim-typed-distance.ts`: `eb482eec7e7148ada66a72dd1b766c031ef66218b4a7ba2d73141c4622a0d09e`
- `bim-typed-distance.test.ts`: `18c9f17103716ca1fb78543f2a28ac7eab61ef86a3c58e95ea7d0e2d68db888b`
- `site/typed-distance-vectors.json`: `ff34305629d8cfd5d382a19f177d86a126a8d0e3b701b24aaebda28d3aa00cfd`

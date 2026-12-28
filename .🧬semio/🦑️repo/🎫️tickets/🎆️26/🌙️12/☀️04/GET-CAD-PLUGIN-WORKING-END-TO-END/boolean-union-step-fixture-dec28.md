# Boolean Union STEP fixture

The browser helper `production/boolean-union-fixture.mjs` exports `booleanUnionFixture` and async `booleanUnionStepPayloads()`. It makes two exact 2 m cubes at [0,0,0] and [1,1,1] and returns two Playwright-compatible named STEP buffers. The writer uses millimetres. The helper multiplies both dimensions and origins by 1000, labels each product and solid with the fixture's display label, and fixes the STEP header time for reproducible bytes. It writes through OpenCASCADE's in-memory filesystem and keeps no generated STEP files in the ticket.

The neutral JSON records the union bounds [0,0,0] to [3,3,3], a volume of 15 m³, a surface area of 42 m² and one solid. Its `union.seam` contains the six exact re-entrant unit segments in metres. They form one connected closed loop. A bounds-only preview cannot show this interior seam.

- Cached `brepjs-opencascade` 0.15.6, selected from `.cache/b/d/m/j/0c4e9f79b33ba9c79163/node_modules/brepjs-opencascade/src`, supplied the OpenCASCADE writer, STEP reader, bounds, mass properties and B-rep fuse. Node reopened both emitted payloads and checked their dimensions, then confirmed the one solid, 15 m³, 42 m² and all six seam segments among 30 distinct fused edges. Run `20261228T050653109Z-28114-72zpsl`.
- The independent Python oracle counted the occupied unit cells, exposed faces and lattice edges surrounded by exactly three occupied cells. It matched the fixture bounds, 15 cells, 42 exposed faces and a single closed loop of six re-entrant edges. Run `20261228T050638210Z-27356-mqy985`.
- Two separate WASM instances produced matching payload bytes. `union-cube-a.step` (Union Cube A) is 15,491 bytes, SHA-256 `0b398acca3f31e0756e663335697d1808fa9042cf93ba34aa5a6490fcc9cb319`. `union-cube-b.step` (Union Cube B) is 15,695 bytes, SHA-256 `15e45c15c07d716719ea4d9b2047c06f8d82ae7d6a5a82c6bbf4384a79698b24`. The cached WASM digest is `9a9a0264bf9ad998ff8f31f2b69cdb78a83c215568d9dd2d9626f6a426455c6b`. Run `20261228T050707920Z-28989-g9fw73`.

Reproduce from the repository root.

```sh
ticket='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END'
repo tools exec --light node -- "$ticket/production/boolean-union-fixture.mjs"
repo tools exec --light python -- "$ticket/production/boolean-union-oracle.py"
```

Browser interaction and rendered preview validation are still separate release gates. This work used the local dependency cache and did not install packages or access Pages.

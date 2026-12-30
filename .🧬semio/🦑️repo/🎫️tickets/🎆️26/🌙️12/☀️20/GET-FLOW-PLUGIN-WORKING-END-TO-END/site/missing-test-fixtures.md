# Missing test fixture inventory

Read-only source inspection 20261228T103810325Z-19544-0aya24 and 20261228T103822886Z-19906-phv1n6 confirmed the following missing relative imports in the live tree:

- Board2dHost/🧪️tests/🤏️pinch-gesture/🟦️.tsx imports ../🧫️fixtures/window-utility.json, consumed as an array of surface, scene, writes, expected and cycle cases.
- TiledMapHost/🧪️tests/🖊️editing/🟦️.tsx imports ../🧫️fixtures/window-utility.json, consumed as an object with choices, path, point and sibling, and ../🧫️fixtures/window-menu.json, consumed with window, opening, next, obsolete and current.
- plugin/📇️registry/🎮️playground/🧭️session/🌐️static-site/🧪️tests/producer.test.ts imports ./selection.json, whose test needs components, variant, playground and expected for a SQLite closure oracle.

Renderer-wide 🧪️tests/📂️context-menus-and-drops/window-menu.json exists but contains windows and cases rather than the TiledMap shape and is not a valid redirect. A bounded JSON shape scan (20261228T103835282Z-20365-ri13p7) found no matching replacement for the missing fixtures. Same-named selection files found elsewhere concern unrelated domains. No canonical moved owner has been established; tests were not run and no production or fixture file was changed.

## Producer fixture restoration assessment

The producer test fixes root alpha and uses SQLite to calculate the closure, but does not state the intended graph edges, additional component identities, variant, playground app or expected identities. The managed local snapshot roots inspected at 20261228T104045571Z-24921-4d49le contain no copy of this exact fixture. The test and source alone therefore do not recover all intended fixture values. The fixture was not invented, the test was not altered, and the focused test remains blocked at its missing JSON import.

## Peer recovery

Enrolled g1-m21 read returned all four fixtures and their consumers. Board pinch and static-site producer consumers matched local SHA-256, so their exact fixtures were restored with exclusive creation and verified SHA-256 bcbf971d9a9e654ced266e57376c1d5da92fad541a257e0149639643960ed617 and 1abda96b5a8dc247dcd5dce062dd14dd3f3222dd79af9dab51488ffc267d7485. TiledMap editing consumer differed, so both corresponding fixtures were left untouched. Recovery run 20261228T104729118Z-37711-pglrlz.

The producer Bun suite imported successfully but failed 5 of 6 tests in 20261228T104748213Z-38215-55ojs3; several report Finite component checkout provenance required. This is separate from the missing fixture. No test or production code was changed.

## Producer test updated for current authority

The failing producer fixture described an earlier pinned-lane API and an extracted selection helper that no longer exist. The live producer requires a live release Original, performs selection inline and calls `assertComponentCheckoutProvenanceV1` for every held model. The test now invokes that actual producer using the restored language-neutral selection fixture, compares its closure with SQLite, verifies both models remain held and that each source list, digest, signal and live scope is passed to the provenance port through staging and publication, and checks changed-model, provenance-refusal, foreign-snapshot and unknown-variant failures. The port is deliberately mocked, so this test is not a filesystem provenance test; production validation was not altered. Initial reproduction failed 5/6 in 20261228T115311647Z-94351-ljz1qk. The updated focused suite passed 5/5 with 94 assertions in 20261228T115426307Z-98356-89gpnj. No Vite release or Rust build ran.

# IFC4.3 PnIndex texture decoder overlay

The ticket-only `ifc-texture-pn-overlay.ts` supplies a virtual replacement for `indexed-uv.ts`. For each authored CoordIndex corner it validates the original index, maps positions through a present PnIndex exactly once, and checks the corresponding unremapped normal index when normals exist. Every PnIndex entry is validated, including unused entries. TexCoordIndex remains in authored triangle-corner order. PnIndex counts against the value grant and its validation checkpoints are cancellable. The ordinary source and release overlays are untouched.

The neutral asymmetric, positive-handed two-triangle case and its schema are `ifc-texture-pn.json` and `ifc-texture-pn.schema.json`. The integrity-pinned WebIFC 0.0.81 raw entity reader independently verified the authored point, normal, PnIndex, CoordIndex, texture vertices, and TexCoordIndex association. The native geometry extraction independently supplied the same published position and normal indices. This is a raw IFC domain comparison, not a claim that WebIFC renders textured output.

Focused light test `20261231T192222992Z-4564-z3eugl`: 4 passed, 41 assertions. It checks JSON Schema with Ajv, decoder and composition results, native mesh association, WebIFC integrity and domain associations, malformed PnIndex, geometry and texture index cardinality and references, original grant, cancellation, the published preview mesh index mismatch guard, and refusal of .POSITIVE. style. No reflected-transform authority is added. No browser or release build was run. The overlay exports the virtual source path and source string for later integration; it is not included in an existing release or preview overlay.


## R371 browser acceptance preparation

`ifc-texture-pn-fixture.ts` factors the authored fixture for both type and placed entrypoints. `ifc-texture-pn-browser.test.ts` checks six independently calculated interior pixel colors across both triangles, exact downloaded IFC bytes for both routes, refusal of an out-of-range texture index, its unchanged export, and exact export after reopening the valid input. The six colors are independently verified using barycentric interpolation in the light native test. The focused browser child has since passed; see the receipt below.

After the managed sweep, from the repository root, run:

```sh
IFC_POC_TEST_DIR='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE/🗑️generated/r371-auth' IFC_POC_TEST_MANIFEST=374c2015d5d1a5c1c35736c671dac8d7de62dffb64b6e93453e769f039fc6671 repo tools exec --light bun -- test './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE/ifc-texture-pn-browser.test.ts'
```

After factoring, light native proof `20261231T192504888Z-34393-s7he8y`: five tests passed, including the independent pixel calculations.

R371 composes the virtual decoder with the exact R370 signed-repeat application. Its assembly checks the original indexed decoder SHA-256 `6b957ae487ac1290820e9196de4cc314bd12aa984762b03809db3bbd42f025cb`. Two independent normal builds `20261231T192325961Z-15051-msd8qi` and `20261231T192325961Z-15050-vgsg0g` matched. The initial authenticated candidate `20261231T192333697Z-16897-pm92p5` contains 10 assets and 7,014,240 bytes, pin `374c2015d5d1a5c1c35736c671dac8d7de62dffb64b6e93453e769f039fc6671`. Its source and assets remain ticket-local.


## Graph mutation audit

The admitted graph's public `lookup` returns mutable entities and aggregate arrays. A progress callback changing a PnIndex member after its validation caused the former overlay to substitute a direct index and publish incorrect positions. The adversarial test reproduced this (red run `20261231T192601411Z-44600-5rmfoi`).

The overlay now captures each validated PnIndex as a private numeric mapping and uses that mapping after subsequent checkpoints. A mutation after capture cannot change published positions; a malformed mutation before its entry is validated is refused. Focused proof `20261231T192646677Z-53592-o4y2o4`: seven tests passed, including both mutation cases. This addresses PnIndex mapping specifically; it does not assert that every other captured graph field is deeply immutable. The earlier R371 package was built before this overlay change and must be rebuilt and repinned before browser acceptance.

A progress callback could mutate an admitted graph’s PnIndex after validation. The adversarial test reproduced a wrong direct-index fallback, then verified the fix: the decoder now captures validated numeric entries before reading triangle corners. Late graph mutation cannot change the captured mapping. Mutation before entry validation is refused. Seven focused tests passed in `20261231T192646677Z-53592-o4y2o4`.

This fix supersedes the initial build above. Independent R371b builds `20261231T192714707Z-58901-xbgmp2` and `20261231T192714704Z-58900-ilarz9` reproduced 10 assets, 7,014,249 bytes, at `d6244cfcf64412902859872414c5585f2a51511d50d39fde3ef907c3755b5df7` (`20261231T192722933Z-60510-12cuxd`). Managed Chromium probe `20261231T192749548Z-65821-us9lsa` has completed; its indexed child passed and its independent mixed-wrap child failed, as detailed below. No staged build changed.


## R369/R371b browser readiness review

The installed `r369-auth/app.js` contains the absent-PnIndex refusal; `r371b-auth/app.js` instead contains the validated PnIndex path. Both retain the authored-corner/mesh guard. These are static bundle observations, not browser execution.

The queued R371 probe uses the prototype's bounds midpoint (2,1.5), radius 2, initial yaw 0.7 and pitch 0.5. Its fitted AABB projection uses horizontal extent `2(cos(.7)+.75 sin(.7))` and vertical extent `2 sin(.5)(sin(.7)+.75 cos(.7))`; placed model uses the initial camera, matching the prior probes. Each of the six samples has barycentric weights 0.7/0.15/0.15, safely inside a triangle, and the least UV distance from a 0.5 pixel boundary is 0.0775. The canvas screenshot waits for the texture status, which is set after the texture map is prepared; screenshot forces paint. The invalid UV case waits for the type preview status, asserts absence of the pixel texture claim, and compares exported bytes before reopening the original. This remains a pre-execution analysis; camera assumptions and status sequencing require the queued Chromium run.

A separate `ifc-texture-pn-r369-fallback.test.ts` prepares a prior-release comparison: an absent-Pn texture displays, a Pn texture reports refusal, and both export byte-for-byte unchanged. It has not been run, and requires the R369 directory and its manifest pin in the usual environment variables.

`ifc-texture-pn-duplicates.test.ts` tests two raw PnIndex entries mapping to one source point while addressing distinct normal rows. The geometry indices, normal indices, UV corners and their associations agree with integrity-pinned WebIFC; light run `20261231T193316174Z-27459-nh6pes` passed (11 assertions). No duplicate-target defect was found. The specimen and this test have positive-handed placement; generic reflected or one-sided texture authority is not claimed.


## Focused browser receipt

In managed serial receipt `20261231T192749548Z-65821-us9lsa`, `ifc-texture-pn-browser.test.ts` passed against authenticated R371b (1 test, 8 assertions), including both type and placed entrypoints and native exact exports. The same parent receipt exited 1: a separate mixed-wrap canvas experiment failed at a clip seam (alpha 192 rather than 255). This is a focused R371b child pass, not a successful combined receipt or full release qualification.

# R357q registered column regression footprint

Read-only review of the 393 filenames in ifc-browser-suite.json, the two Qto regression overlays and relevant fixture helpers. No tests, builds, browser runs or production edits.

## Unadapted historical edit oracle

ifc4-depth-proof.test.ts is registered and is not one of the ten files rewritten by ifc-column-qto-regression-overlay.ts and ifc-r336-qto-regression-overlay.ts. It imports ifc4-depth-proof.ts, whose editFixture directly replaces only #509 Depth 3. → 4. in the full original Psets model. The test asserts every other WebIFC record is unchanged and checks only geometric volume/height. The actual full Psets #512 has #1043 → #1042 Qto_ColumnBaseQuantities, with #1038 Length 3., #1040 GrossVolume 0.27 and #1041 NetVolume 0.27, plus #897 inherited type and #1201/#1205 property relationships. Its one-token result leaves those quantities stale.

This test is a static fixture/geometry oracle, not a call to the production owner or worker: it need not fail the R357q suite, but its name and assertion must not be used as evidence that the full-source depth edit is safe. Keep it explicitly scoped as historical geometry-only math, or adapt its expected fixture and independent checks to the authorized quantity-aware transaction, alongside a negative test that the original unsupported relationship combination remains read-only. No current implementation should be widened merely to satisfy it.

## Other actual depth expectations checked

ifc4-inch-column.test.ts, ifc4-inch-column-browser.test.ts, ifc4-column-decimal.test.ts, ifc4-column-decimal-browser.test.ts and ifc4-preview-length-browser.test.ts use inchColumnFixture(), not full original Psets. That helper follows forward references from roots 880, 881, 882 and 890 after reducing containment to #512. An independent bounded traversal of the actual rows and changes retained 35 records and found zero IFCQUANTITY/IFCELEMENTQUANTITY and zero IFCRELDEFINESBY records. Their single-depth-token expected output is therefore a deliberately no-Qto fixture and should not be mechanically converted to a four-field Qto expectation. The inch unit and derived SI cases in preview-length are still useful for the simple-column gating path.

The ten overlay-adapted files are nine guarded entries in ifc-column-qto-regression-overlay.ts plus ifc-r336-browser.test.ts in ifc-r336-qto-regression-overlay.ts. The latter preserves the unsupported full custom property case as read-only. The ordinary original() and millimetrePsets() helpers remain shared test inputs; their use alone is not proof of an actual depth edit.

Other suite files that open full Psets and mention #512 include ifc4-length/area/volume/angle-browser.test.ts: they edit explicitly selected property values and assert property-only exports, not column extrusion depth; ifc-edition-response-browser.test.ts exercises ordinary text-edit worker-reply recovery. They should not be rewritten as quantity depth transactions based solely on product ID. Type-label tests target type properties. No additional unadapted production depth command was identified by this bounded pass over the suite files, but dynamically imported helpers and generated runtime paths not named in those sources are outside this conclusion.

A future full regression execution remains necessary to find behavioural changes outside this static footprint; this audit makes no pass claim.

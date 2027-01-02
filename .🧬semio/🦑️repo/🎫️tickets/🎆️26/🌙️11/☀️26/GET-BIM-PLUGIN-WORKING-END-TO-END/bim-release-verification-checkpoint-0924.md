# BIM release verification checkpoint

## IFC import

The [current 102-path release review](🗑️generated/bim-release-review-r09-column-c072277ebc81-5696d0f186e5.json) has SHA-256 `8e9f118dcff17f334d2d01347ce23162ec621322fade87192f9cb304eac1be27`. It includes the [column placement correction](bim-ifc-column-frame-stage-0913.md) and [ordinary typed-column profile correction](bim-ifc-column-type-profile-stage-0922.md) over the approved r09 review. The body determines each untagged occurrence’s geometry. An un-authored placeholder can acquire its valid profile. A conflicting real profile receives a separate or matching existing type without altering another occurrence’s geometry. Direct swept bodies with rotated and translated product, solid and profile frames now have a candidate patch, including downward vertical extrusion. Mapped column bodies, inclined frames and profile holes still need separate support.

The [fixture and mounted acceptance](bim-ifc-column-placement.md) exercise three representable solids and one inclined solid that the repaired importer should skip. The fixture SHA-256 is `7568e3a59d69161cd335261d1ebae3ebb00082ff51ace13d5f56c6a2042203ee`. The [IfcOpenShell oracle](bim-ifc-placement-geometry-oracle.py) validated the IFC4 schema, type association, and mesh bounds for all four source column solids and the strict cut intersections of all 70 Section solids in run `20270101T092156796Z-19467-ot8fmo`. Both browser scenarios require the exact sealed candidate and use the [same scoped proof runner](bim-scoped-candidate-proof.ts). Their English and German mounted results remain pending.

The [native fixture generator](bim-ifc-column-native-fixture.ts) produced an isolated test from the exact final staged geometry function and the pinned Rust frame implementation. Governed compiler run `20270101T092317487Z-20990-ghna7v` was queued for machine capacity at this checkpoint. The full import implementation still requires compilation and mounted verification.

## Pane close

The [263-path disabled source review](🗑️generated/bim-pane-disabled-boundary-source-close-release-guard-successor/review.json) has SHA-256 `b6ead7bf359d193b59fa90460f337ec373a0ea2777e1dd948edb8d9d792accf9`. Run `20270101T092105634Z-18007-2r6ki6` verified every preimage against the provisional 1739 tree and every staged output hash. The exact pending-close roster now drives the control drain tests with real receipt accounting. The [release guard](bim-pane-close-roster.md) blocks the ordinary completion API from reopening a close-owned fence before or after proof claim, including failed control. Production gates remain disabled. The native terminal and the complete producer census still need a connected proof.

The final focused run `20270101T092419549Z-22190-8mscw4` passed **169 tests and 2,678 assertions** across 47 files. These include source syntax, model, fixture, DOM and Worker receipt tests. The IFC geometry oracle ran separately.

## Delivery

The approved r09 job advanced to **workspace 8 of 254** after the WFC bridge lock finished successfully. The new WFC 2D lock and JCO declaration generation are waiting for native capacity. The current [capacity audit](bim-r09-capacity-audit-0921.md) found no safe reclaim or restart that would advance the jobs. The approved r09 release selection remains pinned to `66996cce4c4ac6e325b255363c6b0c96d63738a796b3a6b36ec3490676f5a87a`. The verified build and installation in the [GitHub Pages checkout](/Users/ueli/Documents/bim.semio-tech.com) are pending. Its last full verification read all 2,701 files in run `20270101T082005470Z-85562-0ju08b`.

[Earlier custody and staging evidence](bim-ifc-placement-and-pane-release-0918.md)

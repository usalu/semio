# Open space profile diagnostic

The existing IFC4.3 geometry owner refuses two original `Building-Architecture.ifc` spaces with the generic `geometry.unsupported-product` error whose raw English payload includes `geometry.profile-closure`. The ticket-only `ifc-open-space-overlay.ts` preserves that error and adds a localized explanation only when the actual product is IFCSPACE and the original `IfcStepError` code is exactly `geometry.profile-closure`. The existing profile polyline extractor has only one source of that error: its first and last 2D coordinates differ. The new warning neither creates a body nor reports gap dimensions or units. A generic product may have several items, so the wording says this geometry cannot be previewed, not that every representation of the product is absent.

The independent original source and WebIFC 0.0.81 evidence, including ownership and points of #85 and #135, is in `ifc-cert-preview-gap-followup.md` and `ifc-cert-open-profile-webifc.ts` (`20261230T051908120Z-20423-airh7j`). The language-neutral `ifc-open-space-cases.json` lists the exact original hash and explicitly synthetic closure edits used only as negative controls.

`ifc-open-space-owner.test.ts` exercises both actual open profiles, preserves original generic errors and snapshots, verifies the synthetic explicitly closed versions yield bodies without the new warning, and applies the same unclosed profile to a synthetic non-space to verify the narrow product guard: three tests, 17 assertions (`20261230T052247676Z-31436-s427ws`). Original baseline red is `20261230T052101589Z-26037-l6qnio`. The full R318 virtual package passed strict (`20261230T052201991Z-29368-6ui6pv`) and exact Chromium English/German disclosure plus unchanged export (`20261230T052229561Z-30688-9d4r4t`). The browser case accepts IFC_POC_TEST_DIR for a separately authenticated combined package.

The ticket-only transform is SHA-256 `1aab187a4e15d35c6bded4d7599b70bc48eb49119ad9ee2b93751dda45cd54be`. Its functions enforce exact R318 preimages:

| Relative production path | Before SHA-256 | After SHA-256 |
| --- | --- | --- |
| `🚪️io/geometry.ts` | `e48b611caac16c7d75939b35837afcefbb228dbf10836943b81fe5236e10a622` | `19f1f3e36b6397ae5d961b9c0518e6f08bb4dbda42410cd887663a8ee16a8965` |
| `🧪️prototype/app.ts` | `facf02148e400fe635976210fb2386554943b547a63d3f8515c4851cc5583664` | `8b9d0405733d0fd2e9fe4cdf374b21bfd1972241481d652b2d0bfbdabe31cb08` |

`ifc-open-space-build.ts` composes over the frozen R317 and R318 virtual maps and is evidence, not an installed release. Retest exact package and source guards after sequencing. Ordinary files and the registered suite remain untouched.

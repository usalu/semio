# Standalone IFC Pages R202

Staged and independently byte-verified on December 29 at 15:46 UTC. The checkout contains eight files totaling 6,488,889 bytes, inventory `8fe2d0c24bdd5ea965a6e250540fc6491ed16c559735b3b45662e9953dc7fb80`. Commit and push remain with the checkout owner.

The IFC4.3 inspector edits electric current, voltage, frequency, power, pressure and thermodynamic temperature as native typed measures. It displays the explicit or project unit without converting the input, including mA, V, Hz, kW, kPa and °C. Both the inspector and retained-source export use the same real-measure registry.

- The exact R201 browser left the fixture's scalar selector empty (`20261229T154603696Z-74271-71rqdq`). Exact R202 showed all six measures, accepted German decimal input, kept each unit and downloaded the original source with precisely six replacement values (one check, 13 assertions, `20261229T154603687Z-74270-od3vui`).
- WebIFC independently verified all six IFC scalar type codes and numbers. The neutral MEP, ratio, angle and source regression passed 12 checks and 129 assertions (`20261229T154542005Z-73063-li8gbb`). Exact packaged IFC4 and IFC2X3 Worker checks passed 56 assertions (`20261229T154632630Z-75698-rfeink`, SHA-256 `aff88f35f7d1c00485bffaa0ac4c43b882935b256d9b89a223faad0176b82b68`).
- Ordinary builds `20261229T154532386Z-72692-8mq6vi` and `20261229T154532386Z-72695-gpwfxy`; strict TypeScript `20261229T154532386Z-72693-0i4uar`; authentication `20261229T154603687Z-74272-rzq76x`; Pages stage `20261229T154632643Z-75697-lkwyko`; independent installed comparison `20261229T154633136Z-75718-11k194`.

Derived flow unit display is verified in [R203](ifc-r203-release.md). The managed native component and authenticated shared IFC editing remain open.

Exact R202 passed 98 managed Chromium checks and 906 assertions across 81 files, batch `20261229T154810179Z-79678-qpo53r`, independently verified by `20261229T155609353Z-1004-rhon5u` against case fingerprint `5a35b3034ae4cac63905bdf86c7f710a56259ae9c1d0ce3d9b6bb5d670611694`.

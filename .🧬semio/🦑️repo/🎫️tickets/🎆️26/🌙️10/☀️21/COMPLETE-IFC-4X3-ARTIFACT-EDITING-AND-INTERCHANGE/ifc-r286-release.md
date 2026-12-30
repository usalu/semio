# R286 straight sectioned-solid previews and exact thermal inspection

The placed IFC4.3 Body preview now renders a constant closed cross-section along a native straight horizontal two-point directrix. Station, profile, placement and unit checks precede capped mesh publication. Chromium and Firefox highlighted the synthetic native body and downloaded its original IFC bytes. Three.js independently verified its 48 m³ volume and bounds. WebIFC confirmed the modeled station/profile relationships in the straight source and in the original curved example, which retains its scoped gradient-curve diagnostic and byte-exact download.

The IFC4 inspector now displays the retained energy model's original thermal-transmittance value `0.169031793` with an unresolved project unit, in English and German. The shared template example remains inspectable. Both cases retain read-only controls and byte-exact native IFC export.

| Evidence | Managed run |
| --- | --- |
| Ordinary section topology, placement, units and refusal cases, 8 tests and 35 assertions | `20261230T005747398Z-11700-andg38` |
| Exact Chromium straight preview, curved refusal, worker and Pages recovery, 5 cases and 19 assertions | `20261230T005039764Z-90621-u8ysx1` |
| Exact Chromium thermal disclosure and byte preservation, 2 cases and 13 assertions | `20261230T005128177Z-93098-wnj4ih` |
| Stock Firefox 162.0.1 straight body and exact native bytes | `20261230T005228914Z-96443-dfxvj7` |
| Stock Firefox 162.0.1 German thermal disclosure and exact native bytes | `20261230T005128922Z-93150-r1ohk5` |
| Independent WebIFC verifies the straight and curved example identities | `20261230T005307303Z-98332-payluf` |
| Ordinary strict TypeScript and independent package match | `20261230T005747396Z-11698-ay72ws`, `20261230T005841335Z-13738-nysis1` |
| Pages stage and independent comparison | `20261230T005845443Z-13873-f9q9ks`, `20261230T005849359Z-14030-5h37qq` |

The R286 inventory is `97dcbf49fee7d221ef5d8d485ac29c0e6ac7f0a6b91152ea5b23cadaf0ac95e4`, nine files and 6,603,128 bytes. The local Pages checkout is verified for the user's commit and push. The exact full sweep passed 298 Chromium cases and 2,974 assertions across 224 files in `20261230T005747393Z-11699-xjksae`, independently verified in `20261230T010603042Z-35467-yxn32o`.

[Straight sectioned-solid scope and source authorities](ifc-straight-sectioned-solid-evidence.md) · [Thermal inspection](ifc4-thermal-inspection.md) · [Full preceding Chromium suite](ifc-r285-release.md)

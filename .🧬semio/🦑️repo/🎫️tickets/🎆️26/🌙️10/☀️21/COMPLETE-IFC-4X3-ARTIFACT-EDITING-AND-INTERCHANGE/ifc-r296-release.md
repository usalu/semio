# R296 native station editing on certified IFC4.3 gradient sections

The Geometry panel now supports private two-station curved sections when the native gradient preview supplies a certified distance domain. The source ownership proof rejects shared representation, station placement or distance owners. It requires the same authored basis curve, default station axes and unoffset stations. The form validates the native length interval and limits the span for the represented bend before publishing a history event. The geometry is rebuilt and checked during the same event transaction.

The original official buildingSMART gradient section occurrence #107 owns section #116 and distance expressions #118 and #120. The raw fixture contains 3D gradient segment lengths of 450.000218741065 m, 100.00001881 m and 400.000039506171 m. Their sum is 950.000277057236 m. The projected horizontal curve length is 950 m and the stage uses the authored 3D gradient distance domain. The exact edit replaces 300 and 600 with 325 and 575. The original source SHA-256 is `89a424cc27f58130d40642b369b93a9b5fb04df2804f1f52ec3fac457f34c025`. The two-token output SHA-256 is `1d0872c34530b3abb63839c914abe6aa75c789d745fe8081e1f242f598d98e00`.

The exact nine-asset candidate inventory is `0e1fedf8cd6b61bfaeab8035a6853352c040a39e448d42797198348da8596b73` (6,645,032 bytes). The guarded transaction covers three ordinary files under `c6f892b753389d3ebe90569b1cd3368afaacd2b65df500f56be6dd9dc85e21ed`.

| Evidence | Managed run |
| --- | --- |
| Positive unit and guard cases, with straight station reuse, 5 tests and 53 assertions | `20261230T021950568Z-84032-fbe3ti` |
| Exact combined Chromium, 15 cases and 70 assertions | `20261230T022025909Z-85857-foq6pz` |
| Independent WebIFC 0.0.81 decoded the actual Chromium native download as 325 and 575 m | `20261230T022025909Z-85857-foq6pz` |
| Stock Firefox 162.0.1 exact native edit, export, Undo and Redo | `20261230T022025911Z-85859-ew0hgn` |
| German mobile inspector keyboard focus and axe at 390 px | `20261230T022118782Z-88692-p2qip7` |
| Strict owner, two-build authentication and installer dry run | `20261230T021950591Z-84031-iatgzp`, `20261230T022012761Z-85125-0ppj07`, `20261230T022012755Z-85126-hrinu0` |

[Official gradient geometry and authoring convention](ifc-official-section-gradient-evidence.md) · [Earlier straight-station source evidence](ifc-r294-release.md)

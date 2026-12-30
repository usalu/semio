# R294 private IFC4.3 section station authoring

The Geometry inspector exposes two editable stations for a private straight horizontal sectional solid on a local two-point polyline. It shows the native project length unit and validates the ordered station range against the represented directrix. A single history transaction owns the two existing typed IFC length values. The user can review the new canvas preview, undo, redo, switch the editor language and return to a pending draft. Shared, mapped and unsupported station sources remain read-only.

The source-based export replaced only the two targeted distance literals in the 26-record fixture. It retained the lexical source around both tokens, including BOM, CRLF, unrelated real precision and comments. Independent WebIFC 0.0.81 reopened the actual download, measured the original section width and confirmed the expected 80 m³ volume. The original fixture digest is `9a1c3385bea4f85cb005a2b6857429f73427153a564222ea022e12ecc8944097` and the edited digest is `e0f5c46bdaea3a9bac5767370a7bc2c84e8c78b97120fa51cb9a934aafa46edd`.

Two separately built candidate packages and the ordinary source build reproduced the nine Pages assets, 6,635,124 bytes. The Pages checkout holds inventory SHA-256 `53ea7c672ae68e222af4b0dc74347cd2c39b8b58c5a41af376eddf91e0deaab3`. The user retains commit and push.

| Evidence | Managed run |
| --- | --- |
| Source guard, four paths | `d07104dd3d0ebd5539cfce0f11f7edcde10e8306ada240530ed61d4f6e823afe` |
| Exact Chromium candidate, 11 journeys and 38 assertions | `20261230T020228234Z-30585-si4nqc` |
| Stock Firefox 162.0.1 exact edit, language switch with a draft, Undo and Redo | `20261230T020246412Z-31377-twr0er` |
| Ordinary source unit, sharing and lexical cases, 5 cases and 40 assertions | `20261230T020534220Z-39042-86jac8` |
| Independent WebIFC and guarded source review | `20261230T015020541Z-94906-5w1ggy`, `20261230T020428944Z-36137-tw3vnk` |
| Independent byte authentication and ordinary source closure | `20261230T020210040Z-29636-b4jm1c`, `20261230T020512848Z-38107-od6jg8` |
| Pages stage and separate byte audit | `20261230T020534218Z-39044-oww40c`, `20261230T020557789Z-40095-djmib2` |
| Full regression, 327 cases and 3,134 assertions across 236 files | `20261230T020601551Z-40269-btjjec`, `20261230T021456728Z-68182-bcrp2a` |

[Station UI evidence](ifc-section-station-ui-audit.md) · [Independent source and package review](ifc-r294-independent-station-audit.md)

# IFC4 signed length candidate (ticket-only)

The authentic fixture and independent ownership, project-unit and population evidence are recorded in [the discovery report](ifc4-positive-length-discovery.md). Original #512 → #1201 → #1200 → #1197 is an exclusive occurrence property, authored as IFCLENGTHMEASURE(3.) with Unit $, project #192 and SI metre #8. IFC4 defines IfcLengthMeasure as REAL, without a positivity constraint. No authentic IfcPositiveLengthMeasure was found in the 41 distinct retained IFC4 models.

The guarded virtual candidate in [ifc4-length-release.ts](ifc4-length-release.ts) exports lengthReleaseUpdates(), based on the R277 owner baseline. Its 12 exact absolute paths and before/after hashes are in [the release plan](ifc4-length-release-plan.json), SHA-256 47f49cc56e863351e6fe7edb65a51bd14f12c434267221c853758b4b34c43317. Both absent new files are guarded. No normal source has been modified. The candidate builds from the checked base and verifies each postimage; receipt 20261230T000315681Z-65690-azruit. The plan is review material, not an installed release.

The feature joins a private occurrence graph proof to the original exact source token, captures the unique project and SI length unit and validates them again when applying history events. It retains the native unit magnitude and supports signed exact REAL decimals, signed zero, finite binary64 projection and bounded input; unsupported nonzero underflow is refused. It does not convert values. Explicit units, shared ownership, multiple projects, duplicate or unsupported units, snapshot-only openings and stale authority are refused. Conversion-based project units remain unsupported by this candidate. The scanner and unit proof are cooperative and revision-fenced.

Tests and receipts:

- Language-neutral JSON vectors, Ajv and Decimal.js: 20261229T235931012Z-60513-zyvlor. Real owner signed history, same-binary64 distinct decimals, signed zero and ownership/unit refusals: 20261230T000052916Z-62055-3nnujm. The latter also changes the original fixture synthetically to a millimetre project and proves −2.5 stays −2.5, with exact Undo.
- Strict application and worker compilation: 20261229T235949354Z-60916-9g4m9a. Compiled isolated eight-file candidate: 20261229T235957855Z-61045-0anovf.
- Chromium real original file: English signed edit, exact download/Undo/Redo/fresh draft replay; German signed entry and shared/explicit-unit refusals: 20261230T000158405Z-63456-70o82m, two tests and 15 assertions. Numeric draft lexical input and partial/oversized rejection: 20261230T000133746Z-62922-0pbchp.
- Independent WebIFC 0.0.81 reads the actual browser download: 1,218 records, all records except #1197 equal, IFCLENGTHMEASURE 3 → −2.5; export SHA-256 1f29cf72ebd59473bec5062f7653f20393adba175f17b1b152416c77d9eb1b18, receipt 20261230T000133746Z-62921-p63q7a.

Open review items: stock Firefox has not been run on this candidate; current repository capacity sample has negative headroom and two waiting requests. A final release needs the normal exact composed package, broader regressions and Firefox run. No claim is made for IFC2x3 length editing, explicit per-property units, conversion-based units, or native multi-user publication.

A separate [Firefox BiDi hook](ifc-firefox-ifc4-length-edit.mjs) checks the real fixture, localized signed edit, unit label and exact history; its module import passed 20261230T000404025Z-66868-whuhdz. It has not been attached to the shared runner or executed in Firefox.

R281 authenticated stock Firefox 162.0.1 passed German −2,50, project unit disclosure and byte-exact edit/Undo/Redo using [the ticket-only driver](ifc-firefox-ifc4-length-run.ts). Manifest SHA-256 3dce7012c69af4f08ec87bb675f66c909a44b7bcb7a74af9b70006e07330948e; IFC download SHA-256 1f29cf72ebd59473bec5062f7653f20393adba175f17b1b152416c77d9eb1b18; receipt 20261230T000458267Z-68276-6q94hw. The earlier unrun-Firefox note above described the prior state.

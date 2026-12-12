# Browser compiler cancellation gate

The real Cargo provenance v1 encoder writes an explicit `cancelled` boolean independently of status. Browser source-provenance checks previously accepted status zero without checking cancellation. The acceptance runner and publication verifier now require `cancelled: false`; successor receipt selection also excludes cancelled or malformed records. The q(e) stage source gate and handoff inherit the same provenance check. This does not claim that a real status-zero cancelled receipt was produced; it closes an unvalidated receipt state.

The focused regression first showed acceptance of a synthetic status-zero cancelled record in `20261211T021618284Z-71201-p1giwj`. Stage, successor, acceptance and cold-handoff suites passed 33 tests and 117 expectations in `20261211T021642943Z-71548-fsezkc`, including refusal of cancelled and missing cancellation values. The actual preserved 5f47 compiler receipt remains accepted for its known source input and records status 0/cancelled false (`20261211T021652920Z-71725-xlvvro`). It remains a historical product, not a corrected candidate. No build, publisher or browser was started.

There remains no established supported stage-overlay-to-workspace-origin source-cut converter. The normal browser component producer requires an issued Original and prepared cut; a raw ticket subprocess or serialized proof cannot replace those capabilities. The existing pre-spawn gate remains a ticket-owned prerequisite, not a producer entry.

## SHA-256

- `bim-acceptance-runner.mjs`: `468fcf4c1dea8490892b43546bc4bd3005135be0d1c40f803f5f4cc531874116`
- `verify-bim-publication.ts`: `c9ed2492ce77932d0b7e2b894f7f09d9e5cf93e30f3dd3aed87302c9a33de90f`
- `bim-successor-publication.mjs`: `90a92f323ad9f5916f7bba72c7628bf927fda0f6f8956918e9517d0cd470254c`
- `bim-acceptance-runner.test.mjs`: `928a6a8608ba13ef8056acae3ad22ea1743b95d07688f131e580f8984f909109`
- `bim-successor-publication.test.mjs`: `a1deb5f1d9230edb504d19d5e91755e266af8a1bb0f59321e345bb939f38043d`
- `bim-cold-handoff.test.mjs`: `25ebe23d19bd2cbdba30fc6186bd89cc3af222f9d8f224d83d3423fe6c8eb91e`

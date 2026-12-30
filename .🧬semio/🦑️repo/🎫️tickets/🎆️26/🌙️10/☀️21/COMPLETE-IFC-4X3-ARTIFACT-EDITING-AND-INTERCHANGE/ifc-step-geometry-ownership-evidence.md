# Private IFC4.3 STEP import and mesh admission

Raw IFC4.3 opens in the standalone editor can keep the parser-created snapshot inside one operation through native schema checks, geometry indexing and mesh extraction. The existing external-snapshot entrypoint still copies mutable caller inputs, checks the copy's native schema and validates graph references. Replayed drafts and recalculated geometry retain that external-snapshot path.

The raw-source lane receives STEP text. It performs the parser's graph-reference validation and an independent native snapshot shape check before indexing. The snapshot cannot be returned until mesh work completes. Observer callbacks only receive progress values. Abort and observer failures stop publication, including thrown `undefined`.

## Exact candidate evidence

- The neutral schema, document/geometry equality on the official mixed grid and original terrain, cancellation at five phases, exact observer failure, strict limits and independent successive reads passed 9 tests and 40 assertions in `20261230T001653658Z-95009-uv9b7t`. Before the implementation the planned path was absent in `20261230T001513805Z-90943-fch706`.
- Strict candidate application and worker compilation passed `20261230T001653657Z-95010-udbkia`. Two independent virtual builds matched inventory `2361d3e9f73f19d23ce1172c7e676119cc89adf681e9d1a1fd8fe68c71b0ace6`, receipt `20261230T001737914Z-97194-xcxdq5`.
- Ten fresh Chromium 156.0.8078.4 pages interleaved R282 and the candidate on retained buildingSMART Infra-Landscaping, SHA-256 `378f25564c4fc969225370e322e8ec0d16ce52239e68dd5572e4681879e33fca`. All results had exact canvas RGBA SHA-256 `13e10093e5cc0256d3ea0bd24dffa5e6086dcfbc4d096bc27e5f693875cdc45b`, identical diagnostics, and byte-exact native downloads. Receipt `20261230T001742908Z-97542-pypy6o`.

| Median of five fresh pages per build | R282 | Private source candidate |
| --- | ---: | ---: |
| Import to Ready | 1,743 ms | 1,128 ms |
| Import to completed visible frame | 1,840 ms | 1,210 ms |

The observed completed-frame median fell 34% for this fixture on this machine. A Chromium sweep and native build were also active. These timings do not characterize larger models, other browsers or hardware.

Reviewed against [the earlier ownership analysis](ifc-import-owned-admission-performance.md). Promotion awaits independent review and broad exact browser validation.

The same-realm candidate is held. A reentrant observer intercepted parser allocation and later changed private geometry during indexing in `20261230T001947438Z-3327-1h47ml`. The external-snapshot copy kept the original geometry on that journey. Further work needs an operation boundary that prevents the page's observer from executing inside parser ownership.

Stock Firefox separately verified the experimental candidate on original grid and road fixtures, exact downloads and an IFC4.3 decimal edit with exact history in `20261230T001822628Z-99285-vy5x4r`. Focused Chromium passed 8 cases and 58 assertions in `20261230T001841866Z-293-4rueke`. Neither result removes the ownership finding.

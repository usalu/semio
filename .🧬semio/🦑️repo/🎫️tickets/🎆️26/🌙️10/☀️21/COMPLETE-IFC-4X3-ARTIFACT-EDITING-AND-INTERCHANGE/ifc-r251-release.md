# IFC editor R251 release evidence

R251 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,589,940 bytes with inventory `c9ec44c006b9c88ae7c892eda67ef356526b5e651acbb59a9332f06b1a89d220`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

IFC2x3 measurement calibration records the positions of mapping entities during its required graph traversal. A later identity check reads those positions directly. For a graph without mapping entities, this avoids a second full traversal. All decimal, project, context, units, mapping depth, bounded work and cancellation checks continue to apply.

An independently instrumented worker reading the original IFC2x3 Architecture file reduced entity reads from 10,256 to 8,210 and returned the same 12 meshes and 0.001 metre scale. A generated variant with 10,000 additional unreferenced points avoided 12,046 reads. Sequential elapsed readings did not establish a latency improvement. [Measurement scan evidence](ifc2x3-identity-measure-scan-report.md)

| Verification | Run |
| --- | --- |
| Focused identity, decimal and lower graph work, 3 tests and 39 assertions | `20261229T211917156Z-4687-d6i93i` |
| Actual Worker mixed-context regression, 14 tests and 30 assertions | `20261229T211958456Z-6035-s1vpv3` |
| Exact Chromium retained-file distance and export, earlier editions, and locale search, 11 tests and 128 assertions | `20261229T212230551Z-11605-qauz80` |
| Stock Firefox 162.0.1 verified the retained Wellness I-column preview, Unicode search and both exact native downloads | `20261229T212346899Z-14749-p06xjy` |
| Guarded install, ordinary build, strict TypeScript and independent byte match | `20261229T212303280Z-12929-630ah7`, `20261229T212311802Z-13205-ty7ozi`, `20261229T212311802Z-13206-cq87ff`, `20261229T212319198Z-13533-om4hos` |
| Pages stage and independent installed byte match | `20261229T212340916Z-14538-l3x63t`, `20261229T212346807Z-14750-ft9ubp` |

[R250 search evidence](ifc-r250-release.md) · [Production gates](ifc-production-gates.md)

The expanded exact Chromium suite passed 201 tests and 2,174 assertions across 157 files in `20261229T213132405Z-44784-89vn84`. Independent receipt verification passed in `20261229T213618612Z-77097-eqloq8` against case inventory `f2c18905e98498cce50673ed7866b85a52b8187c3c102cd9412e2409b0d8a641`. [Coverage refresh](ifc-r251-browser-coverage-refresh.md)

Stock system WebKit was unable to admit a browser host run under current managed capacity. [WebKit admission audit](ifc-r251-webkit-admission-audit.md)

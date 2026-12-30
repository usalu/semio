# IFC editor R246 release evidence

R246 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,587,253 bytes with inventory `c309778c31fac7957ab5405645039a7d3e0d3635286f98cbfd4d6fedfd2def24`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

IFC4.3 scalar drafts retain the language used for their most recent text input. A German decimal comma survives a switch to English when editing an existing real, assigning a real to an unset property or creating a new real property. Newly typed English commas and mixed separators remain invalid and preserve redo. The committed decimal signs and IFC declarations follow the ordinary native writer.

Chromium and stock Firefox verified 0.375, −1.25 and 2.75 with native export and exact Undo and Redo. Independent WebIFC verified declarations, unspecified units, both property sets and occurrence ownership, and 18 unchanged records in the Chromium and Firefox exports. New properties use the editor’s normal unique GlobalIds.

| Verification | Run |
| --- | --- |
| Exact R245 reproduced the unchanged existing value after applying a German draft in English | `20261229T210024932Z-62874-xyap5k` |
| Exact R246 Chromium focused portfolio, 8 tests and 99 assertions | `20261229T210039851Z-63315-s6wzl0` |
| Independent WebIFC verified both captured native exports | `20261229T210115617Z-64512-mabqwo`, `20261229T210250590Z-67844-49vzro` |
| Stock Firefox 162.0.1 verified the same semantics and exact history | `20261229T210211022Z-66406-cn1ve1` |
| Guarded install, ordinary build, strict TypeScript and independent byte match | `20261229T210127901Z-64880-yhfypx`, `20261229T210134217Z-65115-vwgu6n`, `20261229T210134217Z-65114-nwfn3r`, `20261229T210203042Z-66163-9hlnfq` |
| Pages stage and independent installed byte match | `20261229T210211022Z-66405-jxvhm5`, `20261229T210223903Z-66873-fwqcks` |

[R245 geometry evidence](ifc-r245-release.md) · [Production gates](ifc-production-gates.md)

The full exact Chromium suite passed 177 tests and 1,750 assertions across 135 files in `20261229T210500793Z-73004-tgrueq`. Independent receipt verification passed in `20261229T211015201Z-84316-j7ptkq`.

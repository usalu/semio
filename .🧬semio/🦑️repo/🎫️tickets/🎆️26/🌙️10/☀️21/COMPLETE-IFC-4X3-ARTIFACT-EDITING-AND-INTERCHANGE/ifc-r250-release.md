# IFC editor R250 release evidence

R250 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,589,864 bytes with inventory `60bc7bed3ab89daf96de9544e9bab6e35a291fe849fe4e45385685c2aa6f807e`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

IFC text search reuses type-name matches within the current query. It caches up to 2,048 distinct declarations and directly compares additional types. The cache expires with the query. Case folding for names, normalization, selection, progress, cancellation and result order follow the existing search path.

The Chromium fixture contains 6,144 groups. Both a type lookup and a German name lookup written with a combining diaeresis reduced type case-folding from 6,145 comparisons to two. The name lookup returned the same 33 records and retained the wall selection. WebIFC verified native entity names independently. The native download was byte-exact.

In eight alternating paired Chromium trials on this fixture, median time measured in the page from entry to the result update was 1.95 to 1.4 ms for the type query and 3.9 to 3.6 ms for the name query. The samples varied and the comparison measures these two queries only. `20261229T211802020Z-2315-tn7jft`

| Verification | Run |
| --- | --- |
| Exact R248 case counted one type comparison per matching entity | `20261229T211401482Z-93317-ed7ppp` |
| Exact R250 Chromium search, refinement and navigation, 5 tests and 48 assertions | `20261229T211651625Z-99693-4qmw5b` |
| Independent WebIFC verified 6,144 groups, 33 Unicode names and existing wall | `20261229T211750978Z-1950-ea8urz` |
| Stock Firefox 162.0.1 verified two checks per query, the 33 Unicode matches and unchanged native download | `20261229T212041789Z-7499-df9euy` |
| Guarded install, ordinary build, strict TypeScript and independent byte match | `20261229T211906700Z-4323-0u4ckx`, `20261229T211921456Z-4849-kqo068`, `20261229T211921455Z-4848-12dr4g`, `20261229T211941739Z-5513-y7x85o` |
| Pages stage and independent installed byte match | `20261229T211948635Z-5725-rwb4e5`, `20261229T212002117Z-6152-lk288f` |

[R249 calibrated measurement](ifc-r249-release.md) · [Production gates](ifc-production-gates.md)

The full exact Chromium suite passed 182 tests and 1,812 assertions across 140 files in `20261229T212007303Z-6310-qhoaeb`. Independent receipt verification passed in `20261229T212509374Z-19282-1gxtkn` against case inventory `89404bfd41c39e2331b7b65289f826cebed10db60940ec051df6b66d5a6a9bce`.

# IFC editor R258 release evidence

R258 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,619,737 bytes with inventory `bf3ecc9d079a30d9607b7b807ee2978d3299c73f12c61df9c84df98646c7f486`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

Creating an IFC4.3 property using the keyboard now keeps focus on a usable form control. The editor checks the document, selection and source it published, and honors deliberate focus movement. The German 390 px tests exercised Space and Enter, cancellation, draft retention and a native export matching the original after Undo. [Property creation evidence](ifc-property-create-focus-release.md)

| Verification | Run |
| --- | --- |
| Exact Chromium property focus, authoring, form submission and language drafts, 8 tests and 46 assertions | `20261229T221747172Z-43893-h2aa9x` |
| Exact Chromium grid-only, visible Fit and multi-member browser authoring, 3 tests and 18 assertions | `20261229T221620842Z-21642-i9ef0n` |
| Strict virtual TypeScript and independent package authentication | `20261229T221604217Z-17754-ry0poi`, `20261229T221613543Z-19750-ceh495` |
| Guarded install, ordinary build, strict TypeScript and independent package match | `20261229T221734168Z-40404-o78zm3`, `20261229T221734313Z-40497-wszypq`, `20261229T221734319Z-40496-xp9a2a`, `20261229T221747172Z-43894-c2rgqo` |
| Pages stage and independent checkout match | `20261229T221807698Z-48366-8u3tj8`, `20261229T221807942Z-48504-rachpk` |

An earlier parallel focused run had a visibility timeout in an IFC4 draft journey. The exact R257 and R258 individual retries both passed, followed by the full focused group. Receipts `20261229T221620839Z-21641-tc4cck`, `20261229T221708487Z-33336-h395qp` and `20261229T221708510Z-33338-8oo43p`.

[R257 evidence](ifc-r257-release.md) · [Production gates](ifc-production-gates.md)

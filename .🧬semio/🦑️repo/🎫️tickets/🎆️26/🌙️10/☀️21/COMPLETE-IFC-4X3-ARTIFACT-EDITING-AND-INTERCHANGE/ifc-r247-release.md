# IFC editor R247 release evidence

R247 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,587,310 bytes with inventory `caee04694d582a2cbec200f0b3bf7cf44141cfb102d168a04edc7dc52c9c8002`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

IFC4.3 property pagination keeps the active page button in focus while it remains available. When entering the first or last page disables that button, keyboard focus moves to the property selector. The existing keep-or-discard prompt protects unapplied edits while paging. An accepted discard changes the selection and no native IFC records.

Chromium exercised a 513-property fixture across three pages with keyboard input and verified exact source export. Stock Firefox verified both focus boundaries and exact native export with programmatic button activation. WebIFC 0.0.81 independently verified all 513 native real values, set member order and wall occurrence ownership.

| Verification | Run |
| --- | --- |
| Exact R246 reproduced focus on an unavailable page button | `20261229T210420842Z-71943-l25t9w` |
| Exact R247 Chromium focus, scalar and unset portfolio, 8 tests and 105 assertions | `20261229T210539538Z-74375-zprgcv` |
| Stock Firefox 162.0.1 and independent WebIFC | `20261229T210605744Z-75318-2sjc2k`, `20261229T210605635Z-75316-cfon0t` |
| Guarded install, ordinary build, strict TypeScript and independent byte match | `20261229T210605602Z-75317-4u5csa`, `20261229T210614169Z-75596-d9sjpv`, `20261229T210614161Z-75595-0m9p95`, `20261229T210631057Z-76167-lpfssu` |
| Pages stage and independent installed byte match | `20261229T210634947Z-76331-46oos0`, `20261229T210645786Z-76741-5n2j62` |

[R246 language evidence](ifc-r246-release.md) · [Production gates](ifc-production-gates.md)

The full exact Chromium suite passed 178 tests and 1,769 assertions across 136 files. The first run `20261229T211031373Z-84942-zmbnto` timed out on the viewport visibility case. The entire affected slice passed in `20261229T211651609Z-99692-kupbem`, and the receipt verifier matched all 12 slices in `20261229T211948631Z-5726-lwnzpy`.

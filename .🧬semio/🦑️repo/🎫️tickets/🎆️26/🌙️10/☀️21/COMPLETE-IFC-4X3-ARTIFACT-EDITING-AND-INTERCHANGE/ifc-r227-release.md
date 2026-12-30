# IFC editor R227 release evidence

R227 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,538,395 bytes. Inventory SHA-256 is `3223a85e33c2925238f29a805001310d0e84b5a0cd2982223cd4f9a8d9f73fa8`. The user retains commit and push. The runnable proof was staged December 27 at 04:26 Europe/Berlin.

A native input change emitted on blur after a selection-confirmation dialog opened could invalidate a correct Discard action. Chromium reproduced the failure on R226. The test-only source trace showed equal draft rows and an advanced epoch after the late change. R227 preserves the request when that change exactly matches the captured control state. A genuinely modified draft still blocks the old confirmation. Chromium verified successful discard after a blank numeric draft, retention of a later distinct draft and byte-exact download.

The material inspector now displays a profile's authored name. The original official column reaches IfcIShapeProfileDef #202 and shows IPE200 in English and German. Independent WebIFC confirmed the source reference chain and profile name. The change retains prior ownership and material naming, including explicit refusal for unsupported selections. [Profile source, schema and browser evidence](ifc-profile-name-inspection-audit.md)

| Verification | Run |
| --- | --- |
| Exact R226 red and instrumented browser trace | `20261229T183721437Z-29477-z95qr3`, `20261229T183931396Z-42643-k1r5tz` |
| Combined strict TypeScript and two-build authentication | `20261229T184235978Z-56773-no4vps`, `20261229T184243460Z-57148-i366tn` |
| Exact combined Chromium, six tests and 60 assertions | `20261229T184305522Z-58821-qb8iv8` |
| Source install, ordinary build and ordinary TypeScript | `20261229T184322029Z-60146-g1wyop`, `20261229T184328991Z-60477-humi2p`, `20261229T184328991Z-60478-es65up` |
| Ordinary build byte match | `20261229T184335298Z-61064-fzblo0` |
| Stage and independent installed byte comparison | `20261229T184339992Z-61480-9sve9d`, `20261229T184344741Z-61850-91vbjv` |

The exact Chromium sweep passed 141 tests and 1,380 assertions across 113 files. Independent verifier `20261229T184652130Z-76522-65smda` checked case inventory `1b6800e64b9a1fced1e34e25fcf7ebc578a7787471592afd2688a00cdfe26e6f`. Stock Firefox 162.0.1 independently verified the bilingual profile name, unchanged native source and the opening edit in `20261229T184620623Z-74352-w2cgce`. Managed native compilation and authenticated shared editing are open. [Production gates](ifc-production-gates.md)

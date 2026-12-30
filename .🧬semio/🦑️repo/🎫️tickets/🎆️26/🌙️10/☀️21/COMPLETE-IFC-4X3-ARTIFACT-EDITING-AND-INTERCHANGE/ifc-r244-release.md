# IFC editor R244 release evidence

R244 is staged and independently byte-verified in the local Pages checkout. The eight payloads total 6,586,223 bytes with inventory `a83ad27b28ee95ba653a22892347b8b96443027e93870e561db0f7e95e71ba11`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

Earlier-edition property editors accept a German decimal comma for IFC4 real values and admitted IFC2x3 positive-length and Count values. The draft keeps the language used at entry, so switching the interface language preserves the interpretation of unapplied text. Mixed separators and a newly entered comma under English remain invalid. STEP serialization continues to use its canonical decimal dot.

On the original Wellness stair, Chromium and stock Firefox entered −2,50 in German, switched to English, and exported `IFCCOUNTMEASURE(-25.E-1)`. The actual Firefox file matched the prior canonical Count output byte for byte. Independent WebIFC verified the source token, ownership, preserved Unit marker and 3,463 unrelated records.

| Verification | Runs |
| --- | --- |
| Exact R243 localized draft rejection reproduction | `20261229T204515667Z-31737-i5z4g2` |
| Exact Chromium, localized draft and previous Count, positive-length, IFC4 real and keyboard regressions, 11 tests and 75 assertions | `20261229T204633132Z-34470-89r5xx` |
| Stock Firefox 162.0.1 exact localized edit and source history, then independent WebIFC | `20261229T204737750Z-36833-dosxc1`, `20261229T204805784Z-37832-6fkqpx` |
| Stock Firefox Unicode IFCZIP names, exact native source, conflicting alternate and leading-BOM refusal | `20261229T205006882Z-42749-7npi1d` |
| Language-neutral grammar vectors and independent Decimal.js, 22 assertions | `20261229T204653948Z-35226-59whvc` |
| Composed strict TypeScript and independent package authentication | `20261229T204622281Z-34031-ush0at`, `20261229T204632981Z-34455-c7qp71` |
| Guarded install, ordinary build, strict TypeScript and independent byte match | `20261229T204708146Z-35811-8hmydp`, `20261229T204708297Z-35824-97imt8`, `20261229T204708294Z-35826-mnul05`, `20261229T204717083Z-36071-nvdyw0` |
| Stage and independent installed byte match | `20261229T204724383Z-36291-krjrby`, `20261229T204724519Z-36297-j77sk6` |

The exact R244 Chromium sweep passed 175 tests and 1,729 assertions across 133 files in `20261229T204724534Z-36298-86kkv1`. Independent receipt validation passed in `20261229T205146263Z-46730-0jihnl` against case inventory `1dccf741a0dab1b2633c6d18aaa0c36e0513f6349c553d3d4b3ab421828c2750`. [R243 Count evidence](ifc-r243-release.md) · [Production gates](ifc-production-gates.md).

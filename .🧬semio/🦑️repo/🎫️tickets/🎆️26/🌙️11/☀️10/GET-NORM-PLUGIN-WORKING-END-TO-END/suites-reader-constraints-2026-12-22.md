# Readers that admit what the schema forbids, 2026-12-22

Ajv 8 is the reference. Probe: `suites-reader-constraints-probe.mjs <norm folder> <out.json> <scratch dir>` in this folder. It takes every exported TypeScript `parse<Type>` of each schema unit, builds a value Ajv and the reader both admit, breaks one constraint at a time (bounds, integer, pattern, string length, item count, unique items, property count) and lists the breaks the reader admits. A list, not a fix.
Not covered: Rust decoding; types without an exported `parse<Type>`; constraints that only occur in union branches beyond the first eight or in array entries after the first; `format` (an annotation for Ajv without ajv-formats); extra-member and enum refusals.

Two causes explain most rows: the shared reader contract (`📇️registry/🧬️contract/🟦️.ts`) has no combinator for `minLength`/`maxLength`, so no reader checks string length; other rows are readers that simply do not wrap the value in `normWireRange`, `normWirePattern` or a `minItems` argument.

The other direction was met once: `⚡️din18599` `🧬️schema/🔣️.json` declares `zones[].usageProfile` as any string, its reader admits only `WFH`, `Office`, `School`.

| folder | readers | breaks tried | distinct gaps | by constraint |
|---|---|---|---|---|
| ⚖️compliance | 48 | 1580 | 25 | minLength 25 |
| 🗿️artifacts/⚖️en1990 | 259 | 5622 | 0 | - |
| 🗿️artifacts/⚡️din18599 | 110 | 1948 | 28 | minLength 10, pattern 10, maximum 4, minimum 4 |
| 🗿️artifacts/🌍️en1997 | 431 | 8966 | 0 | - |
| 🗿️artifacts/🌬️din16798 | 89 | 3736 | 200 | exclusiveMinimum 71, minimum 41, pattern 40, maximum 21, minItems 16, maxItems 11 |
| 🗿️artifacts/🏋️en1991 | 635 | 12040 | 0 | - |
| 🗿️artifacts/🏛️en1992 | 347 | 7924 | 0 | - |
| 🗿️artifacts/🏭️vdi3805 | 96 | 3691 | 0 | - |
| 🗿️artifacts/📇️iso16757 | 141 | 4209 | 31 | pattern 30, minLength 1 |
| 🗿️artifacts/🔩️en1993 | 1105 | 20652 | 0 | - |
| 🗿️artifacts/🧩️en1994 | 256 | 4167 | 0 | - |
| 🗿️artifacts/🧱️din4108 | 114 | 3558 | 8 | maximum 4, minimum 4 |
| 🗿️artifacts/🪨️en1996 | 292 | 32512 | 0 | - |
| 🗿️artifacts/🪵️en1995 | 400 | 9685 | 0 | - |
| 🗿️artifacts/🪶️en1999 | 433 | 7861 | 0 | - |
| 🗿️artifacts/🫨️en1998 | 654 | 13448 | 39 | minLength 37, exclusiveMinimum 1, pattern 1 |
| 🪟️results | 1 | 0 | 0 | - |
| 🪟️viewport | 1 | 0 | 0 | - |

## ⚖️compliance

- `CaseEntry` (🧰️design-case/🧬️schema): minLength on `de`, `en`, `id`
- `CaseRowDelta` (🧰️design-case/🧬️schema): minLength on `inserted.[].row.entryId`, `inserted.[].row.id`, `modified.[].patch.entryId`
- `CaseRowInsertion` (🧰️design-case/🧬️schema): minLength on `row.entryId`, `row.id`
- `CaseRowModification` (🧰️design-case/🧬️schema): minLength on `patch.entryId`
- `CaseRowPatch` (🧰️design-case/🧬️schema): minLength on `entryId`
- `CaseRow` (🧰️design-case/🧬️schema): minLength on `entryId`, `id`
- `InputChoice` (🧰️design-case/🧬️schema): minLength on `de`, `en`, `value`
- `InputSpec` (🧰️design-case/🧬️schema): minLength on `choices.[].de`, `choices.[].en`, `choices.[].value`, `de`, `en`
- `InputVocabulary` (🧰️design-case/🧬️schema): minLength on `inputs.[].choices.[].de`, `inputs.[].choices.[].en`, `inputs.[].choices.[].value`, `inputs.[].de`, `inputs.[].en`

## 🗿️artifacts/⚡️din18599

- `Din18599Inference` (🧬️schema/💡️inferences): maximum on `outline.entryCount`, `outline.fieldCount`
- `Din18599Inference` (🧬️schema/💡️inferences): minimum on `outline.entryCount`, `outline.fieldCount`
- `Din18599Outline` (🧬️schema/💡️inferences): maximum on `entryCount`, `fieldCount`
- `Din18599Outline` (🧬️schema/💡️inferences): minimum on `entryCount`, `fieldCount`
- `AirTreatmentEvidence` (🧬️schema/📸️snapshot): minLength on `airflowReference`, `indicatorReference`
- `AirTreatmentEvidence` (🧬️schema/📸️snapshot): pattern on `airflowReference`, `indicatorReference`
- `Din18599Snapshot` (🧬️schema/📸️snapshot): minLength on `airTreatmentEvidence.airflowReference`, `airTreatmentEvidence.indicatorReference`
- `Din18599Snapshot` (🧬️schema/📸️snapshot): pattern on `airTreatmentEvidence.airflowReference`, `airTreatmentEvidence.indicatorReference`
- `AirTreatmentEvidencePatch` (🧬️schema/🔺️diff): minLength on `value.airflowReference`, `value.indicatorReference`
- `AirTreatmentEvidencePatch` (🧬️schema/🔺️diff): pattern on `value.airflowReference`, `value.indicatorReference`
- `Din18599Diff` (🧬️schema/🔺️diff): minLength on `airTreatmentEvidence.value.airflowReference`, `airTreatmentEvidence.value.indicatorReference`
- `Din18599Diff` (🧬️schema/🔺️diff): pattern on `airTreatmentEvidence.value.airflowReference`, `airTreatmentEvidence.value.indicatorReference`
- `ChangeAirTreatmentEvidence` (🧬️schema/🧬️mutations/🌬change-air-treatment-evidence/🧬️schema): minLength on `newAirTreatmentEvidence.airflowReference`, `newAirTreatmentEvidence.indicatorReference`
- `ChangeAirTreatmentEvidence` (🧬️schema/🧬️mutations/🌬change-air-treatment-evidence/🧬️schema): pattern on `newAirTreatmentEvidence.airflowReference`, `newAirTreatmentEvidence.indicatorReference`
- not sampled: Din18599Artifact ($.zones[0].usageProfile: value is not one of WFH, Office, School)

## 🗿️artifacts/🌬️din16798

- `Din16798Snapshot` (🧬️schema/📸️snapshot): minimum on `envelopePressureTest.permeabilityM3HM2`, `siteWind.referenceWindSpeedMps`, `steadyPressure.extractKgH`, `steadyPressure.paths.[].flowCoefficientM3HPaN`, `steadyPressure.paths.[].heightM`, `steadyPressure.supplyKgH`, `zones.[].hourlyComfort.samples.[].occupiedFraction`
- `Din16798Snapshot` (🧬️schema/📸️snapshot): exclusiveMinimum on `envelopePressureTest.pressureExponent`, `envelopePressureTest.referenceAreaM2`, `envelopePressureTest.referencePressurePa`, `siteWind.meteorologicalRoughnessFactor`, `siteWind.meteorologicalTopographyFactor`, `siteWind.siteRoughnessFactor`, `siteWind.siteTopographyFactor`, `steadyPressure.insideTemperatureK`, `steadyPressure.outsideTemperatureK`, `steadyPressure.paths.[].pressureExponent`, `steadyPressure.referenceDensityKgM3`, `steadyPressure.referenceTemperatureK`, `zones.[].hourlyComfort.referenceHeightM`
- `Din16798Snapshot` (🧬️schema/📸️snapshot): maximum on `envelopePressureTest.pressureExponent`, `steadyPressure.paths.[].pressureExponent`, `zones.[].hourlyComfort.samples.[].occupiedFraction`
- `Din16798Snapshot` (🧬️schema/📸️snapshot): pattern on `envelopePressureTest.testReference`, `siteWind.exposureReference`, `siteWind.weatherReference`, `steadyPressure.conditionReference`, `steadyPressure.paths.[].id`, `steadyPressure.paths.[].reference`, `steadyPressure.siteWindWeatherReference`, `steadyPressure.zoneId`
- `Din16798Snapshot` (🧬️schema/📸️snapshot): minItems on `steadyPressure.paths`, `zones.[].hourlyComfort.samples`
- `Din16798Snapshot` (🧬️schema/📸️snapshot): maxItems on `zones.[].hourlyComfort.samples`
- `Din16798Diff` (🧬️schema/🔺️diff): minimum on `envelopePressureTest.permeabilityM3HM2`, `siteWind.referenceWindSpeedMps`, `steadyPressure.extractKgH`, `steadyPressure.paths.[].flowCoefficientM3HPaN`, `steadyPressure.paths.[].heightM`, `steadyPressure.supplyKgH`, `zones.inserted.[].row.hourlyComfort.samples.[].occupiedFraction`, `zones.modified.[].patch.hourlyComfort.samples.[].occupiedFraction`
- `Din16798Diff` (🧬️schema/🔺️diff): exclusiveMinimum on `envelopePressureTest.pressureExponent`, `envelopePressureTest.referenceAreaM2`, `envelopePressureTest.referencePressurePa`, `siteWind.meteorologicalRoughnessFactor`, `siteWind.meteorologicalTopographyFactor`, `siteWind.siteRoughnessFactor`, `siteWind.siteTopographyFactor`, `steadyPressure.insideTemperatureK`, `steadyPressure.outsideTemperatureK`, `steadyPressure.paths.[].pressureExponent`, `steadyPressure.referenceDensityKgM3`, `steadyPressure.referenceTemperatureK`, `zones.inserted.[].row.hourlyComfort.referenceHeightM`, `zones.modified.[].patch.hourlyComfort.referenceHeightM`
- `Din16798Diff` (🧬️schema/🔺️diff): maximum on `envelopePressureTest.pressureExponent`, `steadyPressure.paths.[].pressureExponent`, `zones.inserted.[].row.hourlyComfort.samples.[].occupiedFraction`, `zones.modified.[].patch.hourlyComfort.samples.[].occupiedFraction`
- `Din16798Diff` (🧬️schema/🔺️diff): pattern on `envelopePressureTest.testReference`, `siteWind.exposureReference`, `siteWind.weatherReference`, `steadyPressure.conditionReference`, `steadyPressure.paths.[].id`, `steadyPressure.paths.[].reference`, `steadyPressure.siteWindWeatherReference`, `steadyPressure.zoneId`
- `Din16798Diff` (🧬️schema/🔺️diff): minItems on `steadyPressure.paths`, `zones.inserted.[].row.hourlyComfort.samples`, `zones.modified.[].patch.hourlyComfort.samples`
- `Din16798Diff` (🧬️schema/🔺️diff): maxItems on `zones.inserted.[].row.hourlyComfort.samples`, `zones.modified.[].patch.hourlyComfort.samples`
- `Din16798ZoneDelta` (🧬️schema/🔺️diff): exclusiveMinimum on `inserted.[].row.hourlyComfort.referenceHeightM`, `modified.[].patch.hourlyComfort.referenceHeightM`
- `Din16798ZoneDelta` (🧬️schema/🔺️diff): maximum on `inserted.[].row.hourlyComfort.samples.[].occupiedFraction`, `modified.[].patch.hourlyComfort.samples.[].occupiedFraction`
- `Din16798ZoneDelta` (🧬️schema/🔺️diff): minimum on `inserted.[].row.hourlyComfort.samples.[].occupiedFraction`, `modified.[].patch.hourlyComfort.samples.[].occupiedFraction`
- `Din16798ZoneDelta` (🧬️schema/🔺️diff): maxItems on `inserted.[].row.hourlyComfort.samples`, `modified.[].patch.hourlyComfort.samples`
- `Din16798ZoneDelta` (🧬️schema/🔺️diff): minItems on `inserted.[].row.hourlyComfort.samples`, `modified.[].patch.hourlyComfort.samples`
- `Din16798ZoneInsertion` (🧬️schema/🔺️diff): exclusiveMinimum on `row.hourlyComfort.referenceHeightM`
- `Din16798ZoneInsertion` (🧬️schema/🔺️diff): maximum on `row.hourlyComfort.samples.[].occupiedFraction`
- `Din16798ZoneInsertion` (🧬️schema/🔺️diff): minimum on `row.hourlyComfort.samples.[].occupiedFraction`
- `Din16798ZoneInsertion` (🧬️schema/🔺️diff): maxItems on `row.hourlyComfort.samples`
- `Din16798ZoneInsertion` (🧬️schema/🔺️diff): minItems on `row.hourlyComfort.samples`
- `Din16798ZoneModification` (🧬️schema/🔺️diff): exclusiveMinimum on `patch.hourlyComfort.referenceHeightM`
- `Din16798ZoneModification` (🧬️schema/🔺️diff): maximum on `patch.hourlyComfort.samples.[].occupiedFraction`
- `Din16798ZoneModification` (🧬️schema/🔺️diff): minimum on `patch.hourlyComfort.samples.[].occupiedFraction`
- `Din16798ZoneModification` (🧬️schema/🔺️diff): maxItems on `patch.hourlyComfort.samples`
- `Din16798ZoneModification` (🧬️schema/🔺️diff): minItems on `patch.hourlyComfort.samples`
- `Din16798ZonePatch` (🧬️schema/🔺️diff): exclusiveMinimum on `hourlyComfort.referenceHeightM`
- `Din16798ZonePatch` (🧬️schema/🔺️diff): maximum on `hourlyComfort.samples.[].occupiedFraction`
- `Din16798ZonePatch` (🧬️schema/🔺️diff): minimum on `hourlyComfort.samples.[].occupiedFraction`
- `Din16798ZonePatch` (🧬️schema/🔺️diff): maxItems on `hourlyComfort.samples`
- `Din16798ZonePatch` (🧬️schema/🔺️diff): minItems on `hourlyComfort.samples`
- `InsertZone` (🧬️schema/🧬️mutations/➕️insert-zone/🧬️schema): exclusiveMinimum on `zone.hourlyComfort.referenceHeightM`
- `InsertZone` (🧬️schema/🧬️mutations/➕️insert-zone/🧬️schema): maximum on `zone.hourlyComfort.samples.[].occupiedFraction`
- `InsertZone` (🧬️schema/🧬️mutations/➕️insert-zone/🧬️schema): minimum on `zone.hourlyComfort.samples.[].occupiedFraction`
- `InsertZone` (🧬️schema/🧬️mutations/➕️insert-zone/🧬️schema): maxItems on `zone.hourlyComfort.samples`
- `InsertZone` (🧬️schema/🧬️mutations/➕️insert-zone/🧬️schema): minItems on `zone.hourlyComfort.samples`
- `ChangeSteadyPressure` (🧬️schema/🧬️mutations/🌀️change-steady-pressure/🧬️schema): pattern on `value.conditionReference`, `value.paths.[].id`, `value.paths.[].reference`, `value.siteWindWeatherReference`, `value.zoneId`
- `ChangeSteadyPressure` (🧬️schema/🧬️mutations/🌀️change-steady-pressure/🧬️schema): minimum on `value.extractKgH`, `value.paths.[].flowCoefficientM3HPaN`, `value.paths.[].heightM`, `value.supplyKgH`
- `ChangeSteadyPressure` (🧬️schema/🧬️mutations/🌀️change-steady-pressure/🧬️schema): exclusiveMinimum on `value.insideTemperatureK`, `value.outsideTemperatureK`, `value.paths.[].pressureExponent`, `value.referenceDensityKgM3`, `value.referenceTemperatureK`
- `ChangeSteadyPressure` (🧬️schema/🧬️mutations/🌀️change-steady-pressure/🧬️schema): maximum on `value.paths.[].pressureExponent`
- `ChangeSteadyPressure` (🧬️schema/🧬️mutations/🌀️change-steady-pressure/🧬️schema): minItems on `value.paths`
- `ChangeSiteWind` (🧬️schema/🧬️mutations/💨️change-site-wind/🧬️schema): pattern on `value.exposureReference`, `value.weatherReference`
- `ChangeSiteWind` (🧬️schema/🧬️mutations/💨️change-site-wind/🧬️schema): exclusiveMinimum on `value.meteorologicalRoughnessFactor`, `value.meteorologicalTopographyFactor`, `value.siteRoughnessFactor`, `value.siteTopographyFactor`
- `ChangeSiteWind` (🧬️schema/🧬️mutations/💨️change-site-wind/🧬️schema): minimum on `value.referenceWindSpeedMps`
- `ChangeEnvelopePressureTest` (🧬️schema/🧬️mutations/📐️change-envelope-pressure-test/🧬️schema): minimum on `value.permeabilityM3HM2`
- `ChangeEnvelopePressureTest` (🧬️schema/🧬️mutations/📐️change-envelope-pressure-test/🧬️schema): exclusiveMinimum on `value.pressureExponent`, `value.referenceAreaM2`, `value.referencePressurePa`
- `ChangeEnvelopePressureTest` (🧬️schema/🧬️mutations/📐️change-envelope-pressure-test/🧬️schema): maximum on `value.pressureExponent`
- `ChangeEnvelopePressureTest` (🧬️schema/🧬️mutations/📐️change-envelope-pressure-test/🧬️schema): pattern on `value.testReference`
- `ChangeZoneHourlyComfort` (🧬️schema/🧬️mutations/🗓️change-zone-hourly-comfort/🧬️schema): exclusiveMinimum on `newHourlyComfort.referenceHeightM`
- `ChangeZoneHourlyComfort` (🧬️schema/🧬️mutations/🗓️change-zone-hourly-comfort/🧬️schema): maximum on `newHourlyComfort.samples.[].occupiedFraction`
- `ChangeZoneHourlyComfort` (🧬️schema/🧬️mutations/🗓️change-zone-hourly-comfort/🧬️schema): minimum on `newHourlyComfort.samples.[].occupiedFraction`
- `ChangeZoneHourlyComfort` (🧬️schema/🧬️mutations/🗓️change-zone-hourly-comfort/🧬️schema): maxItems on `newHourlyComfort.samples`
- `ChangeZoneHourlyComfort` (🧬️schema/🧬️mutations/🗓️change-zone-hourly-comfort/🧬️schema): minItems on `newHourlyComfort.samples`
- `Din16798Mutation` (🧬️schema/🧬️mutations): minimum on `ChangeEnvelopePressureTest.value.permeabilityM3HM2`, `ChangeSiteWind.value.referenceWindSpeedMps`, `ChangeSteadyPressure.value.extractKgH`, `ChangeSteadyPressure.value.paths.[].flowCoefficientM3HPaN`, `ChangeSteadyPressure.value.paths.[].heightM`, `ChangeSteadyPressure.value.supplyKgH`
- `Din16798Mutation` (🧬️schema/🧬️mutations): exclusiveMinimum on `ChangeEnvelopePressureTest.value.pressureExponent`, `ChangeEnvelopePressureTest.value.referenceAreaM2`, `ChangeEnvelopePressureTest.value.referencePressurePa`, `ChangeSiteWind.value.meteorologicalRoughnessFactor`, `ChangeSiteWind.value.meteorologicalTopographyFactor`, `ChangeSiteWind.value.siteRoughnessFactor`, `ChangeSiteWind.value.siteTopographyFactor`, `ChangeSteadyPressure.value.insideTemperatureK`, `ChangeSteadyPressure.value.outsideTemperatureK`, `ChangeSteadyPressure.value.paths.[].pressureExponent`, `ChangeSteadyPressure.value.referenceDensityKgM3`, `ChangeSteadyPressure.value.referenceTemperatureK`
- `Din16798Mutation` (🧬️schema/🧬️mutations): maximum on `ChangeEnvelopePressureTest.value.pressureExponent`, `ChangeSteadyPressure.value.paths.[].pressureExponent`
- `Din16798Mutation` (🧬️schema/🧬️mutations): pattern on `ChangeEnvelopePressureTest.value.testReference`, `ChangeSiteWind.value.exposureReference`, `ChangeSiteWind.value.weatherReference`, `ChangeSteadyPressure.value.conditionReference`, `ChangeSteadyPressure.value.paths.[].id`, `ChangeSteadyPressure.value.paths.[].reference`, `ChangeSteadyPressure.value.siteWindWeatherReference`, `ChangeSteadyPressure.value.zoneId`
- `Din16798Mutation` (🧬️schema/🧬️mutations): minItems on `ChangeSteadyPressure.value.paths`
- `Din16798Artifact` (🧬️schema): minimum on `envelopePressureTest.permeabilityM3HM2`, `siteWind.referenceWindSpeedMps`, `steadyPressure.extractKgH`, `steadyPressure.paths.[].flowCoefficientM3HPaN`, `steadyPressure.paths.[].heightM`, `steadyPressure.supplyKgH`, `zones.[].hourlyComfort.samples.[].occupiedFraction`
- `Din16798Artifact` (🧬️schema): exclusiveMinimum on `envelopePressureTest.pressureExponent`, `envelopePressureTest.referenceAreaM2`, `envelopePressureTest.referencePressurePa`, `siteWind.meteorologicalRoughnessFactor`, `siteWind.meteorologicalTopographyFactor`, `siteWind.siteRoughnessFactor`, `siteWind.siteTopographyFactor`, `steadyPressure.insideTemperatureK`, `steadyPressure.outsideTemperatureK`, `steadyPressure.paths.[].pressureExponent`, `steadyPressure.referenceDensityKgM3`, `steadyPressure.referenceTemperatureK`, `zones.[].hourlyComfort.referenceHeightM`
- `Din16798Artifact` (🧬️schema): maximum on `envelopePressureTest.pressureExponent`, `steadyPressure.paths.[].pressureExponent`, `zones.[].hourlyComfort.samples.[].occupiedFraction`
- `Din16798Artifact` (🧬️schema): pattern on `envelopePressureTest.testReference`, `siteWind.exposureReference`, `siteWind.weatherReference`, `steadyPressure.conditionReference`, `steadyPressure.paths.[].id`, `steadyPressure.paths.[].reference`, `steadyPressure.siteWindWeatherReference`, `steadyPressure.zoneId`
- `Din16798Artifact` (🧬️schema): minItems on `steadyPressure.paths`, `zones.[].hourlyComfort.samples`
- `Din16798Artifact` (🧬️schema): maxItems on `zones.[].hourlyComfort.samples`

## 🗿️artifacts/📇️iso16757

- `Catalogue` (🧬️schema/📸️snapshot): pattern on `products.[].type5.recognition.assessedAt`, `products.[].variants.[].type5.recognition.assessedAt`
- `Iso16757Snapshot` (🧬️schema/📸️snapshot): pattern on `catalogue.products.[].type5.recognition.assessedAt`, `catalogue.products.[].variants.[].type5.recognition.assessedAt`
- `ProductVariant` (🧬️schema/📸️snapshot): pattern on `type5.recognition.assessedAt`
- `Product` (🧬️schema/📸️snapshot): pattern on `type5.recognition.assessedAt`, `variants.[].type5.recognition.assessedAt`
- `RecognitionAssessment` (🧬️schema/📸️snapshot): pattern on `assessedAt`
- `Type5Evidence` (🧬️schema/📸️snapshot): pattern on `recognition.assessedAt`
- `Iso16757Diff` (🧬️schema/🔺️diff): pattern on `products.inserted.[].row.type5.recognition.assessedAt`, `products.inserted.[].row.variants.[].type5.recognition.assessedAt`, `products.modified.[].patch.type5.value.recognition.assessedAt`, `products.modified.[].patch.variantType5.[].evidence.value.recognition.assessedAt`
- `Iso16757ProductsInserted` (🧬️schema/🔺️diff): pattern on `row.type5.recognition.assessedAt`, `row.variants.[].type5.recognition.assessedAt`
- `Iso16757ProductsModified` (🧬️schema/🔺️diff): pattern on `patch.type5.value.recognition.assessedAt`, `patch.variantType5.[].evidence.value.recognition.assessedAt`
- `Iso16757ProductsPatch` (🧬️schema/🔺️diff): pattern on `type5.value.recognition.assessedAt`, `variantType5.[].evidence.value.recognition.assessedAt`
- `Iso16757ProductsRows` (🧬️schema/🔺️diff): pattern on `inserted.[].row.type5.recognition.assessedAt`, `inserted.[].row.variants.[].type5.recognition.assessedAt`, `modified.[].patch.type5.value.recognition.assessedAt`, `modified.[].patch.variantType5.[].evidence.value.recognition.assessedAt`
- `Iso16757Type5Update` (🧬️schema/🔺️diff): pattern on `value.recognition.assessedAt`
- `Iso16757VariantType5Update` (🧬️schema/🔺️diff): pattern on `evidence.value.recognition.assessedAt`
- `IntroduceProduct` (🧬️schema/🧬️mutations/📦️introduce-product/🧬️schema): pattern on `product.type5.recognition.assessedAt`, `product.variants.[].type5.recognition.assessedAt`
- `RemoveSelectionConstraint` (🧬️schema/🧬️mutations/🔓️remove-selection-constraint/🧬️schema): minLength on `expectedId`
- `SetProductType5Evidence` (🧬️schema/🧬️mutations/🖼️set-product-type5-evidence/🧬️schema): pattern on `newEvidence.recognition.assessedAt`
- `Iso16757Artifact` (🧬️schema): pattern on `catalogue.products.[].type5.recognition.assessedAt`, `catalogue.products.[].variants.[].type5.recognition.assessedAt`

## 🗿️artifacts/🧱️din4108

- `Din4108Inference` (🧬️schema/💡️inferences): maximum on `outline.entryCount`, `outline.fieldCount`
- `Din4108Inference` (🧬️schema/💡️inferences): minimum on `outline.entryCount`, `outline.fieldCount`
- `Din4108Outline` (🧬️schema/💡️inferences): maximum on `entryCount`, `fieldCount`
- `Din4108Outline` (🧬️schema/💡️inferences): minimum on `entryCount`, `fieldCount`

## 🗿️artifacts/🫨️en1998

- `En1998Snapshot` (🧬️schema/📸️snapshot): minLength on `tankShellAssessments.[].id`, `tankShellAssessments.[].sections.[].id`, `tankShellAssessments.[].tankId`
- `En1998TankShellAssessment` (🧬️schema/📸️snapshot): minLength on `id`, `sections.[].id`, `tankId`
- `En1998TankShellSection` (🧬️schema/📸️snapshot): minLength on `id`
- `En1998Diff` (🧬️schema/🔺️diff): minLength on `tankShellAssessments.inserted.[].row.id`, `tankShellAssessments.inserted.[].row.sections.[].id`, `tankShellAssessments.inserted.[].row.tankId`, `tankShellAssessments.modified.[].patch.sections.[].id`
- `En1998TankShellAssessmentDelta` (🧬️schema/🔺️diff): minLength on `inserted.[].row.id`, `inserted.[].row.sections.[].id`, `inserted.[].row.tankId`, `modified.[].patch.sections.[].id`
- `En1998TankShellAssessmentInsertion` (🧬️schema/🔺️diff): minLength on `row.id`, `row.sections.[].id`, `row.tankId`
- `En1998TankShellAssessmentModification` (🧬️schema/🔺️diff): minLength on `patch.sections.[].id`
- `En1998TankShellAssessmentPatch` (🧬️schema/🔺️diff): minLength on `sections.[].id`
- `DocumentTankShellSection` (🧬️schema/🧬️mutations/🛢️document-tank-shell-section/🧬️schema): minLength on `assessmentId`, `section.id`
- `OpenTankShellAssessment` (🧬️schema/🧬️mutations/🛢️open-tank-shell-assessment/🧬️schema): exclusiveMinimum on `assessment.heightM`
- `OpenTankShellAssessment` (🧬️schema/🧬️mutations/🛢️open-tank-shell-assessment/🧬️schema): minLength on `assessment.id`, `assessment.tankId`
- `OpenTankShellAssessment` (🧬️schema/🧬️mutations/🛢️open-tank-shell-assessment/🧬️schema): pattern on `assessment.scope`
- `RecordTankShellBasis` (🧬️schema/🧬️mutations/🛢️record-tank-shell-basis/🧬️schema): minLength on `assessmentId`, `tankId`
- `RecordTankShellRosterEvidence` (🧬️schema/🧬️mutations/🛢️record-tank-shell-roster-evidence/🧬️schema): minLength on `assessmentId`
- `WithdrawTankShellAssessment` (🧬️schema/🧬️mutations/🛢️withdraw-tank-shell-assessment/🧬️schema): minLength on `assessmentId`
- `WithdrawTankShellSection` (🧬️schema/🧬️mutations/🛢️withdraw-tank-shell-section/🧬️schema): minLength on `assessmentId`, `sectionId`
- `En1998Artifact` (🧬️schema): minLength on `tankShellAssessments.[].id`, `tankShellAssessments.[].sections.[].id`, `tankShellAssessments.[].tankId`
- `En1998TankShellAssessment` (🧬️schema): minLength on `id`, `sections.[].id`, `tankId`
- `En1998TankShellSection` (🧬️schema): minLength on `id`

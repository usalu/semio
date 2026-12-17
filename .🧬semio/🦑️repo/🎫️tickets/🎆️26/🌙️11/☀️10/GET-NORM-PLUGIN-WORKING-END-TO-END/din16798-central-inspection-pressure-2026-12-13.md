# DIN EN 16798 Central Inspection Pressure

The September 2019 German edition adopts EN 16798-17:2017. The public SmartLivingEPC reproduction of the inspection-report contents identifies upstream and downstream readings at the air handling unit and air filter for central systems under Method 1, with §6.4.2.3 as the source. It marks this report item inapplicable to Method 2. [DIN edition](https://www.dinmedia.de/en/standard/din-en-16798-17/307217372) · [SmartLivingEPC report table, page 96](https://www.smartlivingepc.eu/en/Project%20Results%20%20Documents/Deliverables/D2.1.pdf#page=96)

The record keeps separate signed gauge readings in Pa with a common Method 1 measurement and operating-point reference. The report can disclose signed downstream-minus-upstream change as a derived value. The sign is preserved for either direction. A pressure change needs a finite pair and a cited common test basis. A partial record is unverified. These rows document measurement evidence. Evaluating applicable limits, filter condition and full inspection remains separate.

## Tests at 05:51 UTC

The common neutral pressure fixture passed in isolated Rust and independent SQLite, including negative gauge, reverse sign, documented zero, incomplete pairs, non-finite readings and overflow. The same run parsed the five report and renderer sources. `20261213T054858240Z-51584-zrjlrr`

The full TypeScript wire and SQLite suite passed 40 cases and 233 assertions, including exact pressure IEEE words. `20261213T055034281Z-53144-g84j3x` The six native owner sources parsed. Full native execution remains pending.

The bilingual mounted inspection cases now cover entering both component pairs and selecting their report findings alongside site sampling. Registered static tests passed 24 cases and 272 assertions. `20261213T054955220Z-52535-s3qyq1` The exact signed browser cohort remains absent.

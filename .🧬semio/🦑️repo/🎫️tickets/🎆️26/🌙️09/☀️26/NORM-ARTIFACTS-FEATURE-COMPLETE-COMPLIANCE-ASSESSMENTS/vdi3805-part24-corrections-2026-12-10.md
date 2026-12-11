# VDI 3805 Part 24 Corrections

The [VDI Part 24:2019-04 preview](https://www.vdi.de/fileadmin/pages/vdi_de/redakteure/richtlinien/inhaltsverzeichnisse/3023098.pdf#page=2) identifies actuators and accessories and explicitly cites VDI 3805 Part 1:2011-10 and VDI 4700 Part 1:2015-10. The [official October 2020 corrections](https://www.vdi3805.eu/fileadmin/user_upload/vdi3805/vdi_3805_24_stellantriebe_102020.pdf) contain 24-0001 through 24-0005, all effective 2020-10-01. The [December 2026 VDI listing](https://www.vdi.de/mitgliedschaft/vdi-richtlinien/details/vdi-3805-blatt-24-produktdatenaustausch-in-der-technischen-gebaeudeausruestung-stellantriebe-fuer-tga-komponenten-1) is a draft with objection deadline 2027-02-28. The correction document states its corrections expire when a new final edition replaces the base, not on publication of a draft.

Corrections 0001–0004 add text descriptions when their listed source index exceeds 99. The ordered trigger → description positions are:

- 710.12: 4 → 11, 5 → 12 (connection descriptions).
- 710.02: 11 → 21, 12 → 22 (rotation limitation and direction).
- 710.03: 4 → 26, 8 → 27, 9 → 28, 10 → 29, 11 → 30, 12 → 31 (signal, bus, sensor and address descriptions).
- 710.04: 4 → 10, 5 → 11, 9 → 12 (emergency and safety positions).

Correction 0005 renames 970.01 connection codes AD to ADP and MA to MSA. Its text does not identify a field position or enumerate the complete connection code list. The correction tables do not by themselves establish the base index domains, exact record arity, forbidden descriptions for ≤99, or the absence of other valid connection codes. Missing or malformed trigger data therefore needs distinct treatment from a demonstrated conditional violation.

The current registry correctly identifies Part 24:2019-04 and Part 1:2011-10. `sheet-checks/🦀️.rs` currently emits an unverified sheet-record finding for 24; `check-evidence/🦀️.rs` groups it with airflow requirements and bounds, which are not established by this actuator correction. The top-level correction registry has a generic 2015 Part 24 overlay rather than the five sourced 2020 corrections. No product code was changed.

## Implementation and verification

The dated registry now identifies all five October 2020 corrections. The Part 24 assessment emits record-specific results for the four description rules and points to base-edition pages 18, 20, 23 and 30. A result assesses the descriptions for the custom indices it can identify. An absent, malformed or standard index supplies no evidence for that condition. The sheet-wide finding remains unverified because the complete base record definitions are required.

The English and German actuator overview groups the sheet scope and the five corrections. The connection-code row identifies AD to ADP and MA to MSA and explains why validating the field still requires the base record definition.

The 22-case TSV covers correction timing, the threshold of 99, all 13 description positions, unknown trigger data and the unresolved connection record. A witness compiled the production Rust field rules and returned the same expected result as independent SQLite queries for every case. The public-report regression target is discoverable via `repo test-file --dry-run`. The native app-surface test was still live in capacity admission. The catalogue schema and generated Rust check covered all 15 standards, including 77 VDI trace rows across 11 sections. [Official Part 24 corrections](https://www.vdi3805.eu/fileadmin/user_upload/vdi3805/vdi_3805_24_stellantriebe_102020.pdf)

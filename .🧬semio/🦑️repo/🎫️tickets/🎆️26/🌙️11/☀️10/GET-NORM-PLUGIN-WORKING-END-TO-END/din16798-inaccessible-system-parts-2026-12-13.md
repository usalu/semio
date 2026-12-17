# DIN EN 16798-17 inaccessible system parts

[SmartLivingEPC D2.1, Table 17, PDF p. 95](https://www.smartlivingepc.eu/en/Project%20Results%20%20Documents/Deliverables/D2.1.pdf#page=95) records the parts of the system that could not be inspected and evidence explaining why inaccessible parts could not be checked, citing §5.4 and marking both Methods 1 and 2. Existing VE-28 is limited to distribution and exhaust scope; it cannot represent all inaccessible system parts. A complete inspection or physical defect must not be inferred from an access limitation.

The bounded owner records state, inspected scope or inaccessible components, reasons for a limitation, and inspection reference. An explicit no-limitations observation remains scoped to what was inspected; an identified limitation requires its affected parts, reason and reference. Unknown or partial evidence remains unverified. Both methods share this record.

## Verification

VE-44 provides the shared-method report and bilingual Properties group with typed wire and SQLite owner. Neutral cases cover both methods, missing reason/reference, explicit absence and unknown status. Independent Bun SQLite/schema tests pass 50 tests and 300 assertions (`20261213T071430047Z-89394-o9hr3y`); the all-family trace verifier passes with 44 DIN16798 rows (`20261213T071430018Z-89392-0tm6vh`). The staged bilingual hosted scenario transpiles (`20261213T071430047Z-89393-l23llw`), and the static inspection overview test passes 25 assertions (`20261213T071457765Z-89950-mlk9zd`). Native report tests and the mounted hosted scenario are staged but have not run; no Cargo build was started.

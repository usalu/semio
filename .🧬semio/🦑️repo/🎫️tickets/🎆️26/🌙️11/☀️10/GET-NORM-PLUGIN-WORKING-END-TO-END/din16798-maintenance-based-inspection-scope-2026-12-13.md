# DIN EN 16798-17 maintenance-based inspection scope

[SmartLivingEPC D2.1, Table 17, PDF p. 95](https://www.smartlivingepc.eu/en/Project%20Results%20%20Documents/Deliverables/D2.1.pdf#page=95) includes aspects simplified or reduced on clear evidence of a good maintenance program, citing §§6.4.1.1 and 7.4.2 for both inspection methods. Current filter service records document filter history but do not identify an inspection-scope reduction or its basis. This record captures the inspector's documented decision; it does not determine whether reduction is permitted or whether the maintenance program is sufficient.

The bounded owner records decision state, affected scope or scope without reduction, maintenance evidence for a reduction, and source reference. Unknown or partial records remain unverified; explicitly no reduction is informational within the described scope.

## Verification

VE-45 owns the documented scope decision for either method, with neutral cases for both methods, missing evidence/reference, explicit no reduction and unknown state. The independent SQLite and schema suite passes 51 tests with 308 assertions (`20261213T071905295Z-94678-vaynhw`); the all-family trace verifier passes DIN16798 45 rows (`20261213T071905282Z-94680-3d3uw4`). The staged bilingual hosted scenario transpiles (`20261213T071905299Z-94679-me3gpc`), and the static overview test passes 27 assertions (`20261213T071927894Z-95229-3htnzn`). The Properties group count is 15 plus the record and remove rows; the shared UI fixed-list budget is 32. Native report tests and the mounted hosted scenario are staged but have not run; no Cargo build was started.

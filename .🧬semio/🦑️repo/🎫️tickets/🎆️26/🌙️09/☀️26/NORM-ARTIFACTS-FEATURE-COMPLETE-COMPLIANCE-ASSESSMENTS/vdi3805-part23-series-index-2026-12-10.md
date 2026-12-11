# VDI 3805 Part 23 series index correction

[Correction 23-0004, page 5](https://www.vdi3805.eu/fileadmin/user_upload/vdi3805/vdi_3805_23_wohnungslueftungsgeraete_062026.pdf) applies to Part 23:2019-03 from 2026-06-01. It replaces the prior equipment-type indexing in record 110 with manufacturer-specific series and says not to use indices 1 through 10. Correction 23-0005 changes the product-structure label from equipment type to series. The correction does not state a complete 110 field table or permitted index domain, so the new check only assesses the record family and retirement of those indices. It does not claim that all other indices or a complete record are valid. The whole sheet remains unverified.

The native parser keeps record 110 in the product records; the Part 23 dispatcher reports the check under section 5.2.1 using the existing correction-date gate. The fixture `vdi3805-part23-correction-cases.tsv` covers both date boundaries, indices 1, 10 and 11, missing index and mismatched family. The production decision function and independent SQLite evaluation matched all 25 fixture cases, including 19 existing cases. A report integration test exercises the date gate, failed and passing outcomes and retained unverified sheet status. Native test execution status is reported separately.

`repo test-file` could not discover the unit file as a Cargo test target and ran no tests. The file is included by the inferences-laws crate; `repo test-rust` identified the single target and was started separately.

The `VD-23-110` trace row identifies only this dated index restriction and is grouped under ventilation record corrections. VDI trace schema/source verification and the generated Rust twin comparison both passed.
The exact laws test remained queued through capacity and unrelated edit-health waits, then entered snapshot preparation; it was cancelled without a result. Report integration therefore remains unverified.

## Replica repair

The replica conflict listing records lost writes at 16:49 on the VDI trace and sheet-check files, including structure conflicts for the ventilation-field module (`0a215e91e296`) and dispatcher (`0d568704cda0`), and trace conflicts (`395182ea3fea`, `9735536e2a35`). The live files had lost the 110 check and trace. The rule, section 5.2.1 routing, report integration test and trace were restored without replacing the surrounding files. The trace now has 46 items and its sections and generated Rust twin agree.

The existing fixture was rerun against the restored Rust function and independently against SQLite: all 25 cases matched. The `repo capacity run` wrapper stalled, so the same verifier was executed with the native Rust compiler as fallback. The focused `repo test-rust` invocation also stalled without output and was cancelled; report integration remains unverified. JSON Schema validation was unavailable in the system Python because `jsonschema` is not installed.

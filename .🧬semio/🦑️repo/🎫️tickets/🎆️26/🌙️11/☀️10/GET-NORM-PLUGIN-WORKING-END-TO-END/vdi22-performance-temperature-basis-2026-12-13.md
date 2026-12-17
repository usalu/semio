# VDI 3805 Part 22 performance temperature basis

[VDI confirms](https://www.vdi.de/mitgliedschaft/vdi-richtlinien/details/vdi-3805-blatt-22-produktdatenaustausch-in-der-technischen-gebaeudeausruestung-waermepumpen) the published Part 22 is 2019-03. [BDH correction 22-0004](https://www.vdi3805.eu/fileadmin/user_upload/vdi3805/vdi_3805_22_waermepumpe_012026.pdf#page=9), effective 2022-01-01, identifies field 4 of record 710.09 as flow temperature for fluid systems or indoor-unit inlet air temperature for air systems. Existing record checks validate selected fields but do not disclose the distinction.

The report emits a bilingual UnverifiedBasis explanation when the current Part 22 profile, valid as-of date, matching native record marker and populated field 4 are present. It neither guesses system type nor evaluates the value, performance or entire sheet; source records are unchanged. Trace `VD-22-71009-TEMPERATURE` records this separate disclosure.

A test-first neutral 12-row report fixture covers valid dates, wrong sheet and family, mismatched native marker, absent or legacy edition, invalid months, empty field and absent record, including source preservation. The independent SQLite oracle passed all 12 in `20261213T054651113Z-48765-6ud4vo`. Production and report-test Rust sources parsed using the managed toolchain formatter in `20261213T054724563Z-49116-arqxfl`. The native report test remains unrun while the shared Cargo lane is in use.

The full spec-trace verifier `20261213T054724569Z-49117-6q9zkq` confirmed VDI 142 rows but exited 1 because the independently owned DIN 16798 Rust twin was stale during a concurrent trace write. That owner was notified; no unrelated trace was edited.

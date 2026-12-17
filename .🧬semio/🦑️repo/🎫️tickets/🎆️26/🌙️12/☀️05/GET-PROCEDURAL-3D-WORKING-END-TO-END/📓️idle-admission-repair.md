# Idle Admission Repair

The TypeScript idle owner lacked the schema-backed policy, admission plan and image reclaim verdict/reason exports used by the single-collector lease and runner. These now follow the existing Rust policy and the authored JSON schema. The focused Bun suite passed five tests and 86 assertions, including all 32 independent Python verdict cases and bilingual reasons. The single-collector lease and admission suite passed six tests and 27 assertions. Scoped TypeScript checking of the repaired owner passed. A broader ad-hoc check omitted the repository's TypeScript extension flag and is not a valid broader verdict.

Receipts: admission suite `20261216T144430258Z-66320-n5273u`; single-collector suite `20261216T144555410Z-67507-cfjwxo`; scoped TypeScript `20261216T144500475Z-66830-8fwz7p`.

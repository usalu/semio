# Contribution notice linkage

Release receipt 20261227T031624585Z-15566-ya3k5g reported the unresolved import from ShellHost contributions-refresh to ShellHelpers contributions/notice.ts. Repository searches found the caller and contributions publisher but no authored definition of contributionFailureNoticeV1. The publisher owns the structured outcomes; the ShellHost call supplies the current effect-owner and instance-retirement guard, current UI locale, and parsed guest refusal.

Implemented the missing helper at that exact import path. A non-failure or stale receiver yields no notice; a current failure yields English or German text, retaining the guest refusal code and message when available, otherwise the publisher reason under contributions.failed. The existing caller displays the notice as an error. No mode-tools changes were made.

Validation: red receipt 20261227T031841713Z-50421-leilrv failed on the missing module. Green receipt 20261227T031935952Z-65502-b742bd: 6 tests passed, including neutral JSON scenarios, Ajv schema validation, and independent i18next interpolation output comparison. Receipt 20261227T031957423Z-71190-m5dzlf confirms the caller relative import resolves to the new file and paths are within 256 characters. No broad release build was run.

Files: contributions/notice.ts, notice.test.ts, notice-cases.json, notice-cases.schema.json; this report.

The notice now takes the generated shell locale type and an exhaustive explicit label table for English and German. The same six focused cases and both independent oracles passed after this change (`20261227T032406975Z-2921-e6wr6a`).

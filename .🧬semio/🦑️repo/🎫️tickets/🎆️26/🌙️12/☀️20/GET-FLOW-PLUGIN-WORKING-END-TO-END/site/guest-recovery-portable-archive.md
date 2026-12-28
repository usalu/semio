# Guest recovery and portable archive

The recorded renderer run 20261227T000206271Z-3379-xbm1hs had six failures: two missing openArchiveTransferV1 and four missing publishArchiveTransferV1 from a stale byte-files mock. The current live implementation has since moved to the canonical SPR portable archive and copyAppDocumentArchive APIs. The fixture now partially mocks only the byte-file store and exercises the real portable staging, opening, content-tree restoration and copy path. Its existing SQLite successor oracle and attachment custody assertions remain.

After adapting the fixture, run 20261227T013329312Z-40180-dc5n1i exposed a separate real failure: an exception after onPublished escaped publishOpenedProgram before its caller learned that publication succeeded, so the caller destroyed the adopted instance and released its attachments. The publication boundary now logs a post-publication error and returns the successful publication; failures before publication still propagate and trigger rollback. The fixture asserts retained attachment, live instance, success notice and logged error, and retains the pre-publication rollback check.

Focused existing Vitest route through repo tools exec --light, using the ticket single-suite config: run 20261227T013503760Z-42812-20489t passed all 9 tests. This is a renderer fixture result, not a site build or Flow product acceptance. No promotion or restart was performed.

Changed files:
- renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚑️guest-recovery/🧪️tests/🔁️notice-retry/🟦️.tsx
- renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx

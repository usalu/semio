# Archive handoff audit

Current `ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx:175–213,248–293` uses the existing `🫧️byte-files` transport: export publishes the encoded document and referenced bytes; import opens that transport, decodes and loads a new app, stages attachments, then publishes. No broken current import was identified in this bounded trace.

The nearest transport tests are `📤️document-transfer-tabs/🫧️byte-files/🧪️tests/🟦️.test.ts:51,69` (schema layout, restore, corruption and cancellation). `🚑️guest-recovery/🧪️tests/🔁️notice-retry/🟦️.tsx:118–203` exercises the actual scope export/import and attachment publication and rollback. These tests do not establish bilingual Flow browser acceptance; that remains a separate candidate gate. No build or test was run in this audit.

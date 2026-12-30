# Backbone close wire recovery

The Canvas staging failure referenced the missing `🧰️framework/🔨️modules/🛰️backbone/📨️worker-messages/🛑️close-receipt/🟦️.ts`. The supported local replica restore reported the deleted file and its retained blob, and restored it without a collision. Its referenced `🧬️schema/🔣️.json` was likewise absent and restored from the replica without a collision. Both are recovered authored content, not synthesized receipts.

The schema requires nonempty document, client and request identities, permits a nonempty optional space identity, and restricts receipt status to ready, unsaved or stale. The actual worker-wire module imports successfully. A new language-neutral fixture and focused TypeScript test compare the restored validator to Ajv and exercise the real request and response wire encoders and decoders: one test and 27 assertions passed. No Canvas graph or production staging was run.

# Funded Retirement Intent

Implemented the intent schema, original-allocation and creator witness validation, recoverable no-clobber publication, pending transition recovery, durable absence transition and checked terminal removal in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪦️funded-retirement/📓️intent/🟦️.ts` and `🔣️schema.json`. Focused `🧪️tests/🟦️.test.ts` verifies interrupted publication, linked pending recovery, prepared-to-absent recovery and refusal of mismatched completion.

Focused Bun test passed. Typecheck reported the shared claim schema lacks `RecoveredWitness`, which is already referenced by the creator claim provider as well as this implementation; its owner must add that definition. The source snapshot used for this typecheck preceded the later intent schema addition.

The creator claim owner added `RecoveredWitness`. The focused Bun test now exercises a non-null witness and passes all eight assertions; TypeScript transpilation of intent and roster succeeds. A full targeted semantic typecheck is pending.

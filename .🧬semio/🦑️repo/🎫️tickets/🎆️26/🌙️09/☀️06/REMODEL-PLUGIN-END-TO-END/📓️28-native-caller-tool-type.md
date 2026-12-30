# Native orchestration tool type

The strict exec-input guard compared the validated caller tool to `semio`, but `NativeOrchestrationCallerV1` incorrectly narrowed its optional tool to `nx | bazel`. The build caller schema requires a bounded lowercase tool string; the native caller schema also permits the tool-less form. The actual issuer creates `semio` callers. The interface now says `tool?: string`, matching the two already validated forms; no parser, role, Original or authorization guard changed.

The new strict type witness initially failed TS2322 when assigning the real issued build caller to the projected caller type. Its runtime test issued `semio`, `nx`, and `bazel`, read the real authority, and checked malformed tools are refused. Ajv validated the schema independently and SQLite checked the tool pattern: 1 test passed with 21 assertions. Scoped TypeScript confirmation is reported separately after completion; the full transitive tree may still contain unrelated diagnostics.

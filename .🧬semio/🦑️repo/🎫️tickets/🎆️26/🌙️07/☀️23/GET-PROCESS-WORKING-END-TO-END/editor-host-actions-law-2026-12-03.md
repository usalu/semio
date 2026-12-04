# Editor Host Action Law

The registry-backed Process3d Editor now dispatches valid `blur`, `captureLost` and `retiring` host events, rejects `unknown` with `hostEvent.invalid`, and checks that document snapshot and history remain unchanged. The same mounted Editor dispatches and settles `noteShellCommand`, checks English and German history labels, and verifies the document snapshot remains unchanged. The input and expected outcomes are stored as language-neutral JSON and validated against a JSON Schema with Ajv.

The independent Bun test passed (one test, three assertions). The Rust law is in `process3d_interaction_behavior`, named `editor_host_events_and_shell_note_settle_without_document_mutation`; its managed execution remains pending.

The live managed verifier is `full-d1203-editor-host-actions`, PID 46945, tool session 80146. It waits for the already-owned interaction target to leave its first receipt, then selects this law under locked Cargo on a fresh snapshot through the shared compiler store. Its terminal report requires one exact passing law and one root source snapshot. No Rust verdict has been emitted.

The combined locked managed verifier is `full-d1203-editor-action-laws`, PID 79361, session 58494. It replaces the host-only watcher before any Cargo startup and will verify both integration targets and all three exact named laws on one snapshot. The independent dry plan and eight receipt checks passed. Managed Rust execution is pending.

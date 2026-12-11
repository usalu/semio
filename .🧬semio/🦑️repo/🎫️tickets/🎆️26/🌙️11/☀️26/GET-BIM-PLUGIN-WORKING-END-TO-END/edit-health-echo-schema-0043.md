# Edit Health Echo Schema

Run `20261210T003928670Z-61771-49cxov` failed during module loading because `tiersSchema.definitions.EchoRevertPolicy` was undefined. Both the TypeScript tiers consumer and Rust `echo_revert_window_seconds` still use this policy; the Rust shared-vector test expects 120 seconds. It is an active contract, not an obsolete consumer.

At this later inspection the live schema already contained `definitions.EchoRevertPolicy.const.windowSeconds: 120`; its SHA-256 was `18ca12b30c953d2a6dfb2a77bede9099e1a375300a58d499eb5a220a93baa44e`, with mtime 16:43:13 Pacific, after the 00:39 UTC failed run. Live tiers TypeScript SHA-256 was `10b1e0cdf423cb8d5832dcaf1f8aa494e2b2a678ac86842db0b7828f272e9329`. The held `62431105116a` schema lacks that definition and hashes to `c7434c6853254d2ba5e9b2fb47c78f91b310a41f80b3118438a92e29601f9a6c`. This is evidence of a concurrent schema update, not proof which owner wrote it or that a full regression now passes. No field was edited.

Repeat the failing test through `repo tools exec --light bun -- test --test-name-pattern 'edit health sizes the TypeScript lane from the learned typecheck gate'` with the original edit-health test file, then run the relevant complete tiers and edit-health tests. Use fresh captured inputs and check the reported hashes because the shared tree is changing.

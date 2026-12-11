# Fleet Published Heads

The fleet workers native reader calls `stream_with_published_heads`, which calls `read_published_heads` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🌊️backlog/⌛️lag/🦀️.rs`. At line 100 that function unwraps `NativeReplicaHeadPolicy.const.maximumInputBytes` in the embedded compact fleet status schema. The source schema contains this definition and `NativeReplicaHeadRequest`, but the runtime subset and its generator omitted both. Thus the missing policy causes the observed `Option::unwrap()` panic before the request is read; the next access would also fail without the request definition.

The generator and compact runtime schema now carry both source definitions. A neutral JSON fixture covers empty, valid, duplicate, and malformed origin lists. The Rust regression calls the real published-head reader; the fleet runtime test compares the embedded definitions to their source and validates the same fixture independently using Ajv. `repo tools exec --light bun` confirmed the Ajv oracle passes all four cases.

The first `repo test-file` run recorded four passing prior tests and one fixture-loading failure: its isolated source snapshot omitted a dynamic file read. The test was changed to a static fixture import for the runner to discover; the repeat passed all five tests against an unchanged source snapshot (257 assertions). No production binary rebuild was started, so the existing binary remains unverified against the fix.

The Rust regression and the rebuilt fleet status binary were not executed because this task forbids a heavy production rebuild.

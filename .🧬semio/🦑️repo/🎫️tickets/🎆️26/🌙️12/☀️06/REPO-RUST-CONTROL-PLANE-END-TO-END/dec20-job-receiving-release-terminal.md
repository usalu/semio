# Receiving compile failure in the corrected release cut

Run `20261220T070337525Z-90054-v8h4ki` sealed cut `c1a63edfdad7`, passed the graph and source gate at 587 of 587 workspace units and produced a 626-unit artifact plan. It ended with status 1 after 461.060 seconds. The first compiler failure is Rust E0004 in `semio-framework-job-receiving`, under `🧵️job/🛬️receiving/🎟️state/🦀️.rs:49`. Its match omits the `OriginalReceivingOperation::ReceiveScoped` constructor declared in `🎟️work/🦀️.rs:71`.

The sealed and first observed live state and work files matched byte-for-byte, with SHA-256 prefixes `a1ad06f356043129` and `91d11731abfa871e`. A related observed-context module still constructs the removed `ReceiveWithWorkValue` and `ReceiveObserved` variants. The receiving owner is addressing the match and all three call sites together while preserving funded decoding, progress, observation and cancellation.

The artifact phase recorded 270 local restores in 18.777 seconds, five fleet restores in 1.750 seconds, and 15 compiled and published outputs. That reuse reached the next Rust issue after minutes instead of repeating the cold dependency compile. Signed installation remains pending.

The corrected receiving state hashes to `5ab7fc2b214a0030d9740ba6a30144152fa5b4ba2382f56f2681b41d6858af6e` and the corrected observed context hashes to `066e76f605dd893d661269d81310069120606c38a1f53dac1e3da7eeab2a8feb`. A pinned Rust metadata-only check of the actual receiving crate using the same retained dependency artifacts reproduced the exact sealed E0004 and passed the repaired source. Mixed retained context dependencies could not establish the context's own native result. The authenticated managed retry moved into implementation-source preparation at 07:16 UTC.

The observed module compiles in `semio-framework-job-context-step`, which the job-context facade consumes. Its final source digest `82e6127fe007b960838b82c4b7a570d7747962e0af3a4b03276a66e9c4cfe96e` includes the testkit bridge. The production scoped call logic is the same as in the earlier observer digest.

The replacement sealed `55eb3f3b2270` in 68 seconds and included the exact receiving and final context digests, the reconciled workspace lock and corrected CLI runtime. The signed compiler and installed verification remain pending.

The real replacement compiler passed the repaired receiving crate at 07:20:37 UTC. The owned artifact session `q7166ce` published unit key `25f4bdc82e2eb8…` after a 3.799-second local compile with 143,720,448 bytes of peak resident memory. The context-step unit and signed artifact remain under verification.

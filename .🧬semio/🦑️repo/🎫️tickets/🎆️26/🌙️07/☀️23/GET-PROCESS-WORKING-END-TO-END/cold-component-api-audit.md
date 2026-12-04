# Cold Component API Audit

The Process and GIS cold component tests now initialize `ActionInvocation.expected_document_revision` to `None`, the existing optional convention when no document revision is exposed. Their terminal cold-pair ingress handles `Loading` by issuing up to 256 `Wake` turns, requiring the same terminal cursor until `Applied`. Existing stale authority and patch assertions remain.

The retained surface now applies the actual owner returned by `UiTurnPatchTransportLease::take_owner`, before retiring it. Both tests verify one delivered patch and reject duplicate checkout of its token. `UiTurnPatches::iter` exposes the delivered patch by borrow; the owner is still closed through its existing retirement loop.

## Envelope retirement driver

Both tests use the shared bounded helper `🌎️hub/🧩️compositions/🧪️tests/♻️cold-retirement/🦀️.rs`, which runs each close with public `AuthoringWallet`, using the actual GIS editor fixture as the model. The envelope reports one work unit while live, but its genesis child can require four for `SharedOriginalStorage` source admission; the helper therefore funds at least 4096 work per turn, as that GIS fixture does. The GIS fixture also uses a one-item grant. The helper supplies the quoted demand with at least the body copy bound, 1 MiB capacity and release and depth 64, and bounds the number of turns. `RetirementPollExit::resume` may propagate a pending child; following the GIS fixture, the helper treats pending as a test failure rather than claiming completion or performing an invalid new invocation. Generic asynchronous retirement recovery remains outside this fixture.

A claimed receipt with no performed work is legal: `OriginalWorkState::claim_performed_for_action` accepts the zero-work receipt and `OriginalEffectRun::finish` cancels the action if no work was seen. `AuthoringWallet` owns that sequence. These conclusions are source inspection only; the two concrete complete fixture lifecycles have not been executed.

Both `create_document_envelope` calls now pass the canonical `ArtifactPackGenesisProducer` required by the current five-argument signature. The production printer accepts the envelope through its `Deref` to `ArtifactEnvelopeOwners`. `WasmtimeRuntime::new` is async and takes the `fn() -> Option<u64>` clock used by both tests; this audit did not execute a Windows build.

## Verification

`verify-cold-pair-continuation.py` checks language-neutral continuation and retirement vectors with a separate Python oracle and checks both source contracts. The transport-order check failed against the earlier source and passed after the handoff change. This is a static/source check, not execution of Rust or proof of the whole lifecycle. No Cargo build was started in this audit.

# Native Original Replay Consumer Contract

The native invocation field decoder is now factored into `fold_invocation_frame` and used by ordinary correlated dispatch. The sequence check and effect transfer remain in its caller; an uncorrelated frame cannot satisfy a caller and a refused invocation retains its effects. The existing language-neutral reserved-verb fixture drives both the Rust and TypeScript laws; a Rust regression checks unrelated sequences and refusal custody. This factoring does not deliver replay results.

## Observed boundaries

Paths are relative to the renderer engine.

- `🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🏗️pool-construction-and-product-replay/🦀️.rs:213,223` are original claim turns. Lines 175 and 196 are verification profile turns; their results must not enter the user-visible consumer.
- The explicit client advance and idle pool worker discard successful outcomes. The latter runs without a dispatch. The existing Shell publication pump accepts fault, history and scope only, so it cannot consume effects, typed pages or terminal frames.
- `invocation_from_frames` requires a correlated invocation. The shared field fold can be reused for uncorrelated frames only after adding a separate consumer that preserves all other frames and typed pages; an effects-only turn cannot be presented as a correlated invocation.
- `🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/📨️command-dispatch/📨️dispatch-app-switch/🦀️.rs:139` applies history, interaction output, Navigate, ReplayShellCommand, host effects, mutations and refresh using an `ActiveSession`. Factor its common application for an asynchronous replay consumer. Calling only queue_host_effects loses Navigate and ReplayShellCommand.
- `📦️kernel-runtime/🏊️kernel-pool/🚀️turn-dispatch-and-pool-runner/🦀️.rs:304` schedules typed-page acknowledgments before the outcome exits the kernel turn. Capacity must be reserved before that turn; after acknowledgement a dropped result cannot be recovered.

## Required handoff

1. Capture plugin, actor, instance, session activation identity and complete operation handle and generation at admission. Replacement sessions must not inherit an old activation. Destruction or cancellation retires the matching owner and retained pages.
2. Reserve a bounded outcome slot before each original turn; if unavailable, stop advancing that claim and allow other work. Cover both explicit and idle paths with the same owner. Do not mount the producer before a Shell consumer exists.
3. Transfer complete outcomes exactly once. Apply or explicitly retire every effect, frame, typed page and terminal before releasing ownership. Verification profile outcomes have a separate non-publishing disposition.
4. Decode selected uncorrelated frames with the shared field fold, preserve effects-only turns, and reject partial mutation pairs. Apply the full Shell invocation semantics, rechecking activation before asynchronous continuations. Retire stale owners.
5. For segmented downloads, carry activation and full operation handle through the host-effect queue and save selection. Pull bounded pages into the selected sink; validate handles and total and terminal lengths; cancel or retire the exact operation on failure or cancellation. The current download effect carries only content fields.
6. Test real original and verification turns, both advance paths, effects-only and frame-only results, interleaved activations, saturation, replacement, cancellation and terminal exactly once. Compare independent multi-page bytes in an injectable save sink. A standalone reservation model cannot establish production delivery.

`repo test-file --dry-run` resolved the Rust test to the full native bridge library cargo suite (15-minute execution budget, 2-hour preparation budget). No native build or test was run under the requested no-big-native-build constraint.

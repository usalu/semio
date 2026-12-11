# WGPU Split-Phase Command Transition

## Existing owner

ShellDetached in Shell/🎯️targets/🧊️wgpu/📥️staging/🫧️surfaces/🧵️shell-async-runners/🦀️.rs already owns a static future and exposes a one-shot answer to the frame pump; document opening and detached render use it. It is the right executor mechanism. ProgramBridgeEntry is Clone: browser clones its Rc-backed JS handle and native clones its KernelClient-backed handle; moving the cloned program, invocation and view into a detached future is structurally possible, subject to the native Send bound being compiled. dispatch_session_command_with_view currently selects and clones the program and session, computes invocation and live view, then awaits handle_command while holding the shell. Its apply_settled_session_command folds history, effects, mutations and refresh into the shell. Detached execution must retain this fold and the original input outcome rather than returning an applied result when it starts.

## Identity and transitions

The semantic fixture wgpu-split-phase-vectors.json specifies the expected externally visible outcomes; it is a proposal, not an executed conformance result. Before spawning, mint a non-reused host command owner and capture plugin, admitted package/component identity, instance, session/document authority, exact activation lease and causal order. Keep the invocation and view under that owner. The JS child records the AppChannel command sequence only after it has been minted, and associates a Started event solely with the exact accepted reply and the captured activation. Do not equate any of these values with the job ID.

| State | Input | Transition and obligations |
| --- | --- | --- |
| admitted | detached future starts | Keep command/input ownership and its causal position; normal following actor calls stay queued. No success is published. |
| admitted | exact accepted Started | Publish a non-lossy Started event containing owner token, sequence, operation ID and generation as canonical u64 strings. Reveal one indeterminate task after the normal delay only if owner remains current. |
| started | cancel control | Validate task, captured owner, activation, operation and generation; enqueue once beside that command, wake the captured activation, mark cancelling. Wake is not admission. |
| cancelling | acknowledged safe boundary | Deliver only the cancellation command in a bounded scoped lane; retain original actor ownership, all receipts and original effects. Route the cancellation reply solely to its own correlation. |
| started or cancelling | actual terminal | Deliver exactly once to the owning operation, retire its task; a late or duplicate cancel cannot reopen or override it. |
| any live state | owner replacement/retirement | Stop exposing its control and reject queued cancellation. Retain the original future and its accounting until returned; never fold old output or effects into the replacement. |
| any live state | detached response/fault | Take it once on a frame tick, validate full captured ownership, then apply the original history, effects and input outcome to the original owner or explicitly retire its custody. |

Normal frame pumps must remain runnable while the original command awaits; only the cancellation side lane may pass its in-flight actor call. In particular, returning Ok from dispatch immediately would falsely settle the current input and is not an acceptable split. A cancelled operation must still produce its own guest terminal.

## Required coordinated owners

1. Extend the WGPU JavaScript bridge and its Rust ProgramBridge publication schema with an exact owner-qualified Started event and an exact terminal event. Current takeOperationPublications collapses overflow to a resync notice and projects bigints to JS numbers, so these authority events need their own bounded, non-lossy string-u64 lane and refusal/acknowledgment; they cannot be dropped into that queue unchanged. Notify the frame runtime when admission is available.
2. Add a shell-owned detached command inventory and frame acceptance path, using ShellDetached for the future but retaining session and input ownership across ticks. Preserve causality and owner checks across session swaps, closing and errors. The frame pump currently reads publications only for the current primary session, so it must also service owned live detached commands without handing a retired session to its replacement.
3. Add a native TaskManager operation lane and localized label, delayed projection, and a task-id-to-captured-cancellation owner. ShellDocumentOpeningState currently rebuilds runtime_tasks from installs, native jobs and tool runs; WASM jobs are empty. Its cancel routing has no operation path. A row is not a cancellation owner by itself.
4. Add WGPU actor-ingress side custody: bounded cancellation queue bound to the exact activation, wakeTurn on enqueue, safe drain after command ingress ownership and typed/UI acknowledgements are clear, and explicit refusal of queued work on wake failure or retirement. The existing per-instance pendingTurnEffects buffer and performInvocation drain are shared; a nested side request must have its own correlated answer and a proven handoff for uncorrelated effects and original operation terminals. Do not append the cancellation Invocation to the original results.
5. Run the same fixture in a shell owner model and actual WGPU bridge/worker integration using an independent schema validator; prove no concurrent guest crossings, preserved receipt/page acknowledgements and exact effect ownership. Then run the published WGPU browser route with a live Tasks cancel.

## Scope decision

ShellDetached is reusable, but it does not supply the missing command owner, non-lossy identity publication, native task control, actor side lane or correlated effects. Those changes span the shell state, frame pump, ProgramBridge wire and WGPU ingress; implementing only a detached export command would either falsely settle input, leave cancellation queued, or risk old effects entering a replacement. No production source was changed in this investigation. The neutral fixture is an input for that coordinated implementation and has not been run as a test. No build was started.

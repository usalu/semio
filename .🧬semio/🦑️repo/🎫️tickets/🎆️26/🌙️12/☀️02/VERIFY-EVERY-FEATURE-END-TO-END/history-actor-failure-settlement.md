# History Actor Failure Settlement

## Reproduced sequence

In the existing-component FEM 3D baseline on port 6239, the rendered Name control showed the draft first. At 346.5 seconds the actor rejected History input 29 with the exact canonical operation comparison refusal. Accept 30 then failed with an authority refusal while the original phase was fenced. The visible band showed one accepted change and remained in replay. The evidence confirms the preview input reaches the failure before the Accept operation. Source `🗑️generated/fem3d-history-baseline-two-boards/probe-react-2026-12-03T22-32-54-en-s24-failure.json`.

## Ownership along the failure path

- The authored history driver propagates a refused preview as an actor error. Its replay driver maps the explicit `Faulted` step to `ReplayFaulted`, while a `Refused(error)` step carries its progress and returns a fault. These are separate transitions.
- The Rust actor stores a semantic failure in its original paid slot and refuses a second producer until that slot settles. The guest exports separate funded job close and failure publication/read/acknowledgement entry points.
- The exact served bridge has been fetched from the baseline URL in the diagnostic. Its native refusal path classifies the accounted semantic response as a typed error, returns the checked-out turn, rejects the request, and releases the turn mutex. It does not initiate job closure on this path. Its explicit dispose handler drives the existing close route and retains actor custody unless the close reports `sourceClosed`.
- The shell progress subscription logs the rejected refresh. The actor shard transport rejects its pending request. Neither path schedules source closure. The inspected default React and WGPU actor-trap callbacks are no-ops.
- The diagnostic establishes no independent close in the observed rejection sequence. It does not establish that no other caller can dispose the actor.

## Verification boundary

The normal History path requires receipt-bound replay on the rebuilt guest. Failure settlement needs a separate regression proving the original source is closed with its genuine receipts, the document stays intact, and the UI leaves its visible pending state. Confirm whether the native ABI permits retiring this typed failure without closing the enclosing actor. Use the existing domain outcome when a refusal can safely become a recoverable History result. Keep the custody fence until settlement is proven.

## Supported Poll failure retirement

The Core Owned ABI admits a failure reference from the original Poll epoch. Publication and acknowledgement drive the retained diagnostic projection and mark the exact cause accepted. They do not consume the cause by themselves. A following funded `CloseActorOutput` for a captured Poll failure invokes `close_accepted_failure_causes_step`, retires the original cause, and clears its origin before another producer can enter. The enclosing actor is kept by that Rust path. The default WIT failure publish/read/ack exports return UnsupportedOwner, despite being declared in the WIT schema.

The direct baseline and both managed preview servers expose a generated WIT-poll bridge without owned failure calls. File availability is not proof of which activation lane a managed document uses. The served direct bridge matches the current authored Poll catch. The scoped materialization test is active as session 42599 while the production Core Owned route is traced.

## Terminal Poll reporting and explicit close regression

The generated browser bridge now records the exact Error that represents an accounted semantic Poll failure for one activation. The worker reports terminal actor identity for that Error on the matching live turn or frame. WorkLimit and other errors retain their existing handling. Shard transport binds the marker to the original request's actor, activation generation, and live shard before exposing it on the caller's Error. Source ownership still follows normal paid retirement.

The expanded WIT-lowering suite passed eight tests with 68 assertions. The real generated worker, generated bridge, shard transport, and original source stock then passed the focused semantic-versus-WorkLimit regression with 16 assertions. The test verifies the caller sees the exact semantic marker, WorkLimit carries no marker, the source remains live until explicit host retirement, and the stock receives its close. The first direct invocation timed out and its exact test runner was stopped. The bounded retry reports the phase on failure and passed. The full combined bridge and succession run is active as session 35140.

Automatic recovery of a typed live document remains open. `disposeActivation` requires the existing instance and any captured return to finish retirement before releasing the actor. A worker-side close notification only reconciles source accounting and does not remove or mark a document pane. Calling generic dispose directly from the error handler would bypass the typed lifecycle. The two valid paths are a funded Core Owned Poll failure settlement while preserving the instance, or a terminal-instance retirement protocol with an explicit visible document fault.

## Combined browser actor regression

The full generated-worker succession and WIT-lowering run passed all 14 tests with 100 assertions. An initial run found the close-renewal test referenced a missing neutral context fixture. The fixture and its schema now define two paid close steps that cannot fit in one source stock. The repaired test proves succession between those steps and returns all source custody. The succession suite is registered in the Plugin Host original actor boundary source target. That project run is active as session 50066.

## Renderer delivery for background Poll failures

React's actual background drain published only SemioFaultError. The browser's accounted semantic Poll failure arrived as a plain Error, so the existing localized notice subscribers never saw it. The shard transport now keeps the validated error-to-activation relationship privately. A live lease can claim the first error from its exact activation for reporting. A copied marker, a different activation and a WorkLimit refusal cannot claim it. React publishes the notice through the owning instance's operation-fault fan-out. The notice leaves actual History state and guest custody under the existing owners.

The WGPU bridge previously queued a drain error without waking the frame pump. It now wakes the renderer when publication belongs to the same live actor activation and suppresses publication for a replaced owner. The new neutral fixture compares the live-owner decision against SQLite. The prior path failed the missing-wake check, and the repaired driver passed all three focused drain cases. The generated real-worker Poll regression failed before exact claim handling and passed with 22 assertions after the change.

Automatic recovery still requires paid guest settlement. WIT Poll records value_fault without the original failure origin, so the existing Core Owned exports cannot settle that refusal just because JCO exposes the same Core instance. The guest implementation is tracing the funded origin-capture and receipt boundary. WGPU must also preserve the distinction between an acknowledged output and an ambiguous transport refusal before any retry.

The full targeted rerun passed 42 tests with 273 assertions across the generated-worker succession, WGPU driver, and React fault-notice suites. Its first run exposed a stale React retirement fixture without the production unsolicited-effects lane. The fixture now uses the real lane constructor and verifies that releasing an instance removes its fault fan-out. The scoped Git whitespace check passed. The broad workspace check reported long paths under a concurrently maintained fleet ticket and whitespace in separate notes.

## Native validation and WIT recovery handoff

The combined FEM mutation run stopped before Cargo because the two packages resolve to separate workspaces. The two native mutation library tests were submitted separately with explicit workspace manifests and one compiler admission each.

The recovery draft did not supply a compilable dispatch implementation. Its prospective law remains the acceptance criterion: insufficient reserve leaves the original Poll producer untouched, success preserves the ordinary paid receipt, semantic failure binds source, entry, epoch and kind and fences reentry, and only the exact accepted failure can be closed under a paid receipt. An owned result placed in a local Option across loan restoration can drop if a failed restoration supersedes the callback result. The intended implementation must use preissued retained return custody or prove an equivalent invariant. The compile-breaking draft regression and its unused visibility change were removed from the live worktree. The renderer reporting fixes remain in place.

## Renderer queue retention and shared source reconciliation

The WGPU turn chain retained its last settled Promise for every open actor. The Promise could retain the returned UI payload or failure until a later turn or instance close. The turn now clears its chain entry in the settlement path when it still owns the entry. The SQLite-backed neutral cases prove order and exact successor custody across success and rejection, and the original test demonstrated the retained idle entry before the fix.

The current renderer sources included concurrent timer routing changes and lacked the earlier React and WGPU background failure delivery paths. The current patch preserves the timer changes, restores the exact React terminal-activation claim, and shares the current WGPU activation guard between timer dispatch and failure reporting. Actual React driver tests demonstrate that duplicate, stale and unmarked failures do not produce extra notices. WGPU tests check a positive wake and refusal after replacement or revocation.

The combined renderer and generated-worker rerun passed 51 tests with 320 assertions. Scoped whitespace verification passed. Automatic guest failure retirement and fresh served FEM replay are still pending.

## React command lane exception isolation

Cancellation can enter beside the current command through the actor's ingress boundary. A synchronous exception from such a callback escaped before its promise rejection handlers were installed. The regression reproduced the failure against the real command lane: the holder got the unrelated refusal and the beside-ingress caller had no settlement. The callback now settles its own promise for synchronous and asynchronous failure. The holder releases its ingress count even on an internal drain error, and exhausted per-actor queues and zero holders are removed. A subsequent beside-ingress item completes in the original order, and a call after the holder leaves sees an idle lane.

The combined actual React command ingress, actor timer and notice run passed 26 tests with 104 assertions. Current observation of the managed FEM command shows Cargo package-cache contention. The existing Bitmap publication and both FEM replay watchers are still live. The Grid 3D native compiler has progressed through the UI contract crates. These build observations establish no new runtime verdict.

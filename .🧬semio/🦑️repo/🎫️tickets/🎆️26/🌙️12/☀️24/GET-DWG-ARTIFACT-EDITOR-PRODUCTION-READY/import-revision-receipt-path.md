# Native import completion revision receipt path

The React guest currently has no authoritative completion identity receipt. No runtime source was changed in this investigation.

The paged transfer holds `serializeCommandIngressForActor` in `PluginRuntime/🚚️handle-turn-drive/🟦️.ts` (the `holdNaturalSourceLane` implementation), and `natural-source/🚪️runtime/🟦️.ts` settles its final turns in the held lane. The trusted identity is only available as `AppChannelClient.readDocumentIdentity`: `app-channel/🪪️document-reads/🟦️.ts` sends a correlated `ReadDocumentIdentity` command via the ledger. The React module loader enqueues channel commands through `runQueuedTurn`, which itself enters the same actor ingress serialization. Awaiting that identity call while holding the lane therefore waits on itself; calling it after the lane releases permits intervening mutation.

The contiguous `importAppMedia` in `PluginRuntime/🔗️channel-adapter/🟦️.ts` issues `mediaIn`, consumes its parked load effect and may issue `loadDocumentArchive` as a second channel operation. These calls are individually queued; an enclosing ingress hold around the existing APIs would likewise deadlock, and a read after either independently queued operation is not an exact completion witness.

A sound implementation needs an operation-scoped actor ingress transaction that executes the contiguous media command, any parked stepped archive load and their settlement, then executes a correlated identity query directly within that same retained ingress; the paged lane needs that same in-lane query after final settlement. It must preserve channel sequence/frame validation, activation and cancellation semantics, and report a receipt only for successful fresh-instance opens. A fresh-instance restriction alone does not prove that background turns cannot run. A subsequent read is unsuitable as an import receipt.

Focused verification should queue a mutation between completion and the outside archive read for each route, prove the receipt remains the pre-mutation identity, and prove no callback occurs on refusal, cancellation, load failure or retirement. Include a test that an in-lane query completes without re-entering the ingress queue.

## Archive as an alternative witness

The contiguous path can receive a parked `load-document` effect with parent pack and SPR; it passes these to the archive loader with an empty members array. The loader input could in principle be compared byte-for-byte with a later full archive, failing closed when load normalization changes bytes. However, `takeParkedEffectsV1` selects all effects of a tag from two shared per-instance maps. The carrier contains no import-operation token, and the handle does not enforce that only this fresh import can contribute to those carriers. The separately queued media and load operations also admit interleaving. The current payload therefore cannot be certified as the successful import’s exact output solely from this carrier. A safe archive receipt would need operation-owned effect attribution and successful-load binding, then exact whole-archive comparison; equal input alone cannot certify unobserved member handling.

The paged route’s accepted completion acknowledgement is scoped by loan, owner, sequence, extent and phase, but carries only its result and optional notice, not an archive, revision or identity. Observed turns are handed to settlement, which routes effects through the shared effect machinery; no operation-owned archive is returned by the lane. There is no equivalent authoritative archive snapshot available at this boundary.

## Correlation primitive and remaining actor transport

`readDocumentIdentityWithSenderV1` now shares the existing channel identity validation and accepts an injected command sender. It checks the correlated sequence, unique response, identity validity and instance owner. Its focused scheduler test holds the real actor ingress lane, queues a competing mutation, and supplies a direct test sender to establish that correlation completes before the mutation; it also checks foreign, missing and duplicate replies. This sender is a test double, not the actor transport.

The production paged path is deliberately not wired to this helper. The real `runQueuedTurn` command driver owns paging, backpressure, continuation, UI acknowledgement, typed-operation settlement, effect routing and reply promotion within its own ingress acquisition. It must be factored into a reusable already-serialized driver, sharing the channel request sequence and activation fence, before the held natural source lane can safely issue this query. The helper is not evidence that this infrastructure exists, nor a completion receipt.

## Paged owner channel

Paged instance opening previously bypassed the adapter’s channel registration, while identity and archive reads require that channel. The adapter now registers the fresh paged instance through its shared channel request sequence; refusal and cancellation retire it through the adapter. Duplicate instance IDs are refused without retiring the existing owner, and an instance that finishes opening after disposal is destroyed.

The repository-registered Bun test run over the natural source runtime and channel adapter passed 15 tests, including competing ingress, correlation, fresh channel, duplicate ownership, retirement and disposal during opening. The repo test-file and typecheck MCP calls each timed out after 300 seconds while waiting for capacity. The actor command transport and exact import receipt remain outstanding.

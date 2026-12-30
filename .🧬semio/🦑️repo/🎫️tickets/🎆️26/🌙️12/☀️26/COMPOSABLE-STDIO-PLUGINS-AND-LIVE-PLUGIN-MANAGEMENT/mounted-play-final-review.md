# Mounted Play gate review

`🌎️hub/🧪️tests/🔄️catalog-live/🌐️play/serve.ts` starts the supervisor without forwarding either outer cancellation or the readiness timeout to its `command` invocation. If start is blocked on admission, cancellation cannot interrupt that invocation; later wait and logs do use the composed signal. Pass the readiness signal into `serve start` while preserving owned cleanup.

The WGPU callback validates the issued Hub origin, stable scope, generation, exact module entries and group roster. The React callback drives only local accessible controls and fixed fixture anchors; it never verifies a Hub origin or generation. Thus it can pass independently of the isolated Hub even though the orchestration describes both checks as using the same publication. Add an authoritative React-visible join/generation witness if that claim is required.

`🔄️catalog-live/🟦️.ts` invokes mounted Play after the second `withRetainedMaterializedTrustedCatalogBundleV1` callback returns. The retained local source, module asset and phase scopes end with that callback (`🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts:54–56,98–102`). This does not by itself establish published Hub bytes are unavailable: distinguish durable publication from retained producer custody. If the test requires the latter during Play, perform mounted check inside that callback and use its phase signal.

The ticket follower `verify-live-hub-after-publication.ts` passes `--mounted-play` to the live Hub target. The supervisor wait command emits the ready record directly, matching the gate’s JSON parsing. Read-only inspection; no builds or product edits.

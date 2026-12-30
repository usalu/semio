# Browser WGPU contribution ingress audit

The projected bundle run 20261227T135133278Z-94022-svk1hx imports `prepareWgpuContributionsIngress` and `performPackedInvocation` but the owner modules export neither; renderer source contains only the imports and caller uses. This is an incomplete caller/callee change.

The existing `🎛️contributions-and-effects/🟦️.ts` size helper encodes the command and view but returns lengths only. Its owner can expose a preparation helper returning the command Pack and computed ingress size/pages together. The existing `🧾️typed-operations-and-handle/🟦️.ts` `performInvocation` passes encoded bytes to `AppChannelClient.command` and settles pending effects and frames; factor that logic into a packed invocation helper and delegate the ordinary invocation after encoding. This preserves same-encoded-bytes admission.

The same caller’s `settleDocumentBackboneTurn` invokes async `drive.observe` without awaiting it twice (lines 71 and 76). Observe awaits download acceptance before recording effects and acknowledgements; settlement can proceed prematurely and a rejection can escape. Await both calls inside the existing serialized async operation.

Read-only source inspection; no build or runtime changes.

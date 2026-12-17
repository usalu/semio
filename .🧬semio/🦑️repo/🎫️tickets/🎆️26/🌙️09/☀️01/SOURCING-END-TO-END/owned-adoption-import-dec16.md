# Owned Child Adoption Import

`🎛️owned-execution/🟦️.ts` imports `adoptOwnedChildV1` from absent `🪓️termination/🪢️adopt/🟦️.ts` and calls it with the child PID and routed command; its returned `unreap` callback runs in the owner's cleanup. A bounded process-subtree search found no definition.

The nearest existing lifecycle API is `reapWithParentV1` in `🪓️termination/🧹️reaper/🟦️.ts:73`: it registers a PID's tree for cleanup when its owner dies and returns an unregister callback. Both neighboring capture implementations already register on spawn and unregister on completion with this API. The absent adoption function's additional command argument may carry policy not expressed by that API; equivalence is not proven. No process action, build, or product edit was performed.

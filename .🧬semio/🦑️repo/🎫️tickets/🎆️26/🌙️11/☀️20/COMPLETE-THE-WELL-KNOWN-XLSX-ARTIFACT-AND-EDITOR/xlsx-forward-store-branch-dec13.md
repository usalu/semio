# XLSX Forward Store Branch

December 13, 2026.

The staged forward Store branch now drives decision and inverse callbacks and the dependency and worksheet close phases through one Store-facing port. It retains the invocation, body, selected grant and original-control requirement across a suspension. Original birth stays separate from a paid callback. The branch deposits a decision into a caller-owned slot for the parent to transfer. It does not take that output back later. [Forward branch](🗑️generated/forward-store-branch/branch.rs).

Ingress stays with the parent throughout. Forward teardown returns after group cleanup and only the Store parent retires ingress. That keeps it available to authenticate publication and worksheet cleanup, including recovery. The normal unchanged path now selects the same exact Copy, scalar, or native worksheet owner under an invocation-local route. The dependency seal refuses to start while a normal worksheet callback is pending. [Normal worksheet cleanup](🗑️generated/forward-store-branch/normal-close.rs). [Forward tail](🗑️generated/forward-store-branch/tail-close.rs).

The staged Store source port lends the original mutation and snapshot from the PagedOneItem fields while the edit remains mutably borrowed. It authenticates existing bindings and keeps the original worksheet path tied to those sources. The reduced fixture asserts pointer identity of that path. The path projection still needs to be funded or retained across turns before applying the port to the real semantic lifecycle. [Source port](🗑️generated/store-close-source-port/README.md).

## Verification

- Three focused branch tests passed in `20261213T213646971Z-88784-sfdwvr`. They compile the staged adapter against modeled owners, exercise a suspended decision with original control, keep the resulting unchanged decision in the caller's slot, and reject shutdown while the decision callback is unresolved. The close test suspends dependency cleanup, recovers it after the modeled selector changes, drains the tail and leaves ingress untouched. The birth test exercises the separate original-loan port.
- Four forward-tail tests passed in `20261213T213723549Z-89211-vnb074` with the revised ingress boundary. Rustfmt parsed the normal decision driver and dependency seal. Three additional normal worksheet recovery fixture tests passed for Copy, scalar, and native children with modeled owners.
- Four reduced Store source-port tests passed for original binding validation, source absence before admission, the split borrow with mutable edit, and exact path identity. These tests are evidence for the port and ownership shape. The actual Store, replay, and mounted editor still need to compile and run with these changes.

## Remaining integration

The live retained preparation trait returns a reply before its separately paid `take_decision` phase. A parent adapter must keep and retire the complete admitted, refused, or unchanged decision between those turns if cancellation arrives. The central owner currently cleans the typed diff and diagnostic ledger only after the handoff. The normal Store entry also needs decision-time original birth and control, the full original-source context plumbing through paged edit and replay, and exact retained item admission at all boundaries. The normal unchanged path still needs a native check around a body-dependent switch between local and native worksheet work. Then register the concrete array branch and verify paste, undo, redo, save, independent reopen and editor performance through the mounted path. [Previous reachability audit](store-close-live-reachability-audit.md).

No shared product files were changed. g1-m11 remains retired with shared-source trust blocked. The latest status reported 4.08 GiB free, below the replica reserve and the earlier 8.0 GiB production build admission floor.

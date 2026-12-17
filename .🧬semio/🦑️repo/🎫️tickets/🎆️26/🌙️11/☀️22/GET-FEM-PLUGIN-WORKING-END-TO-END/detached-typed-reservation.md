# Detached Typed Operation Reservation

The live archive predecessor's close witness identifies a nonempty `typed_operation_reservations` fixed array. Each entry is an operation ID publication index, not an allocated object. Original typed-source cleanup removes the exact unpublished ID; published latest-wins close removes its ID; reserved producer completion returns its exact slot. A late close repair must only run after all source, admission, operation, reserved/segmented and emission producers are drained.

Added a `ToolOperations` per-index demand and paid progress method that validates local operation registries and FIFO are empty, checks the exact slot identity, and leaves underfunded or foreign indices untouched. Lifecycle selection must separately prove external producers drained before calling it. Added a fixture law for insufficient grant, colliding foreign ID, and exact paid release. No compile or test was run because native lanes are occupied.

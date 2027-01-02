# Cancellable sliced surface indexing

Replacing a surface revision used to leave its old timer, generator and waiters alive. Cancelling a marker or brush gesture likewise cleared the gesture while its index kept running. The old and replacement builds could read the same geometry after an edit.

Slice ownership now follows the revision and the gestures that requested it. Replacing a revision retires its previous timer and settles its waiters. An aborted gesture drops its own wait; unfinished work stops when its last owner leaves. Shared and passive readers can still finish, and a fresh gesture can restart the retired revision. Marker drag and surface brush pass their gesture signals to the active geometry lookup.

The new retirement test also exposed an axis-aligned ray miss at a leaf box boundary. For a parallel ray, the slab test now checks whether the origin is in the box's interval directly. The fixture's hit distance matches Three.js at the boundary.

The four ownership cases failed before the change (`20270101T063725257Z-36617-hsjgda`). The direct sliced-index suite now passes 10 tests and 805 assertions (`20270101T064324047Z-6298-26pdu2)), and its strict TypeScript check passed (`20270101T064003116Z-50296-z8t97e`). A three-suite run passed before the latest shared UI extraction (`20270101T063909022Z-77159-gf5rv3`). A subsequent run with explicit signal assertions in the marker reader could only run the direct suite because the adjacent suites could not import the current UI bundle. The linked blocker is `g1-m10-1127`.

The shared exports later arrived. The explicit cancellation-through-marker assertions and the renderer suites that had failed to load passed in the 33-test batch `20270101T064742460Z-46032-mr76c0`.

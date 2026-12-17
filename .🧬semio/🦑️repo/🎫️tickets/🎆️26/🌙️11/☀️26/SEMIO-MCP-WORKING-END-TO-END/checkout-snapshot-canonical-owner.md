# Checkout Snapshot Canonical Owner

The held bootstrap and exec readers imported an absent `checkoutSnapshotBaseOfV1`. Both now use the actual `checkoutSnapshotBaseV1(origin)` and append the unchanged digest-derived id. `withExistingCheckoutSnapshotV1` independently selects that same default-environment base and validates the physical generation, exact origin, id and authenticated ledger/receipt; existing caller digest and issued-parent checks remain. No alternate base search or alias was added.

Both actual consumer modules import. The bootstrap test suite passed six cases; the runtime-exec frame tests passed two. Its separate actual pipe EOF test fails under the current owned-execution channel with `Live sequential input must settle before EOF`; the channel owner was notified. The existing neutral checkout short-base corpus passed five tests against its independent Python/pathlib oracle. No native build ran.

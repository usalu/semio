# Worker mount paint publication binding

The [stage](bim-stage-mount-paint.ts) captures the mount receiver and each surface's current mount immediately before `awaitUiPatchResult` posts the guest offer. The result is accepted only for the original scope, verified surface, activation, instance, receipt, ordered surfaces and acknowledged revisions. The captured receiver paints only the captured mount; it never consults the current mount at acknowledgement time.

`ReservationUiPatches.awaitUiPatchResult` posts the offer and `settleUiPatch` resolves only after `browserActorUiPatchOwnerMatchesV1` confirms receipt and surface ordering. The reconciliation loop asserts the child remains current and checks acknowledged revisions. The added binding independently checks those fields before applying paint. A rejected or duplicate verdict does not grant paint.

[Tests](bim-mount-paint.test.ts) passed four cases and 11 assertions in run `20270101T063041259Z-80111-r4tq7g`. They exercise delayed acknowledgement after same-ID close and reopen, mismatched receipt and revision, rejection, replay, absent receiver, source-stage placement, and an independent SQLite incarnation comparison.

The stage requires `ReservationSession.mountPaintReceiver(): MountReceiver | null`, supplied by the state-owning composition. It remains disconnected until that accessor and the other mount authority routes are integrated. The existing Worker authority switch stays disabled. The staged route is against retained source `bim-candidate-source-1625.json`; neither selected document product nor disabled mount composition changes this patch reconciliation path. No end-to-end browser execution or full typecheck has been claimed.

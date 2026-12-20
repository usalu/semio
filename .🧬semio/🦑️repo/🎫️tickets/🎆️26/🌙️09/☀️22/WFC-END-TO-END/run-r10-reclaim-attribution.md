# Cargo Reclaim Attribution

At 20:55, production calculation functions measured the backing host at 245,107,195,904 bytes total and 36,703,846,400 free, giving host relief need zero. The mounted compiler image measured 12,348,030,976 total and 1,492,938,752 free: its gcNeedBytesV1 is 1,594,068,992 bytes. Treating the image as a host instead yields 15,686,930,432 bytes, larger than the entire image. With zero quota and explicit demand and before previous reclamation, the idle-lane target is the image need, not that spurious host relief; prior native/incremental reclamation lowers the remaining target.

Current live collectRustImageV1 now treats an omitted host measurement as zero host relief and otherwise uses the supplied host facts; that is the concurrently landed fix, not proof that the backing host has zero need. The official cache command supplies host free and total facts. No GC or build was run.

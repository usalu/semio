# Current Reclaim and Ready Audit

Read-only bounded observation on 2026-12-17 around 07:12 local. The APFS data volume reported 13 GiB available. This is rounded and alone cannot establish the exact current Warden watermark, deficit or an admissible reservation. Warden PID 41067 was alive; its fresh state was not independently read in this audit, so no current pressure classification is asserted.

The native Ready record named live wrapper PID 44461 with code `b85b8c191157` and stage `native`. Its log showed the operation still waiting for exclusive custody of `.cache/b/l` after approximately 446 seconds. Graph service PID 70014 was still alive; its identity as the holder was established by the earlier lease observation, not revalidated as the current holder here. The native stage is not demonstrated ready or successful. Existing fleet mesh PID 1169 was live; no new signed worker readiness or completed fleet result was established by this bounded process read.

The previous owned collector evidence recorded a 3,645,440-byte reclaim followed by cooldown under a hard watermark. This audit identified no exact isolated, safely reclaimable owner with proven bytes above a current deficit; it did not delete or propose deletion of any active cache or lease. The prior acceptance inventory reports zero actual two-client journey receipts; this bounded inspection did not establish a newly valid browser receipt. Those are evidence limits, not claims that no receipt exists anywhere.

No managed load, process signal, service restart, or product source change was made.

## Terminal Log Archive

The bounded ticket inventory found no owned disposable output large enough to bridge the compiler admission gap. The largest clearly terminal Process log belonged to a failed Hub phase with zero receipts and no open holder. It was losslessly compressed in its existing generated directory. The descriptor identity was unchanged throughout, and the archive was re-read to verify the original SHA-256 `ddc69e9bb7cb7abaf1c78f1eee3c8013036c6ef86a7c8a758f71766424074781` before retiring the raw file. Its exclusive allocation fell by 31,313,920 bytes. Other ticket logs, published outputs and live mounts were left in place. [Archived log](🗑️generated/process-retained-gismap-export-2026-12-16/hub-owner.log.gz)

Seven more closed terminal logs from the descriptor and per-target directories were subsequently streamed into gzip and their original SHA-256 values were checked before the raw copies were retired. A fresh decompression of all seven verified 74,028,180 original bytes against 4,874,123 compressed bytes, a logical size reduction of 69,154,057 bytes. Later APFS samples still reported roughly 13 GiB free because free space also changed independently of the archive work. The native wrapper PID 44461 was gone at the follow-up process sample. This sample establishes neither success nor accepted fresh native readiness.

# Targeted Checkout Storage Release

At 21:40 Berlin the host had about 15.18 GB available, about 0.69 GB above the repository's hard volume threshold. The active root and exact native source cut `c12174b71443db423bf7cdb070ee0ae3bc9b7e839cb022840e79a4dbe0db20a0` were held and independently verified.

The previous task-owned cuts `cf17b5831958` and `92341095ddbd` had settled and their independent holds were previously released. The ticket utility verifies each candidate's full digest and origin, verifies current owner PID 6078 and holder PID 29220, and invokes the repository's exact retirement API. That API takes the candidate's exclusive generation lease and refuses if there is a live holder. The utility verifies the current source receipt after every completed operation.

- `cf17b5831958` was retired in `20261216T204032681Z-39352-2idwpt`. Immediate available bytes went from 15,183,753,216 to 15,140,593,664 while concurrent activity continued.
- `92341095ddbd` was retired in `20261216T204241587Z-41016-unx83s`. Available bytes went from 15,106,293,760 to 17,904,992,256. The subsequent repository capacity sample reported 17,905,397,760 bytes free, about 3.41 GB above the hard threshold. This is measured space across the operation, without an estimate of which APFS extents were uniquely attributable to each clone.

The active native owner, q369692 artifacts and held source were preserved. No general cache collector, user directory cleanup or shared-volume request was used. The existing older `44cd0503f2db` candidate was left alone after capacity improved. [Candidate audit](storage-mitigation-candidates-dec16.md)

## Follow-up at 22:43 Berlin

Available space had fallen to 16,537,874,432 bytes, about 2.04 GB above the repository floor, with native compilation and trusted package staging still ahead. The same exclusive retirement protocol verified and retired the previously unheld task-owned `44cd0503f2db` derivative. Reported free bytes rose from 16,537,845,760 to 17,323,331,584, a net increase of 785,485,824 bytes over the operation. The utility verified the held active source receipt again after retirement. The active owner and its compiler were unchanged. Verification `20261216T214312267Z-88267-pnuqfh`. Retirement `20261216T214316744Z-88310-v7yc0p`.

At 23:20 Berlin, the host reported 26,211,426,304 free bytes. At 23:22 the repository reported 26,080,919,552 free bytes, with disk admission in observe mode and its collector idle at sampling. The new free space was observed independently of the 22:43 targeted retirement and has no proof of attribution. The active q369692 lane remained on its prior device and the shard ledger had no new retirement for it. A separate active repository MCP installation took a 2,048 MB reservation in this interval. Observation `20261216T222034146Z-20797-t6rob8` and lane check `20261216T222102147Z-21565-gs0iu1`. [Install ancestry](repo-mcp-install-active-dec16.md)

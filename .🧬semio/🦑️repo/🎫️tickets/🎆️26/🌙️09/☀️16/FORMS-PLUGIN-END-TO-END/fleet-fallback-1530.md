# Fleet fallback at 15:30 UTC

The native host reader found six machines reporting free in 20261228T152617317Z-84201-do10wp. Build readiness refused g1-m11 and g1-m21 as stage-held. The g1-m16 native setup remained degraded after its dependencies image requested 27,890 MiB with only 19,040 MiB available (20261228T152633204Z-84839-b9qket). Availability telemetry alone does not establish build admission.

The targeted, signed cache-image dry run 0a3bcfab24dd found no eligible bytes (20261228T152917953Z-90704-prorzr). The managed content-store, unit-cache and leaked-image dry run ab7b356ae9b4 also found zero eligible bytes and retained three content-store items and one image (20261228T153014057Z-92760-4jyenj). The worker refused the dedicated unreferenced-content preview as an unsupported class (20261228T152951258Z-92007-odr0ts). No remote cache data was deleted.

The original local Cargo lock owner remained queued at 15:30 UTC (20261228T153006090Z-92493-gebc80). The current build and bilingual smoke continue waiting on that receipt.

The remaining signed preview 88aa3b50d329 finished at 15:31 UTC with zero eligible bytes in overlays, build outputs and worktree cache. It retained one entry in each class (20261228T153128971Z-95329-npaqo4). The local host reported 32.6 GB of free disk and a shortfall in effective memory headroom.

Signed reads from g1-m07, g1-m11 and g1-m21 returned the same Forms composition lock SHA-256 as the local file (4bd920f0…, 328,792 bytes, 20261228T153858426Z-11909-cgx2gx; local check 20261228T153829994Z-11000-hkpqze). All three replicas therefore hold the same lock that still lacks the worksheet planner edge. A bounded local receipt scan found no local Cargo lock publisher during the earlier synced Hub lock update (20261228T153750717Z-9628-aufu6n).

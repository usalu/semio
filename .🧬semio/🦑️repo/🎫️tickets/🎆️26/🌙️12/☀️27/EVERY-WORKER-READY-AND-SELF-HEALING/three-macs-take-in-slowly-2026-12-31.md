# 🐌️ Why g1-m15, m18 and m21 take in slowly (31 December, 19:14; read only)

**Answer.** They move, but only about 30 changes a minute. Each round lasts 40 to 95 s, 65 to 90 % of it `publish`; after it the sync takes in one slice (`followSliceMilliseconds` 500; 4,000 only from 2,000 waiting changes on), measured 16 to 54 changes. Not near the 20-minute limit (longest round tonight 270 s, g1-m18).

- **Measured:** slow rounds from their own logs 18:54 to 19:05 and published records 19:05 to 19:13; in 20 of 256 store folders 38 blobs touched within 100 s, 6 of them new; hub: load 60 to 65, 0 % idle, 50 % kernel, 33,000 to 38,000 disk operations a second.
- **Calculated:** about 400 old files copied again every 100 s; at 0.47 s each this is the `publish` time of the three together.
- **Inferred:** two causes multiply: the repeated copies of waiting files (installed program) and the slow hub.
- **Not proven:** which files wait now (the saved lists are too old).
- **g1-m15 in addition:** in every round "A step failed and is retried: Validation $.findings[1].de: string violates maxLength" (19:01 to 19:04). Which step, not looked at.

Cure from the hub: relief of the waiting files (change-sets); less of our own load on the hub; for good, the next sync program.

## Proof (19:18)

- In 38 of 256 store folders 54 blobs were touched within 100 s, 45 of them old; for all folders about 300 (calculated).
- All 45 were born in the store today between 17:21 and 19:xx, and 44 of them stand in no journal of any machine of the last 4 hours: new files of people's work, which the installed sync uploads, does not send, and uploads again in the next round. (`copied-again-2026-12-31.tsv`)
- Which Mac each one lies on is not known from the store; the three Macs with the long `publish` are the likely ones.
- That a file leaves the set once live holds the same bytes: measured on g1-m03 today (32 files that live had were left alone, 231 of 232 others copied again).

## The take-over of the tool (19:14 to 19:20)

- g1-m11: the missing name is cured (its line 3 finds `requireCheckoutStageV1` since 17:08:42). The try of 19:01 needed 775 MB, got none and was cancelled when its agent handed over at 19:09. Swap 13.3 GB.
- g1-m15, m16: no failure on record; requests wait with the reason `swap` (8.6 and 5.3 GB used). How often they tried is not known; the published log keeps only the last lines.
- g1-m18: took over by itself at 19:14:13.
- Allowed way: `repo fleet collect <Mac> --what=implementation`. It starts the Mac's own take-over, retires no service, touches no sync and no file; it needs the same memory, so it does not pass the line.

## Why g1-m11, m15 and m16 keep the old tool (19:28)

- **Exactly the three Macs with memory pressure `warn` lag; all 12 others counted are `normal` and took over between 19:07 and 19:21** (published records, 19:25).
- Their attempts run and wait: g1-m15 since 19:00:54, g1-m16 since 19:06:30 (background, reason swap or memory). g1-m11's log: 256 MB, growth to 775 to 863 MB refused, cancelled at the agent's handover.
- Restarts of `ready` and `graph` end their own waiting request (class tooling); the background ones survive.
- `adopt` is no way: it unpacks sealed sync code and restarts the sync (`🕸️mesh/🟨️.mjs`, `meshAdoptV1`).
- Dry run of leaked processes: 2 on g1-m15 (0.17 GB), 4 on g1-m16 (0.29 GB), all "capacity-stranded": they may be the waiting take-overs themselves. The class `stale-daemon` names the running sync of both Macs: NEVER run it.

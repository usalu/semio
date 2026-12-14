# State replica conflict reconciliation — 2026-12-12

The four recovered losing versions are from g1-server against g1-m13 winners, recorded between 03:42:40.811 and 03:42:41.739 UTC. SHA-256 verified against the replica conflict identifiers:

- Opening: 78b774b5f72e369ae2c72787f04cc3d6e640e48c93df3bd110d9a036238fc95d.
- Policy: 6b092ff74469a0c8ec9f0016bd06411571fbb562321e78a3ed4531b7b0000962.
- Budget: b72f4b1be84479c9f0eeeb5444965f128ead5d63d22801ef6810c3153b9fe321.
- Budget schema: d1f464d21c6d114262be44c933297874b19669c8281640b4b7d2615a531c2177.

The existing layout defines stateChargePolicyV1 and the existing layout fixture expects generic Products opening and a separately charged State scope. A minimal reconciliation takes only the state partition ID, policy row and schema required/property, replaces the opening module’s obsolete Products layout import with stateChargePolicyV1, removes its Products-special opening branch, and opens and checks the State partition in the development state helper. Preserve the current close/error handling. Do not copy the candidate files wholesale: their unrelated Rust elastic maximum, diagnostic share and budget pressure logic differ from the live versions. The current 128 GiB Rust maximum, 2% diagnostic share and current algorithm must remain.

The recovered State policy declares .cache/b/s, 2148532224 capacity bytes and 1071644672 maximum artifact bytes. The parent independently checked the aggregate with the live budget. Generic Products opening contains no explicit deletion or reconciliation of old Products state; this does not prove continuity. The existing Products image contains persistent/, persistent-development.json and persistent-development.pending.json. A separate State image will not automatically transfer that data. Local-only activation uses the State scope, so preserving the old files alone does not establish that activation can see them.

Elastic regrow consults nativeRecomputableRetirementVerdictAtV1 before whole-image reset; that read-only journal check refuses persistent-state, foreign-charge and incomplete-charge verdicts. The actual live Products journal verdict was not established in this audit, so neither eventual retention nor safe retirement of those existing files is asserted. No migration, deletion, product edit or compilation was performed.

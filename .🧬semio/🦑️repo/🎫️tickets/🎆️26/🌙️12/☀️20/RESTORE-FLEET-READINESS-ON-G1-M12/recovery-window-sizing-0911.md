# Observed catch-up extents and journal companions at 09:11 UTC

The bounded [sizing diagnostic](recovery-window-sizing.py) compared local held cursor telemetry with two reads of the independently published peer heads. The reported state was `{"equal":11,"bounded":11,"published-head-absent":1}`, and sync remained deliberately disabled. The local cursor telemetry read was `21091ea7cf14a72fee6d3d672222bf4dde57a63cc23203b393b78ac5f297d99f`. These cursors are local observations; this run did not establish the cursor of an accepted snapshot or sign an atomic cut.

The 11 behind origins had 37 canonical files intersecting their observed cursor-to-head spans, 43,208,874 bytes in whole files, with no missing segment number inside those physical spans. They had 118 retained canonical files and 153,668,364 bytes in total, so a proposed 64 MiB verifier cannot authenticate their whole retained windows in one pass. g1-server accounted for 25 files and 30,317,698 bytes in the intersecting span. The g1-m09 origin still had no published head in this observation. Segment payloads, byte-boundary alignment, accepted replay, checkpoint authenticity and referenced content custody were outside this diagnostic. The result gives real sizing evidence for a scoped or partitioned signed protocol. Successful read `20261227T090935976Z-58041-esw04v`.

The first strict name inventory refused g1-m03 in `20261227T090852423Z-56194-jquqwn`. A separate bounded name and content check found ten paired 4,096-byte filesystem companions totaling 40,960 bytes on ten behind origins, each beginning with hex `0005160700020000`. The table records the distinct exact SHA-256 digests of these companion files, with no contents printed or changed. The sizing diagnostic lists their allocation separately; the recovery verifier's strict refusal remains. Runs `20261227T090903461Z-56625-bxfix1` and `20261227T091028350Z-60584-zno45d`.

| Origin | Companion | SHA-256 |
| --- | --- | --- |
| g1-m03 | `._000000000129.jsonl` | `0e3768427c5b1cd779c75cd7c89d25efd2c80385a25fad29f8dd08e0b086cdcd` |
| g1-m07 | `._000000000027.jsonl` | `ac5a2d454b0ac2e9890dba73dc1458de6455c7fa6ce45e6ef260e34d3dfdb85a` |
| g1-m10 | `._000000000032.jsonl` | `739c5b9d77087c1849f707c4e81259b58eaca7b6bb642ed9940a94b85f730d90` |
| g1-m11 | `._000000000211.jsonl` | `f2eef217b176795f41614277b31a22198fc226a6639f12e9db520db5f56ac655` |
| g1-m14 | `._000000000131.jsonl` | `4c2761cfb697ffe01059d5aed5128da9544add80d11f83069f4f2c7dbb903112` |
| g1-m15 | `._000000000040.jsonl` | `f11eba08041b2ecbfbb54ca7acd47e0101ed52b4789adec1f7fe8aedf5dadc53` |
| g1-m16 | `._000000000024.jsonl` | `b895311f9a3059329d38c240072af8ddf02e155555166810507188cb47e60c76` |
| g1-m18 | `._000000000008.jsonl` | `602326484735ef9a7cb3fbbe026868f1e9bd1b91557e7b1b7805f233180e6259` |
| g1-m21 | `._000000000002.jsonl` | `92358a825aa7846c8d3fa68103f8c642048b3a4fb366409f65c20dd436b5e2af` |
| g1-m22 | `._000000000001.jsonl` | `3cf2e1983df5f29db00258f8767c0db41baebdae577bd8d3cb08bb2247bb4637` |

Production healer history and held-release readers enumerate by the `.jsonl` suffix, while native backlog and compaction use an exact twelve-digit filename grammar. Source read `20261227T091011059Z-59799-gsexby`. Blocker `g1-m12-1347` records the differing grammars and the need for an authenticated companion policy that preserves these files. No live journal file was edited, removed or copied. The separate [retained-window contract](checkpoint-retained-contract.md) passed 16 cases and six budget cases. Its checks are unsigned and cannot grant recovery permission.

The [native producer audit](native-producer-route-0907.md) identified the group server's installer as the existing producer and publisher. The current install changes that server's active generation and may publish green state. Its worker daemon staging and promotion checks do not supply a proven pre-promotion canary for this overlay. No remote build, server install, promotion or local resume was started. At the start of this follow-up, the scheduler listed 14 workers with g1-m12 absent, g1-server on Darwin ARM64 with headroom, and no exact retained Rust worker. Local managed headroom was negative in the summary, with 10,982,576,128 bytes free under hard disk pressure.

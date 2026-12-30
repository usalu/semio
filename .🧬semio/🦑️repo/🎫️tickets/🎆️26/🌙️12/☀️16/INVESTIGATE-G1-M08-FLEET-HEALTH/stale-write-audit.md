# Stale Local Write Preservation

Read-only point-in-time comparison of the local stale-write ledger against the completed retained-file inventory. An inventory match establishes that bytes with the same SHA-256 were read from a retained file; it does not establish that the version was merged into the live source or that concurrent records were included.

Rows: 328; unique losing digests: 10; rows with an inventory match: 328; rows also present by losing digest in the bounded conflict ledger: 0.

| SHA-256 | Ledger rows | Matching retained paths |
| --- | ---: | --- |
| 2467ae16354cb4c78564436f8b54a0758c5ee2e310adaf21fd6caaa2ebf2f016 | 34 | `1797349484679-2f113e7103be/🟦️pv.ts`<br>`1797349262762-000000-g1-m08/✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️pv.ts` |
| 334f5a1c22255569113fda7cb1aad57d528fef77c68207a5b24b18b3ceee1ea0 | 45 | `1797506770675-496293b6254b/🔣️.mutation.json` |
| 679e84df12882a4a2f05f5a26aea8b5ea96aa2a92dc6a4398397631c37c2799b | 34 | `1797349262573-000000-g1-m08/✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️hourly.ts`<br>`1797349484307-f8c4efe2eae9/🟦️hourly.ts` |
| 685800e597188833af910db2826d3a089ce68bf127baab1c0347128b4bae4f5c | 45 | `1797506847550-3aa93d816083/🔣️.json` |
| 8f4d84bd6f187a9d0d53cc0e81ae7afab9d865eec010d57194bf1153370ce139 | 1 | `1797735067384-ffb5444ff2a9/🟦️.ts` |
| 911f536dae3e710434c9086cdc50d7bb35ccd1eb615142132619b743b85d1292 | 45 | `1797506769830-404e697de57b/🔣️.mutation.json` |
| a47a28611fd2d7211fbd4105b4cdb20cf87abf832318c367465f268e141c5694 | 34 | `1797507305904-383ae987efa1/🟦️bridges.ts` |
| bbbcd492469006eff9856262c4a057b9615dbab0cec77cf6419debf3be70e40b | 34 | `1797507306237-e9ee9a68e780/🟦️type5.ts` |
| efc2ec5b7e8e54ca5bb134d2e6a75967635f86491aea60d000ae31bbbb3c4d77 | 34 | `1797507306133-ec8a13a1a9d9/🟦️symbolic.ts` |
| faa8b6d45fc8a6fda193314cafa59e547d4add2c6f1e2f512065be9c5aaf1d83 | 22 | `1797746784916-1509f27de0ce/Cargo.lock` |

## Live-Path Comparison

At 18:54 each of the ten distinct paths was read from the live tree and hashed. A mismatch does not show whether a later version incorporates the earlier work; inspect the retained and current versions before any merge. These are point-in-time results.

| Path | Historical digest | Live state |
| --- | --- | --- |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/➕insert-zone/⛔dupe/🔣️.mutation.json` | `911f536dae3e710434c9086cdc50d7bb35ccd1eb615142132619b743b85d1292` | different (2ff1b04727e7c2d6df099c5e35781337ff860cd65c83e0056e3903511d6b0bb9) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/➕insert-zone/✅apply/🔣️.mutation.json` | `334f5a1c22255569113fda7cb1aad57d528fef77c68207a5b24b18b3ceee1ea0` | different (d2dea8483dafa280d15d99cfc6439d96e0952d75a32030e0e29a3acbad7357ad) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔣️.json` | `685800e597188833af910db2826d3a089ce68bf127baab1c0347128b4bae4f5c` | different (4df83131951a8318169e54df6b9406ceedebcd0cd6e6e6eb0af88fe2f5d1e9a5) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.lock` | `faa8b6d45fc8a6fda193314cafa59e547d4add2c6f1e2f512065be9c5aaf1d83` | different (57d88969ec720ff22ecbc9a0aa3857488efbcb1a26dbe83f47b79cf3e23ddc52) |
| `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️bridges.ts` | `a47a28611fd2d7211fbd4105b4cdb20cf87abf832318c367465f268e141c5694` | same |
| `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️hourly.ts` | `679e84df12882a4a2f05f5a26aea8b5ea96aa2a92dc6a4398397631c37c2799b` | same |
| `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️pv.ts` | `2467ae16354cb4c78564436f8b54a0758c5ee2e310adaf21fd6caaa2ebf2f016` | same |
| `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️symbolic.ts` | `efc2ec5b7e8e54ca5bb134d2e6a75967635f86491aea60d000ae31bbbb3c4d77` | same |
| `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️type5.ts` | `bbbcd492469006eff9856262c4a057b9615dbab0cec77cf6419debf3be70e40b` | same |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts` | `8f4d84bd6f187a9d0d53cc0e81ae7afab9d865eec010d57194bf1153370ce139` | different (5959a61d8c7dfca25848fbd530a8e960d15682097542157d04659a5a4e2ded74) |


## Five Divergent Paths

The two retained insert-zone fixtures add three nullable fields that are optional with null defaults in the current ThermalZone schema. The retained mutation union adds occupancy-profile, facade-daylight and lighting-room-index references; the corresponding individual mutation schemas all exist, and a direct inventory found exactly those three IDs missing from the current union. The retained Cargo.lock and native-build cleanup implementation also differ from the live tree; their larger diffs require semantic review and must not be copied over current work.

At 18:55 a hash-verified read from g1-server matched the local live bytes of the two fixtures and the mutation union exactly. That comparison is point-in-time only. Restoring the three union references is a plausible targeted recovery of local work, but validate completeness and related functionality first, re-read before editing, and preserve concurrent changes. The optional fixture nulls may be semantically redundant and should not be restored solely because their bytes differ.


Prepared `mutation-union-vectors.json` and `mutation-union.test.ts` to validate the three retained mutation IDs against the aggregate union with the existing third-party Ajv validator. The test substitutes marker schemas for individual IDs to isolate union membership; it is not a full validation of mutation payloads and has not run. Run it red before any recovery edit, then run relevant domain tests after restoring any references.


The retained din4108 lock differs from the current lock by 20 added/replacement lines and one removed line. The removed dependency appears in the `semio-plugin-composition-publication` package and the live lock instead lists `semio-framework-value-native-decoding-loan`; this is consistent with a dependency change but has not been validated against its manifest. The native cleanup file has substantial changed logic, including a removed remount helper import and new funded-retirement logic; no conclusion about semantic incorporation is justified from a textual diff. Neither file was restored.


The removed cleanup import was used by the retained public `openPersistentNativeExistingImageRemountingV1` wrapper, which called the existing opener with mode `remounting`. The current file no longer exports that wrapper but still has `openPersistentNativeExistingImageV1` with a remounting mode and still imports the typed not-mounted refusal. This establishes a likely interface refactor, not full behavioral equivalence of the much larger cleanup change. Do not reintroduce the old wrapper as compatibility code; validate the current remount behavior and other changed logic instead.

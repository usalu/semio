# Unpublished Local Edit Audit

Read-only point-in-time comparison against the live tree and the earlier retained-file inventory. An unpublished-edit record is historical; a match in the retained inventory confirms bytes existed at inventory time, not that they were published or semantically reconciled. A missing match is not proof the bytes are irretrievable.

Rows: 46; live/retained counts: {(False, True): 22, (True, True): 15, (True, False): 3, (False, False): 6}. Inventory was captured earlier and may omit later retained files.
| Path | Local digest | Reason | Live match | Retained inventory |
| --- | --- | --- | --- | --- |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/➕insert-zone/⛔dupe/🔣️.mutation.json` | `911f536dae3e710434c9086cdc50d7bb35ccd1eb615142132619b743b85d1292` | waiting-apply | False | True |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/➕insert-zone/✅apply/🔣️.mutation.json` | `334f5a1c22255569113fda7cb1aad57d528fef77c68207a5b24b18b3ceee1ea0` | waiting-apply | False | True |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔣️.json` | `685800e597188833af910db2826d3a089ce68bf127baab1c0347128b4bae4f5c` | waiting-apply | False | True |
| `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️bridges.ts` | `a47a28611fd2d7211fbd4105b4cdb20cf87abf832318c367465f268e141c5694` | waiting-apply | True | True |
| `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️hourly.ts` | `679e84df12882a4a2f05f5a26aea8b5ea96aa2a92dc6a4398397631c37c2799b` | waiting-apply | True | True |
| `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️pv.ts` | `2467ae16354cb4c78564436f8b54a0758c5ee2e310adaf21fd6caaa2ebf2f016` | waiting-apply | True | True |
| `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️symbolic.ts` | `efc2ec5b7e8e54ca5bb134d2e6a75967635f86491aea60d000ae31bbbb3c4d77` | waiting-apply | True | True |
| `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️type5.ts` | `bbbcd492469006eff9856262c4a057b9615dbab0cec77cf6419debf3be70e40b` | waiting-apply | True | True |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/➕insert-zone/⛔dupe/🔣️.mutation.json` | `911f536dae3e710434c9086cdc50d7bb35ccd1eb615142132619b743b85d1292` | waiting-apply | False | True |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/➕insert-zone/✅apply/🔣️.mutation.json` | `334f5a1c22255569113fda7cb1aad57d528fef77c68207a5b24b18b3ceee1ea0` | waiting-apply | False | True |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔣️.json` | `685800e597188833af910db2826d3a089ce68bf127baab1c0347128b4bae4f5c` | waiting-apply | False | True |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔎️probes/💾️storage/🧪️tests/🔣️facts.json` | `aba85726dffb954ab16c8647c755001806714c97f6e6c1ee6c27a129558261b8` | held-back | True | False |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔎️probes/💾️storage/🧪️tests/🦀️.rs` | `fd0b60e36b51268871d21529c88b90f0fb3dbdf626417bf0de1408d8a555fbc2` | held-back | True | False |
| `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️bridges.ts` | `a47a28611fd2d7211fbd4105b4cdb20cf87abf832318c367465f268e141c5694` | waiting-apply | True | True |
| `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️hourly.ts` | `679e84df12882a4a2f05f5a26aea8b5ea96aa2a92dc6a4398397631c37c2799b` | waiting-apply | True | True |
| `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️pv.ts` | `2467ae16354cb4c78564436f8b54a0758c5ee2e310adaf21fd6caaa2ebf2f016` | waiting-apply | True | True |
| `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️symbolic.ts` | `efc2ec5b7e8e54ca5bb134d2e6a75967635f86491aea60d000ae31bbbb3c4d77` | waiting-apply | True | True |
| `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️type5.ts` | `bbbcd492469006eff9856262c4a057b9615dbab0cec77cf6419debf3be70e40b` | waiting-apply | True | True |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/➕insert-zone/⛔dupe/🔣️.mutation.json` | `911f536dae3e710434c9086cdc50d7bb35ccd1eb615142132619b743b85d1292` | waiting-apply | False | True |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/➕insert-zone/✅apply/🔣️.mutation.json` | `334f5a1c22255569113fda7cb1aad57d528fef77c68207a5b24b18b3ceee1ea0` | waiting-apply | False | True |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔣️.json` | `685800e597188833af910db2826d3a089ce68bf127baab1c0347128b4bae4f5c` | waiting-apply | False | True |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/native_graph.rs` | `a3f56ca659a6803b65160c5bdb6830e73d1d19a77bf8b29f4f2acf2189477419` | held-back | False | True |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs` | `7f4dc4f4b7f6abe54a6417a2bf08732f272c490b6ebd03d39d86b757f06ebc4e` | held-back | False | False |
| `🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/🧪️tests/recovery-child.rs` | `5c7bde517a81aa7ff3f6d70af2900a987bb27ac8439b4bf05bd5f4903291f200` | held-back | False | False |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/policy.rs` | `c680d6506e91a6014d253a9b1e382339ca2e6abf64b1f8cfd600d8d658b06af0` | held-back | False | True |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧪️tests/🦀️.rs` | `2a3a4a505297d3aac67ecb71d63ecb84bbbeefd78cf130ca0bfa33180f4f1f4c` | held-back | False | False |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.lock` | `faa8b6d45fc8a6fda193314cafa59e547d4add2c6f1e2f512065be9c5aaf1d83` | waiting-apply | False | True |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🦀️.rs` | `512b4f8c5a1a57b2f7422228541a37f66e69b54826ae6af99d3f372f312335a7` | held-back | False | False |
| `🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/🧪️tests/recovery-child.rs` | `500acb5fb7dcb3f09793e6b3c89160c345cfca96b0a83dad5bd2c6a665503ac0` | held-back | False | False |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧮️units/zones-none-admission.rs` | `84178a877ffd1aa1e70d24ee6dadb663adb2c4ebf3c7cd9f403794f77ea31373` | held-back | False | False |
| `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️bridges.ts` | `a47a28611fd2d7211fbd4105b4cdb20cf87abf832318c367465f268e141c5694` | waiting-apply | True | True |
| `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️hourly.ts` | `679e84df12882a4a2f05f5a26aea8b5ea96aa2a92dc6a4398397631c37c2799b` | waiting-apply | True | True |
| `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️pv.ts` | `2467ae16354cb4c78564436f8b54a0758c5ee2e310adaf21fd6caaa2ebf2f016` | waiting-apply | True | True |
| `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️symbolic.ts` | `efc2ec5b7e8e54ca5bb134d2e6a75967635f86491aea60d000ae31bbbb3c4d77` | waiting-apply | True | True |
| `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️type5.ts` | `bbbcd492469006eff9856262c4a057b9615dbab0cec77cf6419debf3be70e40b` | waiting-apply | True | True |
| `🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs` | `e0e0689995f0d00d2c8359a2baf13558be1bb118e8e59f600a2c8c26440c4c5b` | held-back | False | True |
| `🧰️framework/🔨️modules/🧵️job/🛬️receiving/🎟️work/🦀️.rs` | `6c22b4542c0420f9b30228710cad3f0ddbac223b2414aad52da380f304925d6b` | held-back | False | True |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/➕insert-zone/⛔dupe/🔣️.mutation.json` | `911f536dae3e710434c9086cdc50d7bb35ccd1eb615142132619b743b85d1292` | waiting-apply | False | True |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/➕insert-zone/✅apply/🔣️.mutation.json` | `334f5a1c22255569113fda7cb1aad57d528fef77c68207a5b24b18b3ceee1ea0` | waiting-apply | False | True |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔣️.json` | `685800e597188833af910db2826d3a089ce68bf127baab1c0347128b4bae4f5c` | waiting-apply | False | True |
| `🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/🦀️.rs` | `287d1ce91a695d5435cb3de5a6952621f87953249b55f64bbe5dd1b8b87073b0` | held-back | False | True |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.lock` | `faa8b6d45fc8a6fda193314cafa59e547d4add2c6f1e2f512065be9c5aaf1d83` | waiting-apply | False | True |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧮️units/zones-none-admission.rs` | `cfe7f287cb76ec9b0720a10d3f65ce5649f92ec97e8b00b59383269b8255d5bd` | held-back | True | False |
| `🧰️framework/🔨️modules/🧵️job/⏱️context/🪟️facade/🦀️.rs` | `3ad4fd24c00d56fa41bd17748f7f864c4c6d51783bc8ec6a88ccf174a0f39e17` | held-back | False | True |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🧪️tests/🦀️.rs` | `63d0e312d1f18ec911df5e990a4010eaecd2f7dd2c659b8007985a09e0f9fc4d` | held-back | False | True |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/⌨️command/🦀️.rs` | `6f17a29d1dc1ae667e644475138f97fa30b816f122544fa9c43284a99accfff5` | held-back | False | True |

## Direct Blob Checks

Each content-addressed store blob was checked by its expected digest; missing or unreadable does not establish that no other copy exists.
- `7f4dc4f4b7f6abe54a6417a2bf08732f272c490b6ebd03d39d86b757f06ebc4e`: FileNotFoundError
- `5c7bde517a81aa7ff3f6d70af2900a987bb27ac8439b4bf05bd5f4903291f200`: FileNotFoundError
- `2a3a4a505297d3aac67ecb71d63ecb84bbbeefd78cf130ca0bfa33180f4f1f4c`: FileNotFoundError
- `512b4f8c5a1a57b2f7422228541a37f66e69b54826ae6af99d3f372f312335a7`: matched
- `500acb5fb7dcb3f09793e6b3c89160c345cfca96b0a83dad5bd2c6a665503ac0`: FileNotFoundError
- `84178a877ffd1aa1e70d24ee6dadb663adb2c4ebf3c7cd9f403794f77ea31373`: FileNotFoundError

## Current Server Files

Current peer versions checked by SHA-256; a mismatch does not search peer history.
- `7f4dc4f4b7f6abe54a6417a2bf08732f272c490b6ebd03d39d86b757f06ebc4e`: different or unavailable
- `5c7bde517a81aa7ff3f6d70af2900a987bb27ac8439b4bf05bd5f4903291f200`: different or unavailable
- `2a3a4a505297d3aac67ecb71d63ecb84bbbeefd78cf130ca0bfa33180f4f1f4c`: different or unavailable
- `500acb5fb7dcb3f09793e6b3c89160c345cfca96b0a83dad5bd2c6a665503ac0`: different or unavailable
- `84178a877ffd1aa1e70d24ee6dadb663adb2c4ebf3c7cd9f403794f77ea31373`: different or unavailable

## Local Git HEAD

Read-only examination of the local HEAD version for each unresolved path. HEAD is earlier than the unpublished records; a mismatch does not search older commits, pack recovery, or other copies.
- `7f4dc4f4b7f6abe54a6417a2bf08732f272c490b6ebd03d39d86b757f06ebc4e`: different or unavailable
- `5c7bde517a81aa7ff3f6d70af2900a987bb27ac8439b4bf05bd5f4903291f200`: different or unavailable
- `2a3a4a505297d3aac67ecb71d63ecb84bbbeefd78cf130ca0bfa33180f4f1f4c`: different or unavailable
- `500acb5fb7dcb3f09793e6b3c89160c345cfca96b0a83dad5bd2c6a665503ac0`: different or unavailable
- `84178a877ffd1aa1e70d24ee6dadb663adb2c4ebf3c7cd9f403794f77ea31373`: different or unavailable

## Other Current Peer Files

Read-only SHA-256 comparison of current peer files; errors and mismatches do not search peer history.
- g1-m12: none matched
- g1-m13: none matched
- g1-m16: none matched

## Additional Current Peers

Read-only digest comparisons; errors and mismatches do not search history.
- g1-m02: none matched
- g1-m11: none matched
- g1-m14: none matched
- g1-m17: none matched


## New Retained Files After Earlier Inventory

Checked 5 retained files with change times after the earlier inventory, skipping 0 unreadable or larger than 16 MiB. Change time and concurrent replica updates make this a partial check.
- `2a3a4a505297d3aac67ecb71d63ecb84bbbeefd78cf130ca0bfa33180f4f1f4c`: []
- `500acb5fb7dcb3f09793e6b3c89160c345cfca96b0a83dad5bd2c6a665503ac0`: []
- `5c7bde517a81aa7ff3f6d70af2900a987bb27ac8439b4bf05bd5f4903291f200`: []
- `7f4dc4f4b7f6abe54a6417a2bf08732f272c490b6ebd03d39d86b757f06ebc4e`: []
- `84178a877ffd1aa1e70d24ee6dadb663adb2c4ebf3c7cd9f403794f77ea31373`: []


## Refreshed Retained Inventory at 19:39

The managed full inventory completed: 1,212 regular files, zero unstable or unreadable entries. Of the five hashes missing from the checked blob location, 0 matched this refreshed inventory. This is a point-in-time hash search of retained files, not proof no copy exists elsewhere. The bounded local Git history search also completed; see `unpublished-git-history.md`.


## Current Source Lanes

Read-only checks of four targeted paths across five current source lanes; the lanes can move, and missing matches do not search archived or other snapshots. Checked 25 readable files.
- `2a3a4a505297d3aac67ecb71d63ecb84bbbeefd78cf130ca0bfa33180f4f1f4c`: []
- `500acb5fb7dcb3f09793e6b3c89160c345cfca96b0a83dad5bd2c6a665503ac0`: []
- `5c7bde517a81aa7ff3f6d70af2900a987bb27ac8439b4bf05bd5f4903291f200`: []
- `7f4dc4f4b7f6abe54a6417a2bf08732f272c490b6ebd03d39d86b757f06ebc4e`: []
- `84178a877ffd1aa1e70d24ee6dadb663adb2c4ebf3c7cd9f403794f77ea31373`: []

## Remaining Available Peers

Read-only digest comparisons; errors and mismatches do not search history.
- g1-m03: none matched
- g1-m07: none matched
- g1-m10: none matched
- g1-m21: none matched
- g1-m22: none matched


The observed-tree search completed: 4,748 tree objects parsed without errors; two candidate blobs were readable and neither matched the unresolved digests. Two target paths had no candidate in the observed tree set. This does not search unobserved historical trees or all packed objects. See `unpublished-observed-tree-search.md`.

## Additional Stale Peers

Read-only digest comparisons; errors and mismatches do not search history.
- g1-m01: none matched
- g1-m04: none matched
- g1-m05: unavailable (CalledProcessError)
- g1-m06: none matched
- g1-m15: none matched
- g1-m18: none matched
- g1-m20: none matched


## Meaning of Unpublished Notices

The inspected `engine-refresh/👀️unpublished/🦀️.rs` notices record the local content hash, mtime and winner after a path remains unpublished; the watcher does not itself archive the file bytes. A notice proves that those bytes were observed at that time, not how or whether they were later overwritten. Separate follow logic may retain or hold conflicting content, so neither the watcher nor the missing search matches alone proves a particular loss mechanism.


## Retained Changes Since 19:39

Checked 23 stable regular files with change times at or after 19:39 UTC; 0 were skipped or unstable. Ctime and concurrent writes make this a partial check. Matches: {}.


## Drift Audit Availability at 21:19

The attestation reported a running drift cycle with only 23 checked rows and an old last-progress time. The inspected current replica source explicitly runs drift slices only when not receive-only, rebaseline is inactive, the manifest is settled and no proof is running. Therefore the currently unsealed receive-only mode is a sufficient reason for this audit not to advance; `running: true` is persisted cycle state, not evidence of active scanning. This does not establish why earlier scans stopped or verify any unexamined files. Do not treat the old 23 checks as a complete preservation audit.

## Refreshed retained preservation at 01:27 UTC

The managed preservation pass read 1,532 retained files, with 1,442 unique content hashes and zero skipped, and the same-machine mirror verified 1,608 saved payloads. None of the five previously unmatched notice hashes or the two missing merge-base hash prefixes appeared in the preserved object names. This is a point-in-time search and is not proof that no other copies exist.

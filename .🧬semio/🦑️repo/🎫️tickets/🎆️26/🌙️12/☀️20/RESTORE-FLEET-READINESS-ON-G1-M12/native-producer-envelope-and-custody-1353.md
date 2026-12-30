# Peer native producer, envelope and current custody

## Exact authenticated source scope

Scoped g1-server mesh reads and independently checked archived Git blobs matched four self-check and re-export files, five Cargo manifests and three worker readiness files. The readiness observation owner, readiness schema and worker collector differ from this checkout. The five manifests and four initial seams match this checkout. These are exact peer working file observations, without an authenticated accepted source cut.

| Observation | Run | Receipt SHA-256 |
|---|---|---|
| Self-check, Store context and worker re-exports | `20261227T134110189Z-6657-5plid9` | `76bb7e62839aa2ec10883efac3e0c719a961ef3179cbeb8a945194ab8c4974e4` |
| Five dependency manifests | `20261227T134628078Z-54062-q2bxph` | `73c16dd2edc035a01555c7c661f823fdc4c4172365dd832b057a0ccd6552da7b` |
| Observation, schema and worker collector | `20261227T134628079Z-54063-e1p2ej` | `3407fa439cc7b90b7f4a289557a8b44e0a0697f1ba1b994707ab044b0cf82ad9` |

The [composed producer patch](peer-native-producer-composed-1350.md) covers nine Rust sources and five manifests against those pinned peer preimages, with the archived lockfile composition separate. Exact patch replay, all nine syntax parses, and all five TOML parses passed. The peer worker-read policy remains at 4,000 ms and the inherited roster Store gate remains at 5,000 ms. No Rust package compilation or executable self-check has run for this producer.

The shared resilience schema on g1-server differs from the archived and local schema. The [native schema draft](peer-native-selfcheck-schema-1348.py) therefore adds a distinct native result definition on the authenticated peer bytes and preserves its existing generic SelfCheck and all other definitions. Success requires five versioned owner digests and an embedded source digest. Failure cannot supply readiness policy evidence. Run `20261227T134948000Z-82713-upy8uw`, patch SHA-256 `3e884c0f728485580af568887d2f2ac88d245c7796574d1c038bc82ca0b82b4f`. The [evidence adapter](peer-native-selfcheck-1349.ts) also requires a successful child exit and a matching independently observed native source digest. It supplies binary and cut identities only from its parent input. Thirteen cases passed with the repository validator and independent AJV, including failed child, missing or extra owner, invalid source, child-supplied cut and duplicate field. Run `20261227T135212408Z-3585-hm7x34`.

The [five-owner scratch staging and selection](peer-five-stage.md) used the witnessed acceptance and a signed synthetic expectation. It rejected Store-owner mismatch and revocation immediately before commit or selection. Independent verification confirmed the staged and retained preimage bytes. The harness uses a synthetic self-check. Actual Rust emission, trusted parent evidence, protected execution handoff and a production accepted issuer still require integration.

## Held working scope

A bounded scan of the saved 42,324-entry queue found 14,689 present regular files outside private namespaces. The exact preserved Git index identifies 13,834 as tracked and leaves 855 untracked. Git ignore classification split the untracked paths into 648 ignored and 207 nonignored files. The initial direct Git query timed out, so the final scan used the checksum-verified private index to narrow the query before testing ignore rules. The live index matched its preserved fingerprint before and after the observations.

All 648 ignored files, 9,285,141 bytes, match the held queue operation by exact content, byte length and executable mode. In the nonignored group, three files match the queue and 204 differ. All 204 are already covered by the pinned exclusion scope and have byte-verified copies of the currently observed variant in private custody. No additional copy was required. This is coverage of the queue intersection and does not describe ignored files elsewhere.

| Check | Run | SHA-256 |
|---|---|---|
| Ignored path selection | `20261227T134254367Z-22326-6h68q8` | `b3e474c23031cba2427b93030e7930a9fddbe1750fb80a9fb2342a377d8f4371` |
| Ignored content and mode check | `20261227T134343529Z-29438-lfjrrz` | `1ede26c45f1eadf7111b6ee9bad6b02785e22cf698d05e66363be9ddabbf2652` |
| Nonignored held variants | `20261227T134429153Z-35924-fmj9ws` | `9408bd368f1a9ad2b7d0801fa65e4be4ebeaf775d783cefe24cd9f787c6c720c` |
| Physical custody readback | `20261227T134535311Z-45884-6fhpiu` | `86b9e79721fd0c98d052424afd64c216ab17d66039b638eb80cfd9d782fbafad` |

## Admission

The capacity-governed Rust custody probe remains live at handle 78095 and reported waiting for memory after 1,200 seconds. No compile result exists. The latest scheduler listed 15 workers, zero g1-m12 registrations and zero retained-lane advertisements. Disk remained hard at 10,713,739,264 bytes free. The local synchronization hold, Git refs and all remote work were left in place.

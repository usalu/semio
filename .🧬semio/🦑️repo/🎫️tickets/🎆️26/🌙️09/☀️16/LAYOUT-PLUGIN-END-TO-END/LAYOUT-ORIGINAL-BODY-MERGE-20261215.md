# Layout original-body merge (2026-12-15)

## Verdict
The 02:47 rewrite of `original-body/🦀️.rs` was not a move of items into other crates. It was a stale revert.

- Every one of the 30 missing items (`LayoutOriginalActorJob`, `LayoutOriginalEnvelopeAdmission`, `LayoutOriginalReplay`, `LayoutOriginalReplayRecipient`, `LayoutReplayInitializer`, `LayoutHydrationTransfer`, `prepare_original_query_job`, `LayoutEdgeExpected` re-export and the rest) exists only in the sibling `#[path]` files (as references) and in the lost copy. A grep over `✏️s` and `🧰️framework` found no other definition.
- The 127-line file is essentially the committed `HEAD` version, which is 119 lines.
- Its "new" logic is the older, simpler design. Examples: the `advance_pair` reserve ignores `maximum_items`, it checks work with `maximum_work_units`, and it drops the `Transferred` phase.
- The framework helper `RetainedPersistedDocumentHydration::admit_original_envelope` was re-added at 02:38. It is the helper that the stale file calls.
- The same pattern shows up in other files overwritten by stale versions (see below). Their newer copies sit in `.cache/f/lost`.

## Merge
- `🔎️original-body/🦀️.rs` was restored from `.cache/f/lost/1797297192768-000000-g1-server/…` (1060 lines, 82418 bytes).
- The lost copy's `advance_pair`, `admit_envelope`, `drive_pair`, hydration transfer, close steps, replay, actor job, query factory and tests are all kept.
- Decision on the current-only code:
  - The lost copy's `admit_envelope` inlines the birth with `PersistedDocumentHydrationTarget::Envelope`. It also checks operation, generation and `envelope_identity_matches`.
  - The framework helper `admit_original_envelope` births with `Store { generation: 0 }`.
  - I kept the inline path, because it is the stricter one and it matches the sibling files and the tests. The helper is still in the framework, and nothing in this crate calls it any more.
- Before the restore, the stale file was saved to `🗑️generated/claude-1214/ob-rewrite-0247-backup.rs.txt`.

## Other files that had to be fixed
The restored crate failed on one root cause, `LayoutSnapshot: OriginalArtifactPackReceiving` not implemented. Fixing it exposed more stale files.

1. `🧬️schema/📸️snapshot/🦀️.rs`
   - Added `#[path = "🫴️receiving/🦀️.rs"] mod receiving;`. The receiving file existed but was never mounted.
   - Added the `semio_framework_dsl_record_derive::DslOwnedReceiving` derive to `LayoutSnapshot`.
2. `🧬️schema/🦀️.rs`
   - Restored from `.cache/f/lost/1797302925287-000000-g1-server/…`. It had been overwritten at 03:48 and the `DslReceiving` derives on the child types (Page, Spread, ImageLink, TextStory, styles and so on) were dropped.
   - A backup of the stale file is at `🗑️generated/claude-1214/ob-schema-0348-backup.rs.txt`.
3. `📸️snapshot/🫴️receiving/🦀️.rs`
   - `Self::__DSL_ENVELOPE_ID` became `crate::LAYOUT_DOCUMENT_SCHEMA`. The derive does not generate that constant for this type.
4. `✏️editor/🎮️commands/🦀️.rs`
   - Mounted `create_page_drawing`, `page_drawing_create_runtime` and `page_genesis`.
   - The command-runtime and the retained-command-factories need them.
5. `✏️editor/🎮️commands/📦️packages/🦀️rust/Cargo.toml`
   - Added `semio-framework-artifact-reference`. `page-genesis` uses it.
6. `🧰️framework/…/🏪️store/🚪️io/🦀️.rs`
   - Re-exported `OriginalSnapshotPackContiguous` (the lost copy from Dec 14 19:43 had it).
   - `page-genesis` imports it.

## Not touched
- `semio-s-artifact-draw-drawing-editor-tool` (ByteReadRange) is left to the other agent.
- The Dec 14 17:51 revert of the commands root and manifest dropped the `page-command` and `window-actions` split crates. I did not restore it. The commands crate mounts the older `commands-2/3/4` layout, which compiles.
- `snapshot/🔎️original/🦀️.rs` (`OriginalLinkQuery`) is still unmounted. Nothing uses it.

## Verification
Both runs were `repo cargo --store=shared --configuration=prototype --language=en -- check … --message-format=short`.

- `-p semio-s-artifact-layout-original-body`: exit 0.
- `--workspace` on the Layout workspace: exit 0 (finished in 1m24s).
- I only ran `check`, so no tests were run.

Source caps for the crate:

| Measure | Value | Cap |
|---|---|---|
| Files | 9 entries in the directory (7 `.rs`, 1 `.json`, `📦️packages`) | 32 |
| Bytes | 171582 | 262144 |
| Active lines | about 1837 | 4000 |

## Risk
Stale reverts keep landing from the replica. `🔎️original-body/🦀️.rs`, the Layout schema and snapshot files, and the editor-commands root and manifest may be overwritten again. If `semio-s-artifact-layout-original-body` regresses, compare against `.cache/f/lost/1797297192768-000000-g1-server`.


## Recovered authenticated owner sources (2026-12-21)

The shared store journal records g1-m17 segment `000000000044.jsonl` with three exact put blobs, all retrieved with `repo replica conflicts --show` and independently SHA-256 checked. The later stale reassertions explicitly name each complete hash as their base.

- Original body: `edd8074f07d3566a0749cfbc6bb634b992d352ebacdf156072aa8b46f5d3a763`, 82,418 bytes; includes replay, actor, hydration transfer, pair drive and query factory.
- Snapshot schema: `b085e41c2902369b83afe4ec1bb663c4791d950df2bad5991a8db9527f0c80d6`, 11,357 bytes; includes `DslOwnedReceiving` and the receiving module mount.
- Drawing source: `a1c6f9f1a255d587793d70cb624e184cc907379798865a9caba7bf00d0603d50`, 6,725 bytes; includes `ChildRefFields` and `PostApplyEdgeRef`.

The retained original body cuts and authenticated peers g1-m02/m13/m15/m16/m21/m22/server instead contain the stale 10,801-byte `8e98ba23…` body. No newer owner for these paths appeared in the surviving journal segments.

- Schema root: `de068e145c85e4a60fcf4def76eacaf90fe0fc9db86a742ccae51d9aa09affa5`, 48,191 bytes; derives `DslOwnedReceiving` on nested Page, Spread, ImageLink, TextStory and style records. The stale reassertions name this hash as base. An older g1-server pre-revert blob `ed6cb3e8b54a7ad3d64844ebd9f12ac03e3341e784ec3a484b8f02c00b586338` lacks these derives and is not the restored owner.


## Standalone Cargo lock resolution (2026-12-21)

The standalone Layout `Cargo.lock` needed the existing `semio-framework-replication-retained → semio-framework-value-native-decoding-loan` manifest edge. The decoding-loan package was already in the lock. A package-by-package comparison with the pre-edit lock confirmed this was the only change: no package versions or other dependency rows changed. Managed network-enabled locked metadata seeded the already-locked registry inputs, and the subsequent `repo cargo ... metadata --locked --offline --format-version 1` passed as run `20261221T002829335Z-14620-s73ecb`. This verifies resolution, not compilation of the restored owner.

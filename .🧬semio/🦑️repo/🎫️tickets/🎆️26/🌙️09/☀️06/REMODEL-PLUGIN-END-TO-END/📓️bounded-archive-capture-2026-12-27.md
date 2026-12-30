# Bounded archive capture and typed refusal

The ReadDocumentArchive producer measures the whole archive using actual member lengths before printing the parent. It keeps the sealed head when it fits, omits only that optional acceleration record if the headless archive fits, and returns document-load.too-large when neither projection fits. The budget remains DOCUMENT_ARCHIVE_MAXIMUM_BYTES intersected with COMMAND_MAXIMUM_BYTES minus 32. The trait default checks the encoded archive and returns the same typed refusal; it does not bypass the budget, although other implementations may encode before their check.

The store selects one owned history seal and lends that same value for both the headed measurement and eventual headed print. The headless measurement and print use no seal. Its immutable envelope borrow spans measurement and printing, and the child composition checks event-maintained parent generation and child content generation around member collection and capture. The existing seal validation checks history position and open transaction/reprojection/supersession conditions. This prevents a second seal from being selected between projections; native integration tests are still required to verify the complete path.

The read transfer preserves the guest fault as DocumentArchiveFaultError. A current writable folder save handles only plugin.document-load.too-large by setting the existing too-large status and aborting that write; a superseded or suspended entry is not updated, and unrelated faults retain their previous path. This preserves the live document and last durable folder contents. The separate acknowledgement correlation issue remains documented in 📓️save-outcome-authority-seam-2026-12-27.md.

## Validation

- Independent Bun archive framing oracle: 1 test, 5 assertions; neutral exact fit, +1, captured-sized and headless-refusal vectors. The captured-sized vector models total bytes, not the actual constituent pack and SPR.
- Typed transfer test: 1 test, 2 assertions after implementation. Neutral renderer refusal fixture: 1 test, 10 assertions, including current, stale, suspended and unrelated errors.
- Existing browser capture adapter suite passed 4 tests, 20 assertions earlier. A later rerun was blocked by a missing shared live World3dHost import unrelated to these changes.
- Native not compiled or run while release capacity is held. Focused selectors: package semio-os-channel, integration target large-document-archive, tests archive_extent_matches_neutral_vectors_and_refusals and projected_archive_head_budget_matches_neutral_boundaries; package semio-os-store-sync-tests-2, lib test supersede_replay_tests::bounded_pair_preserves_history_and_uses_head_only_when_it_fits.
- Full archive-copy run 20261227T024059631Z-85342-dpumcn was the pre-implementation red run: typed test failed as expected, and two existing cases expected numeric operation 1 while actual u64 ID was 1n at archive-copy/🟦️.ts:28 and :50. The typed test was rerun successfully after the change; the parent owns full-width fixture maintenance.

## Live production files and SHA-256

Hashes captured together for review on 2026-12-27; the shared worktree can subsequently change.

- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🗜️codec/📚️archive-and-pack-codecs/🦀️.rs` — `d29f26184c5e8658ae7881bc92fdd991f12570fe1925f8ce17ab4c0410e50d48`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🦀️.rs` — `018389b711ddce64bd4a9dc3bb0ca345e51e98d4066af826235b62e2c82a4e0b`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🦀️.rs` — `db0760b9fad14eea1032af1168bb98a6738fa60a15bd89ae81e81725e7de6d59`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/📝️text/📦️document-spr-pack-and-history-composition/🦀️.rs` — `26e3556cf9bdee02721fb0e7ffbe176143586632d50fd41cd2fab62c4e4a3311`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/📝️text/🦀️.rs` — `bf97dcc77f2b88a2837ad1e1fc720eeb0739efc6e33c419ebcc38fac87823ffc`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/📑️delegating-operations-and-publication/🦀️.rs` — `37ceb76e6177c37f573c48cce8db45404c0cc15adf4d9753528b04d8b1126acd`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪆️children/📥️staging/🧵️instance-root/🦀️.rs` — `ff4495128afe3d4ac3695430784b409c8f04b6773d8ca89f517a26be502199ba`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs` — `bb2bfb6311e5181a37c563ca1aabda4cdd49808a4926802b7f143f1febebf8c7`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs` — `ed2ef14ae92fb8cee73281303fba7a0e93d79282c9ef4dc9508c3c101cbaad9b`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands/🦀️.rs` — `e9a41fa5e20152b85ab8c881ee59641b8dc5755640ee5be71d046ab11892f588`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/🔏️archive-owner/🟦️.ts` — `ecc4d98936820a74371a5ac99c96c84fe6b65267d83f9626a2737da3ecb06743`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/🟦️.ts` — `069f6ce7bb8870508011f2ca9ae33d89290177cbc84b74fe92ee4d595b77376b`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/💾️saved-state/📏️document-size/🚦️status.ts` — `fcdbde34d2f61bf9a3cad6002486f97ea9923969623f40b97048e7aedcb1947b`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/💾️saved-state/📏️document-size/🟦️.ts` — `a09f8834c8390e650dff6b46806bf16e43e03eed2e191e1a111b5d1d5c77e270`
- `🧰️framework/🔨️modules/🧾️app-channel/🧳️archive-transfer/🟦️.ts` — `26d9f5c862563e2a9ab3f6700154f82587265d0c7e5ce2c7a10d706e791b74a1`

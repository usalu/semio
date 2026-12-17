# Promotion replay contract audit

Read-only inventory at 19:57 UTC, using `readSealedStatusFactsV1` (all paths, not its ten-example view). Live versus held source SHA-256 values below; backup values are exact matching paths in local `.cache/f/lost`. A matching held/lost copy does not establish that overwriting a later live edit is safe. Directory/absent denotes metadata rather than a file digest.

## 1. 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts

- Live: e00ef3b1b8ed8e3885c75f134a91251412d6189418d3bd71e0166e017b114744; mtime 2026-12-13T19:20:34.177Z
- Held: c0df83b7e5729a85d49d72692380e0c692a0f7df5b2d3e1f5e8865a7f0b3d541
- Lost: ac76ff4e171460aaf05fbc9ec7b8885fb3823ddef056144429acab963697594a (.cache/f/lost/1796958644679-000222-g1-server/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts); ec9573355cb2cd9c1e3562e387e976bf5123da2e9c8c405b2f96112d314d5f58 (.cache/f/lost/1797049983499-000000-g1-server/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts); 6f5929031febe4d4aa358f490b1aca11e47c5ef7198516aefc5f1790c0789046 (.cache/f/lost/newer-code-20261210115622965/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts)

## 2. 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts

- Live: e0954cece0c07643e17076bac3d5165b3469dc06fdcc3af38839a7b958c3d152; mtime 2026-12-13T19:24:48.390Z
- Held: 329039dacd1ac06a60f2c1b160f3bbb71a10505416341ae77011e3579b228006
- Lost: d160838a28cfea86944cf90bd144127782f16a7685604824353ff099457a4e9a (.cache/f/lost/1796960220253-000226-g1-server/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts); 06efb2603cac8ebc555b7d3d466784e1cd991d780adbd080f387449e661870b4 (.cache/f/lost/newer-code-20261210115622965/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts); c6e4fcfc914fcc35ffb70d2c097e614674dd41e5baf203463f9409e22479a85b (.cache/f/lost/1797069682853-000000-g1-server/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts)

## 3. 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🟦️.ts

- Live: a0edc63ee495d013a2e4207238fd90c0c5cfca8bde88a9363eb0ac24c535f1f3; mtime 2026-12-13T19:20:38.990Z
- Held: feb7071f8c45e0c051fc671442118547af62ddaf5b4f83a7b2be331d5ccdbc43
- Lost: none found

## 4. 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json

- Live: 256e170a8944c9b7b21a476719afb7372560e22ba1d0d00b13af80e1cbf12248; mtime 2026-12-13T19:19:54.199Z
- Held: bb2f692ea8d8cdba115ca0ea33a367f765558bf8d0c2fc9d0dd410891a96e7c1
- Lost: 5c23238bbd7c595746425d0e6678cca529d8d75efa0efcaf7a6525f98381ce56 (.cache/f/lost/1797106638495-000000-g1-server/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json); 216fe50ae294c66494df17a98f1c76bd573be581e0a9ca87f1af632fb43ec6de (.cache/f/lost/1796960220365-000048-g1-server/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json); 1c0061d30a507513041b58300395972a7ed8d95f8195460f2e6e350f0d1a3977 (.cache/f/lost/newer-code-20261210115622965/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json)

## 5. 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/👁️existing/🟦️.ts

- Live: 226e86d6b5ffc32d02f2ccdb37e0249257dd604e3a84b9aa7093c42587abc631; mtime 2026-12-13T19:00:26.279Z
- Held: 192c54c92306efaa5c8be9b34dfd8e351f2c561fc720e5e51fc502b6dbf4dcdb
- Lost: none found

## 6. 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📜️journal/🟦️.ts

- Live: ea0662d726384a495615eaa939042e911858c097b9b75674f4fca1bbb54dd8a9; mtime 2026-12-13T19:00:26.268Z
- Held: 1107b87628e1a4b2767282d388f41b93b6a2db7fb3b0606f06bdfea65b08ea50
- Lost: none found

## 7. 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts

- Live: 1fe8e4625ede65285197a4b016f46b0606a707845dce0cb36f0f233b509859ad; mtime 2026-12-13T19:00:26.264Z
- Held: 7b8073a02184dfedc312c85e745737f683fe92be25c85d0ff92434e928e8e571
- Lost: none found

## 8. 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️.json

- Live: f35cafc0c05e6a4401e4777dc13ecd2702bfe557126c0eaf1da7e4f1e265c061; mtime 2026-12-13T19:00:26.268Z
- Held: b23ebe0e6e2deaf353565c97872be77361d63004a2df3ce470ac5d2231c654b3
- Lost: none found

## 9. 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🏷️names/🟦️.ts

- Live: aacb16064b854789e59c9823fbd85109336449d601ae1bc9cd7e92d6051a302d; mtime 2026-12-13T19:16:58.345Z
- Held: e557dbc509de10bd2887ea51e40599c567d49f692f0598722d6535a4c6555fa8
- Lost: none found

## 10. 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts

- Live: 6c911f57b70a18ac5755e73c9c59a6491ae4446b302d88f3a2f7b630dcd1c6a7; mtime 2026-12-13T19:16:58.326Z
- Held: 0736014c03a4a729a4e1cd02caf8fb7660681cedcbb9bc349f965c0be4a259e7
- Lost: none found

## 11. 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts

- Live: 27b8b5337d23d898b81c947be3956ee34daa87dcd1715a8785d4d5784eec159d; mtime 2026-12-13T18:43:24.902Z
- Held: 27b8b5337d23d898b81c947be3956ee34daa87dcd1715a8785d4d5784eec159d
- Lost: 14d6951e77f1cc9a52fbd9c135dee0b758ffb857853cb9c0770932e7e52ad458 (.cache/f/lost/1797049995811-000000-g1-server/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts); 158e6bb5315b7d916bc17ed237ac777d94f2a398f4787626b698d836e0523b9d (.cache/f/lost/1797186756452-000000-g1-m03/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts); abab30fd8cfc334bf825c5a631f3adb0a3c912ab3442b6b887931191a950bbba (.cache/f/lost/1796964426129-000003-g1-m14/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts)

## 12. 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts

- Live: 74061bdffafb97fefb56c566744ef644d872dd893a92c866e045c80db4e2d69a; mtime 2026-12-13T19:32:34.520Z
- Held: 360ba1540ea31f9d0dbad17bab34d2e20b512557aa0a84c4c4391487bd4ecae3
- Lost: d7d75528590c37880893c3c5aabce61454c3c0992b821be26d1ca574ba3945a9 (.cache/f/lost/1797185684747-000000-g1-m03/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts); 01ccc89fcb7739e28f3e76115c70f5a2e1a3326f7d3e4bf6eaaad852e51f858c (.cache/f/lost/1797049991783-000000-g1-server/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts); 8693b5cb7698aa3d23da81085c7a4b559a2664abebf08b083b0f9de006c25adb (.cache/f/lost/1796964159820-000001-g1-server/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts); 3e68f85b0f19bf2c1468480610cb583c1af50a33fab3deee46dbd3149ccd8d80 (.cache/f/lost/1796961097600-000000-g1-m03/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts); 360ba1540ea31f9d0dbad17bab34d2e20b512557aa0a84c4c4391487bd4ecae3 (.cache/f/lost/1797187148710-000131-g1-m01/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts)

## 13. 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🚀️launch/🟦️.ts

- Live: 27dac1293d2777ae7fbeb62b510df727cbd8ff055228862decfb92ddadb4fb27; mtime 2026-12-13T19:32:56.672Z
- Held: e639b7dea4791ec27db356a22d5865b607ea7cb0f5da373af25e7612dd0fd814
- Lost: e639b7dea4791ec27db356a22d5865b607ea7cb0f5da373af25e7612dd0fd814 (.cache/f/lost/1796965475348-000154-g1-server/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🚀️launch/🟦️.ts)

## 14. 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🛟️fallback/🧬️schema

- Live: directory; mtime 2026-12-13T19:13:30.062Z
- Held: absent
- Lost: none found

## 15. 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts

- Live: d0c9904d5be30caba6ea073f775c4715ac65e1ae7a484b1a3720159be55047b8; mtime 2026-12-13T19:32:34.517Z
- Held: 50905d3e32a49669ed6a62dcfb1101a6127d70e2bd7e272dbc13c271a347ed8a
- Lost: b00a5c22f6479008168b8c8d2e0c39067649d8a6d5bcb31d05bb8102f30cf355 (.cache/f/lost/1797185718618-000000-g1-server/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts); b678c779f806b50f7adaab356e0240bcb9c3042dac2d361ab67dde168ae30dc4 (.cache/f/lost/1796961741787-000000-g1-server/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts); 50905d3e32a49669ed6a62dcfb1101a6127d70e2bd7e272dbc13c271a347ed8a (.cache/f/lost/1797187148710-000132-g1-m01/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts); 085584b239bddcb4c5f6ad259ce65d5edf6be7098a4d9d53f4679dd613bda991 (.cache/f/lost/1797107815616-000000-g1-server/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts)

## 16. 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json

- Live: 760a7bc8c06d1fc996feb3750ba444352d13bd31836d3ccd77b6bb1f8fe39a27; mtime 2026-12-13T19:25:11.774Z
- Held: dbee1fab3fde35b4f7a7e0e2d9645323ac33500c25c90d865bc2d61730a43ecf
- Lost: 73efb58d8b91cdfc2bec69de2ea6f29f1494fccc1e72d72434ab6f61bd6fba9b (.cache/f/lost/1797091579666-000000-g1-server/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json); f5010651db59a284ca86e331d9325c863ea1c2a56836f93c338cd6b618359ead (.cache/f/lost/1796961617245-000012-g1-m01/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json)

## 17. 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️test-rust/⌨️command/🟦️.ts

- Live: 8931c273bd2462bf0e02a3186377fde522b8a20d07f90b7d5562ddb69bd271aa; mtime 2026-12-13T19:32:35.745Z
- Held: ee76e77eafe6703a8545a5b76d0ed9d2b03d618a7bae613578f00b9a5e59f1fd
- Lost: ee76e77eafe6703a8545a5b76d0ed9d2b03d618a7bae613578f00b9a5e59f1fd (.cache/f/lost/1797049992132-000000-g1-server/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️test-rust/⌨️command/🟦️.ts)

## 18. 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/🦶️footprint/🟨️.mjs

- Live: f4c26533b73bb3bf2c5866568c269f10615612bcc2dcd1f4175bf46b0df9733e; mtime 2026-12-13T18:49:13.856Z
- Held: 5cd759be4d44211bd5fe0eb07454a27d6e5779d36f89f2a69f0bf50a93827cae
- Lost: none found

## 19. 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🟦️.ts

- Live: 44da629f762c061e498f4a2348918598c119f8972c216ea2e782576cdda9c7e4; mtime 2026-12-13T19:28:16.293Z
- Held: 830562eedd89fa3bb2baca0975c2d36749832a16aab10086a92a205678665ce7
- Lost: d9611bfa010aacfeac93d4a0b44d8ecf301010214caa514f64f7501e69a9cf83 (.cache/f/lost/1796960074714-000000-g1-server/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🟦️.ts); a637d4c61fb2d079337d2cd5641d29839a9fad84c21af1ff69179427a3443103 (.cache/f/lost/1797112084402-000000-g1-server/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🟦️.ts); b436f2774c50261802c41ffd705643ed03271bdce8f3c6ac618fe935f82dad6c (.cache/f/lost/1796971477677-000000-g1-server/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🟦️.ts); 5e16ac9346f32c7839e6285ac7b759416ac86f5ea3a990bba88275f7db490198 (.cache/f/lost/newer-code-20261210115622965/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🟦️.ts)

## 20. 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🧬️schema/🔣️.json

- Live: dafd95a6f68ad92a7facef96cd3d1197def2bea4658f1ba94b41b4b4762a3e27; mtime 2026-12-13T19:27:52.604Z
- Held: 40991c4a5d429d5b69c61b5777c650923fc1a041b32ee2b20a34cb29a30e52c1
- Lost: be840fcc24accce1455e7c4be35c1e8ee4d963dc2a1e584ce60aecf85ac47a9b (.cache/f/lost/1797112084481-000000-g1-server/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🧬️schema/🔣️.json); 0476a69691dae5dbb18e60c8af73b86bc703b0de98b1dcc6e1a18e172a9b567d (.cache/f/lost/1796961097600-000003-g1-m03/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🧬️schema/🔣️.json)

## 21. 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧬️schema/🔣️.json

- Live: 77827f29b9acaef9f26fc122974c6662519a7689e3f9e7a8f7dfa7c4feab22e2; mtime 2026-12-13T19:40:27.004Z
- Held: d697ca768c07d1f81a01c6dc2b5b50287ba3ee1e3ef3bb8e1c6457f55d2b8056
- Lost: 73027b58a9e7e3c541a20884420fefc564818381fe8611af33c059983bcc5915 (.cache/f/lost/1797049989824-000000-g1-server/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧬️schema/🔣️.json); f5381ac3fceeafdf8dc737c78b94be8fa1eaa1c8fd87c59d05ad1b8c07f584b6 (.cache/f/lost/1796960095587-000139-g1-server/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧬️schema/🔣️.json); 3db8129731ae98264e9aa003465d5f971e0991661cae545b3961544a20f1c30c (.cache/f/lost/newer-code-20261210115622965/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧬️schema/🔣️.json)

The active sealed digest was `8f6718f2149fe20a3c4958da64a6570914fd0eb53a2bf419fbb3be0740b5766e`; its 21 paths are differences, not 21 independently established faults. Live trampoline requires `claimBackgroundPromotionV1` and `nameBackgroundPromotionV1`, both absent in live promotion and present in held promotion `360ba1540ea31f9d0dbad17bab34d2e20b512557aa0a84c4c4391487bd4ecae3`. Live promotion is `74061bdffafb97fefb56c566744ef644d872dd893a92c866e045c80db4e2d69a`. Held/live promotion differs by 125 held-only versus 12 live-only lines, including other lock and canary logic; replacing it is not merely adding two exports and is not proven to reconcile all 21 differences.

Guard plan: preserve live bytes privately, verify live SHA and mtime immediately before any authorized source change, compare held with lost and later author edits per path, and stage the coherent contract privately with dependency and isolated tests first. Never write daemon, active runtime, pointers, or replication configuration during this audit. Activation requires a separate coordinated workflow.

## Classification and limits

Promotion, trampoline launch and Rust test command have replay-timed live mtimes and held bytes equal to a lost preimage; they are source-recovery candidates, subject to checking no intervening edits and a coherent dependency closure. The trampoline has multiple different lost versions and cannot be selected by timestamp alone. The replica schema has a post-replay mtime and must preserve later changes. The other paths mostly predate the replay and include changes subsequent to the held source; drift against the active seal alone does not make them rollback casualties. The fallback schema is a directory and requires separate child-level inventory. The authorizers file matches held source, although it differs from the active seal.

Before a coordinated repair, inspect the incident replay manifest for each candidate and its exact incoming/preimage hash, preserve the current files outside the worktree, then compare-and-swap only if both SHA-256 and mtime still match. Verify the matched trampoline/promotion contract and affected isolated tests against a private staged cohort. Re-evaluate the drift and normal promotion gates independently; no activation, daemon, or replication changes were performed here.

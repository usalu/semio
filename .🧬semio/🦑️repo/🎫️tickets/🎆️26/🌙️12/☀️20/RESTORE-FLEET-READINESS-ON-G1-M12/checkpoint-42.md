# Batch local checkpoint observation

This is a digest-validated local checkpoint, not a current store-head assertion. The `files` column is the persisted local row; the queued row, when present, is the saved manifest row. The persisted cursor map is not the live heartbeat cut. The WAL was not replayed; a nonempty or changed WAL prevents treating this as the complete persisted state. Peer samples and local captures are observations at different times. No live or store content was changed.

Generation: 8997; payload SHA-256: `12f0d95b1c9e20f2cb59fbc4cbdd33b8f4c2941c79141e99b7cf01c5b6ed6924`; same checkpoint as single-path observation: True.

Persisted `memo:cursors`:

```json
{
  "g1-m01": {
    "bytes": 349787,
    "segment": 105
  },
  "g1-m02": {
    "bytes": 124545,
    "segment": 122
  },
  "g1-m03": {
    "bytes": 1493494,
    "segment": 129
  },
  "g1-m04": {
    "bytes": 684748,
    "segment": 140
  },
  "g1-m05": {
    "bytes": 1100904,
    "segment": 76
  },
  "g1-m06": {
    "bytes": 791614,
    "segment": 145
  },
  "g1-m07": {
    "bytes": 770041,
    "segment": 27
  },
  "g1-m08": {
    "bytes": 1416925,
    "segment": 106
  },
  "g1-m09": {
    "bytes": 0,
    "segment": 0
  },
  "g1-m10": {
    "bytes": 511993,
    "segment": 31
  },
  "g1-m11": {
    "bytes": 246342,
    "segment": 211
  },
  "g1-m12": {
    "bytes": 119298,
    "segment": 110
  },
  "g1-m13": {
    "bytes": 598094,
    "segment": 30
  },
  "g1-m14": {
    "bytes": 1226137,
    "segment": 131
  },
  "g1-m15": {
    "bytes": 1698752,
    "segment": 39
  },
  "g1-m16": {
    "bytes": 1075699,
    "segment": 24
  },
  "g1-m17": {
    "bytes": 1136246,
    "segment": 47
  },
  "g1-m18": {
    "bytes": 915957,
    "segment": 8
  },
  "g1-m19": {
    "bytes": 108320,
    "segment": 0
  },
  "g1-m20": {
    "bytes": 1612904,
    "segment": 8
  },
  "g1-m21": {
    "bytes": 111501,
    "segment": 2
  },
  "g1-m22": {
    "bytes": 1639477,
    "segment": 1
  },
  "g1-server": {
    "bytes": 1004875,
    "segment": 1495
  }
}
```

| Path | Files row | Queued row | Matches of checkpoint basis | Peer sample |
| --- | --- | --- | --- | --- |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/IMAGE-HANDOFF-MOUNTED-0157.md` | `absent` | `absent` | none | unavailable |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/PAGES-RELEASE-2026-12-26.md` | `absent` | `absent` | none | unavailable |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/offline-browser-owner.mjs` | `absent` | `absent` | none | unavailable |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-READINESS-ON-G1-M12/custody-fast-test.py` | `absent` | `absent` | none | unavailable |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-READINESS-ON-G1-M12/custody-plan.md` | `absent` | `absent` | none | unavailable |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-READINESS-ON-G1-M12/fleet-integration-2026-12-27.md` | `absent` | `absent` | none | unavailable |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/NOTE-INFINITE-CANVAS-PRODUCTION-READY/📓️claimed-download-contract.md` | `absent` | `absent` | none | unavailable |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/NOTE-INFINITE-CANVAS-PRODUCTION-READY/📓️export-cancellation-journey.md` | `absent` | `absent` | none | unavailable |
| `.🧬semio/🦑️repo/🚧️blockers/g1-m12.jsonl` | `put 1797914970699-000000-g1-m12 197fc167e0abcb5f361e1660720329d82a93e52f1074aef417bed1dc0a74b59c` | `absent` | none | unavailable |
| `✏️s/Cargo.lock` | `put 1797915230679-000000-g1-m14 fb89c7d9fd9e5e430dabb970ece8a3859beb03436dc1ad7caeceb22d8af9b737` | `put 1798329110826-000000-g1-m16 7218467eb3c2851aa582abb77f5ca01b0e68d71ffb5f9471debaae5e3051a296` | none | unavailable |
| `✏️s/🔌️plugins/✒️writer/🏭️bridge/Cargo.lock` | `put 1797907729856-000000-g1-server 9a57f60abfe4647641c2d0ea916b99bf5c6a8961b015aedf06f764c1e21e423f` | `put 1798302788712-000000-g1-m07 becbeb741890e4bda5ec9f5717b6ddf65e34e7c5f9597ef28472c26c38dc0ec6` | verified_peer_sample | available |
| `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.lock` | `put 1797911421251-000000-g1-server a7c91bdd18f59b047a0e45afdd6138bac057e1a1ee8c79d16aee8fdbb9a3a152` | `put 1798302789825-000000-g1-m07 7468c679e38123598f2a9387826177f1561cc5916fedcdec73c5f51176c41022` | verified_peer_sample | available |
| `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.lock` | `put 1797907729969-000000-g1-server a5c378d804d3c367a804bdf815a13b2314a0acebb41879636f984c0a67ea7ef6` | `put 1798314936312-000000-g1-m07 3412885a8b1067a734d798f0ee2345d5b20457f336626695464b8155fb823946` | verified_peer_sample | available |
| `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.lock` | `put 1797907730128-000000-g1-server 8f6b3a68e5f9c11bdbf83d8da5a27568b80fa49bf0e76876a71eed2c2dee52e5` | `put 1798314942450-000000-g1-m07 24bc5332b19693d97e5ed9a4898cae75549d0586e00314528df5750d2ea9e703` | verified_peer_sample | available |
| `✏️s/🔌️plugins/🎞️animate/🏭️bridge/Cargo.lock` | `put 1797907730138-000000-g1-server f4a0a302a5aca2c368fa83c74cc02913813a97fd48408d1198dd329401732783` | `put 1798302797291-000000-g1-m07 d8d3609d1be18aa9de0fb025aedcbf01c0e0c3194bb0ccf78957279adb4ca9c1` | verified_peer_sample | available |
| `✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/Cargo.lock` | `put 1797907730142-000000-g1-server a1faf9ea78443d25772ebf6a48b885dd226c7509bf85c5def3708da76966ebb6` | `put 1798302798649-000000-g1-m07 500df19ac48252ce9721db261a754835aa9256d7f3ae3aa8f25a62915cce0b9d` | verified_peer_sample | available |
| `✏️s/🔌️plugins/🎥️shooting/🏭️bridge/Cargo.lock` | `put 1797907730145-000000-g1-server 42eb930087352ea8dc3da9e63aaea42ebc9d57e60f2bfad922934fd3b9a9104b` | `put 1798314942970-000000-g1-m07 7c2978287685cbeef9983c30e348e6ba57e0467a91d69fb25d9bbee49d0de4bc` | verified_peer_sample | available |
| `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.lock` | `put 1797907730152-000000-g1-server 624bf0c74ab69f82ffd8a5038faa41f55ace0bc9af433625284e27bd5248af92` | `put 1798314943298-000000-g1-m07 060c212abe492f293de8f9d2ccf0e8fee4bfe5a53a5dd5ddd08c8d7f23b192e5` | verified_peer_sample | available |
| `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock` | `put 1797907730860-000000-g1-server 0bf5bba0af655b57bc7a68a8f6e2122fa8279623fc7fa427af0e9144bbb7bf84` | `put 1798302803939-000000-g1-m07 1506876b30a6622625f119bedebdc362a084e719c260d915c3599d40eda3c654` | verified_peer_sample | available |
| `✏️s/🔌️plugins/📏️layout/🏭️bridge/Cargo.lock` | `put 1797911772893-000000-g1-server 3b15dd2e4c28bab4c49ccd1d67c90a12c547caf4fb090bb5628eb366df813260` | `put 1798314944320-000000-g1-m07 f09cac9366a8062bae1d91dae3c62dad2d15c9c7b46e20bf0f6c5644e08b2026` | verified_peer_sample | available |
| `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock` | `put 1797911772895-000000-g1-server a8781f1c43563d76facedb02a023d988a4e2a63f19a78bcda02ec9b4acd7a863` | `put 1798314944629-000000-g1-m07 09a90886e7474747f60fbfb4ef153ada25cf5be58783a6cef677598c783ef28e` | verified_peer_sample | available |
| `✏️s/🔌️plugins/🔱️trinity/🏭️bridge/Cargo.lock` | `put 1797908377499-000000-g1-server 83b2c1b77802f08491b2df25d687ed0cfc081f189c1051971c668357e51c07de` | `put 1798302828362-000000-g1-m07 ca1375540a56941d227958db2b9420f300ad0af9938b41760c66a0cc91e70e6e` | verified_peer_sample | available |
| `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/Cargo.lock` | `put 1797908377501-000000-g1-server a95ffd0cf5621f5dbe3d0065ccb16cca81d24c19e11dabfdc42970e2b9b5e9bb` | `put 1798302829718-000000-g1-m07 56f8302e72b0885226d36136827e8cd970000aa30d9ccb662a73616c4b45d640` | verified_peer_sample | available |
| `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.lock` | `put 1797908719154-000000-g1-server 7561d9c9b2188b9f5caf76bc41b3f99cba81192d5b0fa17d6c89e19f0f13d23f` | `put 1798314944889-000000-g1-m07 7da59381068aaa40d6daa54226158cebd8473b2d1e4e9017fd7cc33c145ec23e` | verified_peer_sample | available |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/Cargo.lock` | `put 1797908719253-000000-g1-server 89e9d0b0e5c652840ecdcced5cc7e226ccf32bd10cb18ac95841b2b987109c27` | `put 1798072011399-000000-g1-m21 323b2ea0454d571b61569338fcf0c128b9e0061de44a90565488dd53da1f7c28` | verified_peer_sample | available |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock` | `put 1797909071909-000000-g1-server 1e5af638f338d0fcd7b0cfcae68380035dd8c42c47087542cd315d969f0a2c46` | `put 1798319159701-000000-g1-m18 4b01a29aea0a9fb45c579721e8a720fcba5571672b2b5c54ef86968597c7d9d3` | verified_peer_sample | available |
| `✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/Cargo.lock` | `put 1797909071948-000000-g1-server 6e014e12c5597003ca9ac839745be1cf1b8b9159febd917d29237333b8cdefde` | `put 1798327618620-000000-g1-m16 dd883f0222e0474c0d83dbf456523648f59bf699cf1318a44cd907eb6e2d0572` | verified_peer_sample | available |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/Cargo.lock` | `put 1797909071951-000000-g1-server 0bf673209c86b7820cf460ff699796e20f1522291d1fb2f70743d69e0f6c9408` | `put 1798325961591-000000-g1-m16 678b5d6410b39460ef619566eb4cb0db0feacc9bb80ab6257c259c9d3839d34b` | none | unavailable |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/Cargo.lock` | `put 1797909071960-000000-g1-server c892179af19b0b39cf85c27f9e3f9603ed5ce8ecd4a01fe8a6f100fb552085f4` | `put 1798327625510-000000-g1-m16 960b7820f1ef31d07ece0e70b3711b7ddee664e09d45881abfadfba4de9a5859` | verified_peer_sample | available |
| `✏️s/🧑‍💻dev/🧩️composition/Cargo.lock` | `put 1797909072030-000000-g1-server d85eb83a5ae752a681af1a4a14c0130f92c986121c0cd1e9c515de0fabee4052` | `put 1798315000873-000000-g1-m07 f2e6473dd39c466bcb23ededb0f5779fe3a45cbb7bc362f7cabdf69a4e622079` | verified_peer_sample | available |
| `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock` | `put 1797906069188-000000-g1-m11 7738610e9155c22e469ae16a039534539280c7c7880b5614a8e1d5f44b33552f` | `put 1798329111630-000000-g1-m16 6ada4c5d326398cae661f61a45c3f61cf186f4785e66bfa40b482d3f365ebec3` | none | unavailable |
| `🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts` | `put 1797908484490-000000-g1-m14 e7dbedc3e06701be803abcd2aa9d2032c2bbd365506990a9a504b47ff860bb94` | `put 1798329701822-000000-g1-m07 9eaa1e9b1e60b088cb19c8e80c4336a6a849d4c2a7753477146f892ce0b9fd4d` | verified_peer_sample | available |
| `🧰️framework/🔨️modules/🛰️backbone/📨️worker-messages/🟦️.ts` | `put 1797840698946-000000-g1-m11 dcfcdf6511db8a490164a5d0b4c8197675c189deed09a16f0426cd51b7fd834a` | `put 1798311450304-000000-g1-m15 7bc7fd956872042a3cb8c93b49afcc20d0e8f127af141caf1a0ea8c492948385` | verified_peer_sample | available |
| `🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts` | `put 1797840699152-000000-g1-m11 a0b114dff519b3a9af98596adc943050d297b6391e2599cbae1237985587db3b` | `put 1798311452499-000000-g1-m15 516857497b2aa8d3b56ac309cb97fd339d01d2689e00124353b95bd46b5bafec` | verified_peer_sample | available |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/download-claims.ts` | `put 1797767828468-000035-g1-m04 0706f4563a48302b935b631aa2d85f479fc33466abc688c2b5475e1e1f826204` | `absent` | verified_peer_sample | available |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🗃️state/🟦️.ts` | `put 1797767828468-000048-g1-m04 d4280c67d20d9cc60c1461ca3f4a323d34b224590d8802e8a3c5f83f911fe9ff` | `put 1797983819489-000000-g1-m15 575b71e302914c24d64a5bf470b59678db0baf999795651bb2aae6945364fff1` | verified_peer_sample | available |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔎️ink-find/🔣️.json` | `absent` | `absent` | none | unavailable |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔎️ink-find/🟦️.ts` | `absent` | `absent` | none | unavailable |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔎️ink-find/🦀️.rs` | `absent` | `absent` | none | unavailable |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/✒️ink-canvas-model-state/🔎️ink-find-matcher/🦀️.rs` | `absent` | `absent` | none | unavailable |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🔎️ink-find/📄️text-search.ts` | `absent` | `absent` | none | unavailable |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json` | `put 1797762075125-000000-g1-m14 1fc935be2c29c220944e47816238125c4dc6d06307e8de3bcdccbfc4ecf14f28` | `put 1798043502221-000000-g1-m14 c80dbd9e1c289e304869eb55cb6607fefa374b6139b93d7d6b0be2ba6517a6ee` | verified_peer_sample | available |

WAL observation:

```json
{
  "before": {
    "dev": 16777231,
    "ino": 358506385,
    "size": 0,
    "mtime_ns": 1798341748243960350,
    "ctime_ns": 1798341752750575768
  },
  "after": {
    "dev": 16777231,
    "ino": 358506385,
    "size": 0,
    "mtime_ns": 1798341748243960350,
    "ctime_ns": 1798341752750575768
  },
  "unchanged": true,
  "replayed": false
}
```

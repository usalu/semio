# Staged Scene Identity Native Integration — December 13

The optimized linked native tests passed on both candidate versions, using the actual `DocumentScenePreparation` and the real funding `Wallet`.

- Original candidate SHA-256 `8856cb3fb8f632e8b55edd8c4b40979ef3b1453a381a9b7b5e8f44787b93c1fc`; preparation `a9a5a4f082337cbd3788d2e9fc07bf07f35dab389d5cedfe841cd1886c6bee6c`: two tests passed, run `20261213T212151410Z-92030-a6afh6`.
- Batched candidate SHA-256 `0881b35f31edb3d63023274a712eb025361df3e5d563ddb2ac271d1e42ced6b5`; preparation `8f092418e844913a74888693f3d66a5790841ffe2eb001ce1fb1786bd4728fd4`: three tests passed, run `20261213T212401909Z-94164-q64o6e`.
- Both use staged Boolean source SHA-256 `c9557378782e8aff9fa8fefe9a2c9dd227099e9434d3f410c7c35ec1f1f3a9c4`.

Each test covers authored order `c, a, b`, the `shared` asset ID, duplicate identity, missing operand, self-cycle and mutual cycle with work grants 1, 7 and 4096; and cancellation at 0, 1, 7 and 20 steps with funded retirement. The batched run also cancels after entering `sceneIndex` and performing one work-1 turn on two identities sharing 128 bytes, leaving the first comparison partial.

`check-scene-identity-native-dec13.py` and `test-scene-identity-native-dec13.rs` hold the reproducible inputs. The harness compiles the real scene crate with staged preparation and Boolean sources, the live remaining scene modules and cached dependencies. The source path of the live selection module is adjusted for the temporary extraction; no product source is changed. Both runs use unique temporary directories under `🗑️generated`, automatically removed after execution. These are native scene tests, not mounted-browser or whole-stage builds.

The initial unoptimized archive attempt (`20261213T211806039Z-88183-8cthsi`) failed with disk-full; metadata-only verification passed (`20261213T211923455Z-89573-10lqg9`). `-Copt-level=1 -Ccodegen-units=1` allowed the linked tests to run within available space.

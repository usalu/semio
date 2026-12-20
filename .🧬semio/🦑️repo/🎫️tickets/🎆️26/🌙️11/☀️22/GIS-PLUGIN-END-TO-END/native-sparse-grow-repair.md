# Native Sparse Grow Repair

The image cleanup owner imported `nativeImageSparseGrowHostShortV1` through the silence facade, while neither the sparse owner nor facade exported it. This prevented both the held-source lane suite and actual native MCP publication startup from loading. The existing growth-recheck fixture specified the intended conservative guard.

The sparse owner now recognizes only an actual `hdiutil resize` status 22 with a fresh valid free-byte reading below the requested target. The silence facade reexports it. Other commands, statuses, invalid readings and unrelated errors keep their original failure. The preexisting host-space admission, retry and failure reporting remain intact.

The existing neutral vector and SQLite oracle were red on missing export (`20261220T082310217Z-82613-shs21b`); the updated focused law including actual command arguments and invalid evidence passed (`20261220T082415406Z-87343-65sbwt`). The full sparse and release-source-lane suites passed 9/9, including real test-owned macOS image cleanup (`20261220T082349963Z-85244-0vco2a`). No previously running process was touched.

Reviewed hashes:

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🟦️.ts` `6cc1aa40f738d1eb4f19669aa813907360a05bfd187c4244e768394e0cc794a8`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤫️silence/🟦️.ts` `0760c25ccc4a5019e9967f0b7d9c41c9896261bdce1d9f1c380c2ab807b30de2`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🧪️tests/🟦️.ts` `c51551409a65930cc278b898e07d09731d92172bafc9a2f426afb6614fc23647`

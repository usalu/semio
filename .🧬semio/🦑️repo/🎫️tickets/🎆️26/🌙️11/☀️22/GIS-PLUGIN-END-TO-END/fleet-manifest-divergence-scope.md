# Fleet Manifest Divergence Scope

The manifest exclusion path reads the same published attestation, retirement and current heads. It now requests journal windows only for fresh synchronized manifest checkpoint cuts and the current nonretired heads, then invokes the unchanged judgeFleetV1. The judgment still determines freshness, settled state, authority grouping, identical cursors and drift holds. Other report paths retain full git/view windows. Smaller ranges can yield actual manifest evidence where an unrelated wider git/view range exceeded a journal read limit; this is additional provable manifest settlement, not an assumption of equality. Read errors and cancellation retain the existing gap reader behavior.

Focused manifest admission tests passed 8 tests/35 assertions (run 20261220T062102988Z-51241-dkivf9), including authority and holding cases, an Ajv-validated neutral cut fixture checked with SQLite and cancellation. The broader attestation suite had 199 passes and one failure in a retired-daemon resync test (run 20261220T061918960Z-45429-41o11y); the observed failure was parked.txt unexpectedly present. No performance measurement or mounted offload verification was performed.

Changed files and SHA-256:
🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🟦️.ts f1cf0a6c875c7fc20a4510ab94f3d7264abad9f99696b77291a2088d3b8866a7
🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🧪️tests/🟦️.ts 82f5b5f21b1c3eb33910bcd11ec8353c6782ca27e3ad8822741796ffadbd3dcd
🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🧪️tests/manifest-cuts.json a4baf561e83781bc9555214a0535a2c2976c3a7850713a3bd0f77ac8f0921759
🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🧪️tests/manifest-cuts.schema.json 2d84f68f6e562f08f9cbcd88cc513f6933f8ef3fd8665a91f5ea07e2e29e897e

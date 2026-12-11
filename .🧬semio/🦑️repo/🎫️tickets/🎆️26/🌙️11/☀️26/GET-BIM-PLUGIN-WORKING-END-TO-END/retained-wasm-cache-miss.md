# Retained Wasm Cache Miss

Run 20261209T232113356Z-29248-ovkopu first failed on the Surface package under cut 62431105116afb795ae3f9ae8505d94aa1f80fa5642f8abc5895c78096bc45cb. The prepared renderer engine loop probes the retained package before compiling; an absent directory is a normal first build. The prior catch sat outside the issued group phase, so the phase recorded the ENOENT as the original invocation failure before the catch returned a miss. No evidence shows collection removed a previously published package.

The optional singleton artifact group acquires the normal shared artifact lease and catches ENOENT for the exact requested root inside the issued phase. Other errors and required groups remain strict. The retained Wasm reader opts into this path; the renderer loop can then build and publish normally. The optional group test exercises a miss, same-invocation producer publication, subsequent validated read, and a separate strict miss, using an Ajv schema oracle.

Changed paths: artifact group reader; Wasm package reader; artifact group structural test; optional-group.test.ts; optional-group.json. Focused test and typecheck were started through repo and were awaiting consistent snapshot creation when this note was written.

## Exact source fingerprints

- `73aa422fd844ca46c2d7fc0217306693e9ea36d1363452b8142c098a8cdb5a26` `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/👓️reading/📚️group/🟦️.ts`
- `77a8a4c3ab1681bba5f8c5c9c2042ed368b014e25d59a219e5635c74a3deb456` `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🕸️wasm/👓️reading/🟦️.ts`
- `0c9def27b109938ea725ffe93cfab3c10680677cd26566dba124c05b763ae1f0` `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/👓️reading/📚️group/🧪️tests/🟦️.ts`
- `3d6618ddc8c2861eef12a7ca18ce2eb1f291dfc0039ad11b1f440457270c4be4` `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🧪️tests/optional-group.test.ts`
- `bf3d51c95653dacd0292c41c3f581ae23987bef23d9f80b2ae735b964c7821f6` `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🧪️tests/optional-group.json`

Live verification: group suite passed 5/5 under `repo tools exec --light bun -- test` (run 20261209T234119591Z-58008-fh1b98); managed optional integration passed 1/1 in run 20261209T233735530Z-52476-spmdn8. The latter run overall failed because the structural assertion had temporarily reverted; the separate group run passed after restoration. Current group structural test SHA-256 `1800e6e73af032bf5900117274c033056ae0e19ce78b3141a0324aec476d07cd`; other listed hashes unchanged. Typecheck is queued for capacity.

## Final regression

Optional miss and subsequent publication matched the neutral JSON fixture through SQLite, and Ajv independently validated the request. Live run `20261209T234446011Z-63928-h6xqul` passed 1/1; group run `20261209T234119591Z-58008-fh1b98` passed 5/5. To run both together: `repo tools exec --light bun -- test ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🧪️tests/optional-group.test.ts ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/👓️reading/📚️group/🧪️tests/🟦️.ts`.

Stale queued typecheck was cancelled: its Wasm witness was `e9bd1f422d0d1f9d713fe6c11973c482dbac2eb1f29b18b0fd7c77d21b84a888`, not the live merged reader.

Final SHA-256 fingerprints:

- `73aa422fd844ca46c2d7fc0217306693e9ea36d1363452b8142c098a8cdb5a26` `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/👓️reading/📚️group/🟦️.ts`
- `77a8a4c3ab1681bba5f8c5c9c2042ed368b014e25d59a219e5635c74a3deb456` `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🕸️wasm/👓️reading/🟦️.ts`
- `1800e6e73af032bf5900117274c033056ae0e19ce78b3141a0324aec476d07cd` `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/👓️reading/📚️group/🧪️tests/🟦️.ts`
- `8822a025a5bdb7549dfda2cea0b4ab09f614c1c172e1b5f65e799d5420a8165a` `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🧪️tests/optional-group.test.ts`
- `8c4aa0f75df7e8d8263b679738ead03a58b4286516d644a235ca57b187563376` `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🧪️tests/optional-group.json`

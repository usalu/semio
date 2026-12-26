# Wide test run: demand per 10 minutes

Driver: `cache-hits-wide-run-drive.py`, `--on=any`, 1536 MB, 4 files a batch. Files without a verdict are not counted.

| from | batches | files run remotely | by worker | refused, most often |
| --- | --- | --- | --- | --- |
| 07:10 | 15 | 4 | m18 4 | 2x g1-m07 excluded by headroom; 2x g1-m15 excluded by headroom; 1x g1-m18 refused after accepting, by queue-order: The machine has no headroom: que; 1x g1-m11 excluded by headroom |
| 07:20 | 4 | 4 | m07 4 | 1x g1-m15 excluded by headroom; 1x g1-m07 excluded by headroom; 1x g1-m15 refused after accepting, by memory: The machine has no headroom: memory |

## Files

8 of 308 with a result: 8 failed.

Not passed:

- failed: `🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🧪️tests/🧭️callers/🟦️.ts` (g1-m18)
- failed: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🧪️tests/🔮️sqlite/🟦️.ts` (g1-m18)
- failed: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🎰️jobserver/🧪️tests/🚦️pool/🟦️.ts` (g1-m18)
- failed: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🧪️tests/♻️restore-idempotent/🟦️.ts` (g1-m18)
- failed: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🧪️tests/🕰️restored-mtime/🟦️.test.ts` (g1-m07)
- failed: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🧪️tests/🗺️roots/🟦️.ts` (g1-m07)
- failed: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🔒️ownership/🧪️tests/🟦️.test.ts` (g1-m07)
- failed: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🚧️gate/🧪️tests/🟦️.ts` (g1-m07)

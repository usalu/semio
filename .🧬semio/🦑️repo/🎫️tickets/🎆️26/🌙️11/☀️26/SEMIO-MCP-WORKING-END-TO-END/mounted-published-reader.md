# Mounted Published Reader

The stock SDK launch reported the published server could not be admitted because the compiler fallback required a directory partition. The retained prototype executable exists under the canonical Rust publication. The actual Rust partition receipt is `.cache/b/r/image.json`, and `diskutil info .cache/b/r/m` identifies its mounted filesystem as case-sensitive APFS. The substrate binding schema permits both directory and mounted-image backends.

The compiler-store opener had rejected every backend except directory-partition before checking its case mode. The existing actual-opener test failed on its case-sensitive mounted APFS fixture (81 assertions before failure). The opener now allows the Darwin mounted backend, checks the mounted root case mode between custody rechecks, and requires the same exact substrate binding. Other backends and case-folding Darwin stores remain refused. The focused test passed with 120 assertions, including its independent SQLite oracle.

The coordinator reran the actual stock SDK configuration without a binary override. The retained native publication (digest prefix 5681e243) served 29 tools; artifact lifecycle and persisted snapshot after restart passed, and the process exited zero. No full build was started by this investigation.

Seven relevant pinned Bun test files passed with 259 assertions, including SQLite and Python oracles. Three pre-existing test harnesses were updated to invoke the current observation, preflight and binding functions instead of removed or unbound helper implementations. The mounted case probe runs only for the Darwin mounted backend; canonical custody is rechecked on both sides of the probe, and the exact substrate binding is checked before the store is consumed.

Changed files, relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/`:

- `🟦️.ts`
- `📥️strict.test.ts`
- `🍎️substrate/🧪️tests/preflight.test.ts`
- `🍎️substrate/🧪️tests/🟦️.test.ts`


# Authored archive long test

Before schema-split changes, attempted `loads the authored archive as one ready row per manifest entry with an empty manifest check` in `📚️catalog-loading/🟦️.tsx`. Repo `test-file --dry-run --level=long` identified its Vitest suite but provides no case filter; it also reported a capacity-ledger format 11/10 mismatch. The requested native fallback was run from `🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/📦️packages/🟦️typescript`:

```sh
SEMIO_TEST_LEVEL=long /Users/ueli/Documents/semio/node_modules/.bin/vitest run --config '../../🧪️tests/🎚️config/🟦️.ts' '📚️catalog-loading' -t 'loads the authored archive as one ready' --maxWorkers=1
```

Vitest started but produced no test verdict after approximately six minutes of wall time; the process was interrupted to release the host and permit parallel catalog work. The configured long-case budget is 300 seconds, but collection/transform time occurs outside the case timeout. Sampled resident memory reached at least 1,471,584 KiB in the parent and 313,200 KiB in the worker. This is a timing/resource blocker, not evidence of a test pass or assertion failure. No product files were changed and no generated logs were retained.

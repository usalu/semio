Drafted disk preference (fwc-disk): the unverified versions of the files, copied before the live tree was restored. Live paths (under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/`):
- ranking.rs, ranking.schema.json, ranking.cases.json, ranking.ts, ranking.test.ts -> `🎯️placement/🏅️ranking/{🦀️.rs,🔣️.json,🧪️cases.json,🟦️.ts,🧪️tests/🟦️.ts}`
- client.ts -> `🔌️client/🟦️.ts`; remote-operation.schema.json -> `🧬️schema/🔣️.json` (carries the round-7 fallback too, do not copy it back whole: only `policy.diskHeavy`)
- free-disk/ -> `🎯️placement/💽️free-disk/`
The TS part passed bun tests (ranking cases, free-disk); the Rust part was never compiled.

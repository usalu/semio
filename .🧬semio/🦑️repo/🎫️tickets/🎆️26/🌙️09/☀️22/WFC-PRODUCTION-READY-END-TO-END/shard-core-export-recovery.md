# Shard core export reconciliation

The current `ShardCoreModules` owns URL and memory-grant separation directly and filters seeds by the recipient grant. Its former `shardCoreModuleKeyV1` export remained only in the public barrel and an obsolete test; no production caller used it. Removed that stale export without changing cache implementation or its self-contained worker source. Actual native Bun import of the public barrel passed in run `20261227T055035013Z-3868-ax8qjw`.

Updated the old grant test to use the current class and streaming memory-grant API. Its neutral case rows are checked against an independent SQLite comparison; it also checks grant-specific seeds and real WebAssembly memory ceilings. All three passed in run `20261227T055213114Z-5662-36ebht`.

Touched paths:

- `🧰️framework/🔨️modules/🎭️actor/📦️packages/🟦️typescript/📮️shard-client/🧊️core-modules/🟦️.ts`
- `🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🧊️core-modules/🧪️tests/grant-identity.test.ts`

No Cargo build was started.

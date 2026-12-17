# Bun layout fault on g1-m03 and g1-m10

## Raised where
`javascriptDependencyProducerConfigurationV1` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts`.
It is called from the input capture (`inspectJavascriptDependencyInputsReadV1`), before any generation exists.
It validates the `[install]` table of the authored `bunfig.toml` bytes against `ProducerConfiguration` in `🧬️schema/📥️install.json`. It is not a check of an on-disk generation layout.

## Root cause
A schema and bunfig skew while the `auto = "disable"` key was being rolled out (23:20 on 2026-12-16).
`📥️install.json` (`ProducerConfiguration`, `required` plus `const`), `🔌️managers/🍞️bun/🔣️.json` (`stagedConfiguration`) and the root `bunfig.toml` all gained `auto = "disable"`.
A worker that holds the new schema with the old bunfig (or the reverse) fails the strict `additionalProperties:false` plus `required` check and reports the opaque internal error.
The test oracle in `💾️storage/🧪️tests/🟦️.ts` still encoded 4 install keys.

Current tree: bunfig validates against the schema (checked standalone, 0 errors).
No generation can trip this error, so a generation rebuild or relink cannot cure it. The stage already retries with back-off and recovers once the replica is consistent.
Same class: g1-m04 `relinkDependencyOwnerLinksV1 is not a function` (code from a half-synced tree).

## Change
Test oracle in `💾️storage/🧪️tests/🟦️.ts` updated: `auto = "disable"` required, install key count 5.

## Not done
- Self-heal by relinking: not applicable (see above).
- Vite "7.3.7 versus 1.0.0": the literal message exists nowhere in the tree, so it is probably composed at runtime. It was not located.
- Tests not run to green: `mcp__repo__test_file` fails on someone else's half-done edit (`requireRepositoryPartitionFitsHostV1` export missing in `💾️storage/🔒️enforcement/📦️budget/🟦️.ts`).

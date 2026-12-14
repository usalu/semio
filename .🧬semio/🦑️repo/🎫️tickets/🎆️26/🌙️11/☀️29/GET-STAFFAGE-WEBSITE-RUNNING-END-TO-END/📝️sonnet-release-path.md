# Release path lane (sonnet-release-path), 2026-12-12: blocked, no build run

## Result
The release build was not run. The official path is blocked by this machine's tree, not by the staffage build. Nothing was built, staged or copied to the Pages repo.

## Root cause (this host g1-m03)
`repo replica status` says: this machine's origin was retired by g1-server (`stale-base-write`: "snapshot-jumped, half-applied tree"), the daemon "publishes and applies nothing", 146650 incoming files are queued, the manifest is not verified. The tree here is therefore half applied and internally inconsistent. Two symptoms:

1. Graph service never starts (reproduced with the repo MCP `run --dry-run` and with `repo capacity run --memory=500 -- repo run ... --dry-run`; 3 of 3 starts fail). Error: `Closed repository cache partition declaration required` (`🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts:39`). The validator (`validateJsonSchemaSubset`) reports two issues on `📦️budget/🔣️policy.json`: `/partitions/state is required` (schema `🧬️schema/🔣️.json` already lists the `state` partition; the policy has none, while the layout code, its test and `🧪️tests/🧫️fixtures/budget-reader.json` already expect `.cache/b/s`) and `/elastic/rust/maximumBytes must be at most 34359738368` (policy staged at 137438953472, which is `hostGrowth.imageMaximumBytes` of the shard schema; `elasticPartition.maximumBytes` was still capped at 32 GiB).
2. The sealed promoter refuses to promote the live tree, so the sealed snapshot (promoted 03:01) keeps the broken budget pair: `🤝️shared-worktree/🎣️tiers/🟦️.ts:526` (replicated 03:28:49) reads `tiersSchema.definitions.RetirementPolicy.const`, but `🎣️tiers/🧬️schema/🔣️.json` (Dec 11 07:43, in HEAD, index and tree) has no `RetirementPolicy`, `ProbationPutCase` or `RetirementWatchCase`. The tests (`RETIREMENT_POLICY_V1.incomingAtMost` 200, `probationMilliseconds` 3600000) and the Rust (`minimumRetiredMilliseconds`, `attestationFreshMilliseconds`) show what the schema must contain, but inventing the other values would be guessing a peer's unfinished policy. Nobody wrote in `🧰️framework` for 6+ minutes while I watched.

## "Strict inherited partition admission required"
Source: `🏛️sealed/🚦️trampoline/🟦️.ts:130`, raised when `SEMIO_SEALED_PARTITION_PIN` is set but `inheritedGroup` is undefined, i.e. one of: pin row gone (store rebuilt or owner pid dead), door entry differs, door or group digest differs from `SEMIO_SEALED_DOOR_DIGEST` or `SEMIO_SEALED_PARTITION_DIGEST`, or the inner command needs kernels the outer group lacks. Today a nested `repo run` under `repo capacity run --memory=500` passed this check (it got as far as the graph service), so I could not reproduce it. On 2026-12-11 the outer command had waited 270 s while `repo-mcp:install` promoted a new generation, which is the most likely trigger. I changed nothing there; not weakened.

## Direct Vite
`Vite config requires its original bounded compiler cache` is by design (`📚️library/⚡️caching/🌐️vite/📂️paths/🟦️.ts:8` needs `SEMIO_VITE_CACHE_DIRECTORY` inside `.cache/b/p/m`, set by `repo run`). Fallback of the 2026-12-10 deploy: set `SEMIO_BUILD_MODE=release` and `SEMIO_VITE_CACHE_DIRECTORY=.cache/b/p/m/vite/staffage-site` and run the pinned bun with vite under `repo capacity run --memory=4800`.

## Changes I made (local, unpublished because the origin is retired)
- `📦️budget/🔣️policy.json`: added `partitions.state` (`.cache/b/s`, capacity 2148532224, maximumArtifactBytes 1071644672, maximumLogicalBytes 2147483648, exactly the fixture values). Policy now validates with 0 issues.
- `📦️budget/🧬️schema/🔣️.json`: `elasticPartition.maximumBytes` maximum raised to 137438953472 (also reformatted a few lines by the JSON writer).
- Scratch validator: `/private/tmp/claude-501/s/527713152877/scratchpad/v.ts` (prints validation issues; run with `node --experimental-strip-types`).
These do not take effect until the live tree is promoted, which needs the `RetirementPolicy` schema (or the machine catching up).

## What unblocks it (decision for the coordinator or owner)
1. Let this machine catch up (146650 incoming files) by re-admitting the origin (`retire g1-m03 --undo` on any machine, after it runs the stale-base guard), then rerun; or
2. have the peer who owns the retirement-lift feature land `RetirementPolicy` in `🎣️tiers/🧬️schema/🔣️.json`; or
3. run the build on a healthy fleet machine.
After that: `repo capacity run --memory=4800 --language=en -- repo run @teaching/staffage-site:build --configuration=release --language=en` (log to `T/🗑️generated/sonnet-release-path/build.log`), then `H/release/check-release-artifact.mjs --require-current`.

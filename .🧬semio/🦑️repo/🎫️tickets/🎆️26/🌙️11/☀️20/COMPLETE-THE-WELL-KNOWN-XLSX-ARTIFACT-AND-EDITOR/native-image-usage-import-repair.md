# Native Image Usage Import Repair

The scheduler could not initially load `availability/📏️usage/🟦️.ts`, which was absent during concurrent changes. Four imports were temporarily moved to the availability parent. The leaf subsequently reappeared, and these usage-only imports were restored to it after the parent failed to load a removed reclaim policy:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/♻️reclaim/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🖼️image-slack/🟦️.ts`

The restored leaf exports both functions. Its direct information module and hdiutil helper contain no reclaim reference. A full transitive load remains to be verified by the active scheduler.

The following scheduler load failed because headroom imports `growElasticImageToV1`, which has no definition in the current tree. The existing `regrowElasticImageOutcomeV1` has different arguments and behavior, so it cannot be substituted without implementation work.

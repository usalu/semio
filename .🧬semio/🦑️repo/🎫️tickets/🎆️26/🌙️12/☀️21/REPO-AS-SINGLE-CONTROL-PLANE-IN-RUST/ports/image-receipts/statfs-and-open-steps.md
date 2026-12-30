# Step 5: host `statfs` callers without a route (15)

Proposal: a question about **free** space goes through `nativeFreeSpaceSyncV1` (it can answer "unknown"); the size or
use of a volume we mounted ourselves is kept with the reason `mounted-image`. Paths below `modules/`.

| File | What it asks | Proposal |
|---|---|---|
| process `💾️storage/🍎️host/🧮️commitment/🟦️.ts` | host total and free | route |
| `💾️storage/🍎️image/🟦️.ts` | size of the attached volume | keep `mounted-image` |
| `💾️storage/📤️publication/🎛️owner/🌅️initial/🟦️.ts` | size of the attached volume | keep `mounted-image` |
| `💾️storage/🔌️backends/🍎️mounted-image/📐️geometry/🟦️.ts` | volume size and use; `space` asks free | keep size and use, route `space` |
| `💾️storage/🧹️cleanup/🎛️command/🟦️.ts` | host free (2 calls), attached size (1) | route the two, keep the third |
| library `…/🍎️substrate/🌱️birth/♻️retire/🔄️rebirth/⚙️ports.ts` | host floor | route |
| `…/🍎️substrate/🌱️birth/🎛️owner.ts` | host free | route |
| `…/🍎️substrate/🌱️partition/🟦️.ts` | host total and free | route |
| `…/📦️budget/♻️reclaim/🟦️.ts` | host free and mounted use | route host, keep use |
| `🏗️build/⌨️command/🏃️invocation/🟦️.ts` | disk watermark | route |
| `🏗️build/🌐️remote-cache/📏️sizing/🟦️.ts` | volume and host free | route |
| `🌡️host-capacity/🧹️disk-recovery/🗜️image-compaction/🟦️.ts` | host free | route |
| `🚢️fleet-status/🖥️hosts/📟️probe/🟦️.ts` | reported facts | keep `diagnostic-fact` |
| `🤝️shared-worktree/👷️worker-status/💽️storage/🟨️.mjs` | reported free | keep `diagnostic-fact` |
| `🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs` | fallback reader before the closure loads | keep `default-reader` |

The fixture also still keeps `📤️publication/🎛️owner/🟦️.ts`, which no longer calls `statfs`: drop that row.
Not patched.

# Step 4: cause per law (not repaired)

| Law | Cause |
|---|---|
| `recovered-mounted-reader` | Old rule: recovered and funded mounted children are now offered by `mounted-image`, not by `directory-partition`. |
| platform `🧪️tests/🟦️` | Old harness: `retireNativePlatformFundedChildStorageV1` now asks `nativeStorageOperationsV1("mounted-image")`, which the port list lacks, so it retains the charge. **Product to check in step 2:** that call is hardwired to one backend. |
| contract `🧪️tests/🟦️` | Looks for the three `withExclusiveMaintenance` methods only in `🧱️fixed`; two moved to other modules. |
| `📥️persistent` | **Product:** `🧹️cleanup/🎛️command` lists directories unbounded (`readdirSync(root)` in attach recovery, `readdirSync(fence)` in the sandbox reaper); the law asks for bounded listing. |
| `retirement-route` | Looks for `withNativePlatformFundedRetirementChildV1` in the facade, which now lives behind the backend operations. |
| `🧾️failure` | Extracts the guard from the facade by its first `if` containing `reservation.allocation.phase`; the guard's shape changed. |
| `successful-cleanup-custody` | Looks for `withFixedFundedMountedSuccessfulCleanupV1` in `🧱️fixed`, which no longer declares it. |

# Step 2: not done

16 new import edges cross the registry: `🍎️host` and `🍎️image/🧮️commitment` (macOS code outside the declared
`mounted-image` modules), facade to `🪫️unmounted`, root `🟦️.ts` to `🧾️funded-receipt`, `🧱️fixed` to
`🧹️cleanup/🎛️command`; `🧱️fixed` reads `process.platform` 16 times. It needs a decision on the module boundary first
(declare `🍎️host` as part of `mounted-image`, move the funded receipt to a neutral folder), then the moves.

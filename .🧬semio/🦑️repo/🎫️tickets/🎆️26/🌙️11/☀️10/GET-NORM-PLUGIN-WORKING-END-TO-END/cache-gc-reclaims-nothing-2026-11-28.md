# Cache GC Reclaims Nothing (2026-11-28)

Library root: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library` (short: `L`).

## Root causes and fixes

1. **One refusal aborted the whole run.**
   - Cause: `regrowElasticImageOutcomeV1` entered the retirement of the oversize `dependencies` image (36 GiB, above the 32 GiB unmap limit). `requireNativeImageUnlinkedV1` correctly refused because root `node_modules` links into `.cache/b/d`. The refusal was caught by the regrow, but it had already closed the whole process admission, so the command ended with "Internal error ... exit code 1" after the collection.
   - Fix 1: `nativeImageLinkedV1` (non-throwing form, `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts`). The regrow asks it first and answers the new outcome `linked` without entering the reset (`L/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🟦️.ts`). The live image is kept.
   - Fix 2: `retireOversizeImagesV1` (`L/🏗️build/🧹️cache-gc/🛌️idle/🟦️.ts`) retires each oversize image on its own. A refusal or an in-use image is reported (`retired|kept|refused`) and the next image goes on; only cancellation ends the pass. The stale-refresh step got the same per-image catch. `⌨️command/🟦️.ts` prints the outcomes in both languages.
2. **Planned evictions removed nothing.**
   - Cause: "8.38 GiB to evict" is the machine plan of whole image stores (rust 5.7, graph 2, dependencies 0.6 GiB). Those bytes are only executed by the owner delegate for `cargo-store`. `--area=unit-cache,...` selects `unit-cache` (owner cargo), whose id matched no delegate, so it printed "Leaving unit-cache to cargo". The selected `rust-tmp`, `compile-cache-rust` and `nx-tmp` were only collected by their own age rules. The `--reclaim` amount never reached the cargo collector either.
   - Fix: `cacheCargoRouteV1` lets the first selected image area (`unit-cache` or `cargo-store`) run the rust image reclaim once. `--reclaim` is passed through the delegate context as `demandBytes` of `collectRustImageV1`. Holder, lock and recency rules of that collector are unchanged.
3. **Budgets and returning blocks to the host.**
   - The machine plan already caps the total by the volume (60 % share, free-space reserve of 22.75 GiB, derived total 68 GiB on this Mac). A fixture of the live machine now pins it: every store is capped below its declared budget, quotas never add up to more than the budget derived from free space.
   - Gap fixed: compaction (hole return) ran only after a whole gc. `cacheSelectedImagesV1` now compacts the images of the selected areas after any non-dry `--area` run too, and the follow-ups no longer skip when a collection failure (non-cancel) gave exit code 1.
   - Not fixable in code: the rust image is 55 GiB and macOS unmaps only containers up to 32 GiB, so in-place compaction returns 0 B ("did not give back a 256 MiB test file"). It needs the oversize retirement, which stays "kept (busy)" while builds hold the image.

## Tests (all pass)

- `L/🏗️build/🧹️cache-gc/🛌️idle/🧪️tests/🟦️.ts`: refused retirement keeps going, outcomes equal an inline Python model; cancellation is not a refusal.
- `L/🏗️build/🧹️cache-gc/🧪️tests/🟦️.ts`: cargo route (unit-cache only reclaims once), `reclaimBytes` and selection reach the delegate, selected images compact in fixed order.
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🧪️tests/🟦️.ts`: `nativeImageLinkedV1` follows the live, dangling and absent link.
- `L/⚡️caching/💾️storage/🧾️ledger/🎚️machine/🧪️tests/🟦️.ts` plus its fixture JSON: live-machine case (228 GiB, 14 GiB free) and the cap law.
- Neighbouring suites (cache reset, native storage platform) still pass.

## Real run (`repo cache gc --reclaim=20GiB --lang=en`)

- Before the fix: exit 1 with the Live link error. After: exit 0, the dependencies image is reported "kept: a live link ... points into it" and the run continues.
- `df -h` of the repo volume: before 189 Gi used / 13 Gi free (94 %), after 188 Gi used / 14 Gi free (93 %); about 1 GiB returned to the host (the graph store collection freed 757 MiB, dependencies went 12.86 -> 11.68 GiB).
- The rust image freed 0 B: 5244 of 5245 build units are held by running compilers, which is the required protection while builds run. Nothing held or recently used was evicted. The planned 10 GiB of image evictions (rust 7.2, graph 2.1, dependencies 0.8) therefore stays pending until builds release the units. Run `repo cache gc` again then; the oversize rust image retires at the next quiescent moment.

## Addendum: in-image eviction without a quiescent moment

Unit cache root: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc` (short: `G`).

- **Why `--area=unit-cache` still freed nothing:** a lane with a live build pinned every unit of its profile, however idle. With builds running continuously every unit counted as held (5744 of 6626).
- **Unit level (`G/🧱️units`):** a lane with a live holder now keeps only the units its builds use (`unitsCoveredV1`: newest 2 variants per crate and units used within the 6 h active window; every compile launch touches the fingerprint of the units it plans). Older, unheld, unlocked units go least recently used first, under the per-unit lock with a re-check. The old test "a lane with a live holder loses no unit" was replaced by one for the new rule.
- **Measured fact:** on this machine every unit was used within the last 6 h (13.4 GiB within the last hour), so the unit LRU rightly found no candidates. The image was full of something else: a 15.9 GiB target directory `.ticket-AI-MCP-END-TO-END` (7 days unwritten, no holder), which no collector reached.
- **New collector `G/🎯️targets`:** removes `.ticket-<id>/<name>` Cargo target directories that no build has written to for 24 h and no compiler holds (`.cargo-lock` probe, re-check before removal), least recently used first, only as far as needed. 3 tests (Python oracle on 60 seeded plans, held/young/unmarked/mixed fixture, touch between measure and remove).
- **On-demand path:** a compile waiting for image space triggers `reclaim(shortfall)` in `admitImageHeadroomV1`, which runs `collectGarbageSingleFlightV1`; it now asks for the shortfall plus a 1 GiB margin (the policy `floorMinimumBytes`), runs the unit pass with the new lane rule, then the target collector. The soft reclaim (`collectRustImageV1`), `reclaimUnitStorageV1` and `repo cache gc` use the same two steps. Whole-image retirement is unchanged and still runs when the image is quiescent.
- **Real run `repo cache gc --area=unit-cache --reclaim=8GiB`:** in-image free space 2.2 GiB -> 16.3 GiB (+14.1 GiB; the image went 55.3 -> 40.5 GiB used); host volume 29 -> 32 GiB free (APFS reuse; blocks inside a 55 GiB image cannot be unmapped, see above). Units removed: 0 (all in the recency window), target directories removed: 2 (15.2 GiB).
- Tests passed: units, targets, headroom, auto-reclaim, incremental and the gc suites.
- Not tested: the 1 GiB margin itself (the headroom tests pin the exact shortfall passed to an injected `reclaim`, so the margin is added inside the default reclaim only).

## Addendum 2: pressure-aware recency window (`G/🧱️units`)

- `collectUnitsV1` decides pressure itself: a positive `needBytes()` (a compile waiting for image space, the machine quota, `--reclaim`) or units over their budget. Under pressure `unitCoverRulesV1(true)` protects only units a live compiler holds or locks plus units used within 45 min (`pressureActiveBuildMilliseconds`); no variant is kept for being the newest (`pressureKeepNewestPerCrate` 0). Routine collection keeps 6 h and the newest 2 variants. Optional `pressure` override for callers and tests.
- Tests (20 pass): new fixture test (cover equals an independent Python model for both rule sets; routine removes nothing, pressure removes everything but the locked and the just-used unit); the older held-profile tests now pin routine behaviour with `pressure:false`, the `reclaimUnitStorageV1` assertion flipped to "takes the idle variants too". Headroom, auto-reclaim and gc suites pass.
- Real run `repo cache gc --area=unit-cache --reclaim=8GiB`: 4906 of 6671 units removed (14.5 GiB reported), 1588 held by running compilers and 177 kept; in-image free space 2.08 GiB -> 10.95 GiB (used 52.8 -> 43.9 GiB, concurrent builds refill part of it). Evicted units only cost a recompile.

## Addendum 3: the pressure eviction deleted a unit a live cargo was writing (reverted)

- **Cause:** cargo creates the directories of every planned unit when a build starts and writes `fingerprint/invoked.timestamp` into each when that unit's job starts, possibly hours later. A queued unit's directory therefore looks idle to a collector. The 45 min window and "newest variants only" I added under pressure (Addendum 2), and the lane rule of Addendum 1, treated such units as evictable; the failing write in `…/prototype/build/semio-s-artifact-norm-en1993-mut-built-up-chord/cd8830f1f8638560/fingerprint/invoked.timestamp` is exactly that.
- **Fix:** removed the pressure rules (`unitCoverRulesV1`, policy keys, option) and restored the original rule: every unit of a lane with a live holder is held for as long as the holder lives, however idle; the on-demand and explicit pressure paths skip such lanes. A unit younger than 30 minutes is never removed (unchanged), a profile whose build lease compilers hold keeps the covered units as before.
- **Consequence:** while builds run continuously in lanes, unit eviction frees nothing there; relief comes from idle lanes, incremental sessions, component runs and the stale ticket target directories.
- **Test:** a real cargo (pinned nightly, three crates with build scripts, new layout, mtime-on-use) builds in a live lane while `collectUnitsV1` runs under pressure every 40 ms against units that look 72 h idle: the build succeeds (rc 0), nothing is removed meanwhile, and the units go once the lane marker is gone. With the lane protection switched off the same test fails with rc 101.

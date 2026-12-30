# Second batch: repo tool patches as one bundle (on the state after group A)

## Order and checksums (sha256)
| order | patch | files | sha256 |
|---|---|---|---|
| 1 | `storage-script-loads.patch` | 2 | `5250661cf931cde6dcf439412c041f60a438bc37ef52f420440a27f92466baa9` |
| 2 | `storage-remount-wedged.patch` | 7 | `4f844fd34d63fb3f63503f31b8c892e25a65425b6c6369831478162b608647e2` |
| 3 | `cas-recent-under-pressure-after-group-a.patch` | 10 | `a475ad71fa93ecc5e250cdbce6fac176264673a922f11a9e25cd843a2231decd` |
| 4 | `capacity-run-settle-restore-after-group-a.patch` | 10 | `7f358fbb0f20e8054ef4a3b57dff97ae499e648332324493ad9ed3f648a8fbec` |
| all of 1 to 4 | `second-batch-repo.patch` | 29 | `a45398e089933e258f55362a4ddb0aa8fc42db51be6717f00bab50fbd604ff69` |
| separate | `front-door-lazy-progress.patch` | 1 | `c77dcfc4f5290d76b3e5e3dbe40294cd73c0a4ed17a5f185dcdba44d430e0e20` |

Apply either `second-batch-repo.patch` or 1 to 4 in order (same result, compared file by file), then the separate one.

## Changes against the single patches
- 3: group A added the `irreplaceable` tier; two lines merged by hand (`collector`, `holders/plan`).
- 4: the front door now loads the settle module lazily, so it adds no module to the start; the startup fixture change is gone.

## Result
- Same failures before and after on every file below; no new failure.
- Now passing that did not before: capacity value test, blocking-stdio, lingering-run (the last did not load). New tests pass: remount (needs `SEMIO_WORKSPACE_ROOT` for its Python oracle), pressed, script-loads.
- `adjusted-figure` failed once in the bundle run and passed in 4 reruns (2 before, 2 after).
- Front door `--help`: 28 modules before, 28 with the bundle, 24 with the lazy patch (limit 25). Bytes: 128887 before, 109478 with both (limit 109000, still 478 over); the limit is unchanged.
- The moved zombie check adds 1149 bytes to three startup rows that were over their byte limit before.
- No `tsc` run (waits for group B).
- Tests ran in APFS clones without any link into the live tree.

## Tests that already fail on the state after group A

`L/` is `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`. `door/🧪️tests/🟦️.ts` (16 pass) and `📤️output/🎭️wait` hold no failure once `💻️os/🔨️modules/🌉️mcp` is in the clone. Load errors can come from the partial clone.

### `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🏚️stranded/🧪️tests/🟦️.ts`
- the decision equals the fixture and the independent plist oracle on every case
- unmounted topology agrees with neutral fixture and Python oracle

### `🔨️modules/🏃️process/🔖️identity/🧪️tests/🔒️law/🟦️.ts`
- no production file gains a pid-only liveness check, and a converted file leaves the baseline
- an independent Python scan counts the same sites in every baseline file

### `🔨️modules/🏃️process/🔖️identity/🧪️tests/🧟️zombie-grant/🟦️.ts`
- TypeScript rejects same-birth zombies and keeps unknown states conservative
- TypeScript caches a combined process observation and refreshes it after two seconds
- MJS rejects same-birth zombies and keeps unknown states conservative
- MJS caches a combined process observation and refreshes it after two seconds
- a real unreaped child is dead to the capacity grant probe

### `L/🏗️build/🗄️cas/🫂️holders/🧪️tests/value.test.ts` (passes with the bundle)
- capacity collection uses measured receipt provenance without changing its byte target

### `L/🏗️build/🗄️cas/📒️ledger/🧪️tests/🤫️idle-compact.test.ts`
- an idle compaction leaves the base segment untouched so it emits no file-system event

### `L/🏗️build/🗄️cas/📌️pins/🧪️tests/🟦️.ts`
- a pin names its holder by pid and creation time: a reused pid frees it, a pin from before the start time was recorded is judged by its pid alone

### `L/🏗️build/🗄️cas/📌️pins/🧪️tests/🚧️bounded/🟦️.ts`
- a pin written with a byte bound keeps the oldest prefix that fits, as an independent prefix sum does

### `L/🏗️build/🗄️cas/📋️status/🧪️tests/🟦️.ts`
- small-volume
- host-store
- equal-age

### `L/🏗️build/🗄️cas/🧪️tests/🏝️allocated/🟦️.ts`
- (file does not load or fails outside a test) error

### `L/🏗️build/🗄️cas/🧪️tests/🪢️host-bound-cap/🟦️.test.ts`
- (file does not load or fails outside a test) error

### `L/🏗️build/🗄️cas/🧪️tests/🧊️owned-volume/🟦️.ts`
- (file does not load or fails outside a test) error

### `L/🏗️build/🗄️cas/🧪️tests/🚧️real-store/🟦️.ts`
- a test process gets its own store and is refused every write into the store of the user

### `L/🏗️build/🚪️door/🧪️tests/📤️output/🟦️.ts`
- build script: capacity status succeeds when the result pipe has no reader
- wait: a show command that waits for capacity keeps the result stream pure JSON and reports the wait on the diagnostic stream

### `L/🏗️build/🚪️door/🧪️tests/🤫️quiet/🟦️.ts`
- every repo command that nx.json hands to Nx as a runtime input is a quiet invocation

### `L/🏗️build/🚪️door/🧪️tests/🚦️startup/🟦️.ts`
- a light command loads no heavy module group and stays within its module and byte budget; a negative control proves the trace sees the groups
- the traced front door equals the static closure an independent bundler computes

### `L/🏗️build/🌡️host-capacity/🧪️tests/🌊️blocking-stdio/🟦️.ts` (passes with the bundle)
- the relay returns the child's exit when an orphaned grandchild holds the pipes
- repo capacity run leaves with the command's status when a leftover handle keeps it alive

### `L/🏗️build/🌡️host-capacity/🧪️tests/🏁️lingering-run/🟦️.ts` (passes with the bundle)
- (file does not load or fails outside a test) error

### `L/⚡️caching/🦀️cargo/🗃️unit-cache/🏗️buildscript/☁️offload/🧪️tests/🟦️.ts`
- the files of a package are shipped by a bounded walk: ignored directories are skipped, a link or too many files refuse
- a tiny build script run on another machine leaves the OUT_DIR tree and the translated cargo lines of a local run, byte for byte
- a script that reads a path outside its package stays here with its reason recorded, and nothing is written
- a script whose output names the worker's directory is withdrawn: the landed files are removed and it runs here
- offloading switched off and an environment the command cannot carry leave the run here untouched
- the cache wrapper runs a missed build script on the fleet, records and replays it, and runs the next one here when offloading is off
- with more cargo jobs than the local grant, local build script runs queue for the real slots and run one at a time
- a build script run offloaded to a worker holds only a light slot while it runs, never a local compile slot

### `L/⚡️caching/🦀️cargo/🗃️unit-cache/🏗️buildscript/🧪️tests/🔓️slot-held/🟦️.ts`
- a build script run under the only compile slot finishes although its child needs a compile slot too, and the slot is free afterwards
- a build script run that waits for a slot answers SIGTERM at once and never runs the script

### `L/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🧪️tests/🟦️.ts`
- a unit waiting in the spool is pinned in the host store while the drainer holds it: a capacity eviction over the cap keeps its entry and objects, and 
- the detached upload worker starts in the cache root, never in the working directory of the build that started it, so it cannot keep a mounted image bu

### `L/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🎯️selected/🧪️tests/🟦️.test.ts`
- (file does not load or fails outside a test) error

### `L/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🧪️tests/🟦️.ts`
- clamped lane retirement respects bounded retention until host emergency

### `L/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🟦️.ts`
- (file does not load or fails outside a test) error

### `L/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🔄️recheck/🟦️.ts`
- the wrapper wires it: compile takes a recheck that fetches the fleet unit and the served outcome is installed, never compiled

### `L/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🪢️wedge/🟦️.ts`
- a claim that another machine took while the unit waited is reported, the unit compiles on and its hold is lost

### `L/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🪟️windows/🟦️.ts`
- Cargo response files remain response files across a cache miss above the Windows command limit
- the executable is named by the code it embeds: unchanged code is never recompiled, changed code retains prior immutable executables

### `L/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/📥️worker/🟦️.ts`
- (file does not load or fails outside a test) error: Unknown worker mode

## TypeScript check (bundle and lazy patch, group B live)
- `tsc` API over the live sources, patched files held in memory, 225 roots (changed files and their direct importers), about 5530 program files, booked 2500 MB, 108 s.
- 242 diagnostics before, 224 after with `second-batch-types.patch`: 18 gone, 0 new.
- `second-batch-types.patch` (sha256 `5d13ea8e1f8cddb0a28f0be07335df31398247dcb9b13a17af85263e7a4aa70d`, 3 files, after the bundle): the holders test passes the new policy fields; `grow.test.ts` and `grow.json` are deleted, they test a command that is gone from live.

## `adjusted-figure` failing once
- Cause: a race between tests' steps and a real collection. `decide(guard,8)` answers `collect-background` and the guard starts a collection nobody awaits. If it ends after the test has moved the clock, it writes the empty scratch store's size over the 60 MiB figure, so `decide(guard,31)` answers `allow`.
- Reproduced with `await guard.settle()` at `T+600`: same `Expected "collect-background", Received "allow"`.
- `adjusted-figure-race.patch` (sha256 `27fa9d5aeb216460991f2874bdf05d184d987cd868b0bf658bf09fb3bae4aa89`, test only): the guards get a collection that does nothing. 8 of 8 runs pass.
- Open, not fixed: such a background collection of a test store takes its loose areas from the real home (`casHostAreasV1(homedir())`), and `requireCasWritableV1` guards only the store root. No `graph-memo` folder exists on this machine, so nothing could be removed here.

## `--help` bytes
- Still 109478 of 109000. No saving found that removes work; what is left would be shortening text or bypassing package facades. Not done.

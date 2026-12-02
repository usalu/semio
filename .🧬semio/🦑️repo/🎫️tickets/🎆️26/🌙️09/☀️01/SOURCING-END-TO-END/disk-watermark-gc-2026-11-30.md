# Automatic disk reclamation by watermarks (2026-11-30)

## Root cause

Tonight the host ran out of disk twice (7 GB, 3.8 GB free) and a cargo build failed with ENOSPC. Every time somebody ran `repo cache gc --reclaim=…` by hand. Everything needed existed (collectors, `--reclaim`, machine budget, disk admission) but nothing resident watched the free space: the disk admission only runs inside a starting command, and its in-process recovery cannot help a build that is already running or a volume that fills between two commands.

Two further facts from the coordinator shaped the design:

- The 90 GB of `.cache/b/r` are sparse `fixed.dmg` images. Deleting files inside an image frees nothing on the host (macOS only unmaps containers up to 32 GiB, the in-place kick returned no blocks). Host-level space only comes back through a compaction.
- The cargo ENOSPC happened inside the fixed-size build image while the host still had about 9 GB. So there are two levels to watch: the host volume and the free space inside every image.

## Where it lives

The host-capacity warden is the resident process (one per machine, single instance by lock, already writes the state `repo capacity status` reads, ticks every 0.5 to 2 s, restarts itself on a source change). The resident sidecars only run on the group server. The disk admission (`💽️disk`, `admitBuildDiskV1`) read the free space through `measureCasPartitionV1`; the controller reads the same function plus the mounted images (`nativeFreeSpaceSyncV1`, backing file blocks).

New module (product, beside `💽️disk` and `🧹️disk-recovery`): `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/`

## Design

Schema first (`🧬️schema/🔣️.json`, policy values `🔣️.json`, bilingual messages in the schema):

- Host watermarks per platform (darwin, linux, win32): soft 25 / 20 / 25 GiB or 12 / 10 / 12 %, hard 15 / 10 / 15 GiB or 6 / 5 / 6 %, hysteresis 5 GiB or 2 %. A watermark is the smaller of bytes and percent of the volume (same rule as the free-space floors of the machine budget); target = soft + hysteresis. A tiny volume where the percents collide keeps hard below soft.
- Image watermarks (free bytes inside one image): soft 12 GiB or 15 %, hard 5 GiB or 6 %, hysteresis 4 GiB or 3 % of the image capacity.
- Machine file (`🎚️machine-budget.json`, key `diskWatermarks`): replaces any rule key by key (`soft`, `hard`, `hysteresis`, `images.*`) or `enabled: false`. `totalBytes` is now optional in that file. An inverted pair is refused (one bilingual line) and the declared numbers stay.

Controller (`🎛️controller`), driven once per warden pass, never blocks (the reclaim is a child process):

| Situation | Action |
| --- | --- |
| host free below soft | one `repo cache gc --reclaim=<up to target> --area=unit-cache,cargo-store` |
| host free below hard | `repo cache gc --reclaim=<up to target>` for the whole machine; a running soft or image reclaim is cancelled (SIGTERM, images stay whole) and replaced next tick |
| image free below its soft/hard | `repo cache gc --reclaim=… --area=<areas of that image>` (rust: unit-cache, cargo-store; others: the partition area); lowest free first, hard before soft |
| host low (soft or hard) and an image holds at least 8 GiB and 20 % of host blocks it no longer uses | `repo cache gc --idle` (compaction through the existing image lease path: exclusive image lease with one non-waiting try, so no build uses the image meanwhile) |
| image hard after a futile reclaim while the host has room | advice `growAdvised` in the state (growing is not automated, see open items) |

- Never two reclaims: one job at a time inside the controller plus a host-wide lease file (`warden/disk-watermark.lease.json`, pid and start, stale owners are taken over); the `repo cache gc` it starts also takes its own rust-image claim.
- Hysteresis: a level is left only above watermark + hysteresis. After a run the next one waits 30 s (soft) or 5 s (hard) when it freed at least 256 MiB, else 300 s (soft) or 60 s (hard); a hard run after a soft run, or after an escalation, starts at once. What a reclaim freed is read from the volume or the image, never claimed.
- Progress and cancellation: every output line of the child is the progress line in the published state (`gc.progress`), the abort signal ends the child, `stop` (warden ending, code change, machine file switching it off) cancels it, a run is capped at one hour. The warden does not idle-exit while the controller is busy (reclaim running or any level not ok).
- Observe mode (`--observe`, or a platform that is observe only) names the reclaim once and starts nothing.
- Report: `repo capacity status` prints the volume with watermarks and level, the running or cooling reclaim, the last reclaim, per image free inside, host blocks held, host-reclaimable bytes and level, the grow advice and counters, in en/de; `--json` carries the whole `disk` state (`warden/disk-watermark.json`, schema `State`, ignored when older than 30 s).
- Heavy admissions: `admitBuildDiskV1` takes `heavy` (cargo operation, or a target matching `wasm`). Below the host hard watermark plus the command's need, or below the hard watermark of the Rust image plus the need, it waits with a progress line (bilingual, names the image or volume, the watermark and the reclaim's last line) as long as a reclaim runs or is about to start (15 s grace), then falls through to the existing in-process recovery. It gives up (and lets the old path collect or refuse with the consumers) on: no controller state, reclaim cooling after a futile run, observe mode, 30 minutes. It never starts a reclaim itself, the warden owns it.

## Files

New under `…/🏗️build/🌡️host-capacity/🧹️disk-watermark/`: `🟦️.ts` (policy, thresholds, levels, pure decisions, state, status text, admission wait), `🔣️.json`, `🧬️schema/🔣️.json`, `🎛️controller/🟦️.ts`, `🔌️real/🟦️.ts` (lease, volume and image measurement, child process, machine file reader), `🧪️tests/🟦️.ts`, `🧪️tests/🧫️fixtures/🔣️.json` (30 scenarios), `🧪️tests/🧬️schema/🔣️.json`, `🧪️tests/🐍️oracle/🐍️.py`.

Changed:
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts` (option `watermark`, tick per pass, busy keeps alive, stop in `finally`, sources in the code digest), `…/🛡️warden/⌨️main/🟦️.ts` (wires the real controller, dynamic import so a failure never stops the memory warden).
- `…/🌡️host-capacity/⌨️command/🟦️.ts` (status lines and `disk` in `--json`), `…/🌡️host-capacity/💽️disk/🟦️.ts` (heavy wait), `…/🌡️host-capacity/🟦️.ts` (passes `heavy`).
- `…/⚡️caching/💾️storage/🧾️ledger/🎚️machine/🟦️.ts` and `🧬️schema/🔣️.json` (`diskWatermarks`, optional `totalBytes`).

## Tests (`repo test-file`, pass / fail)

- New `🧹️disk-watermark/🧪️tests/🟦️.ts`: 20 pass, 0 fail. Schemas closed (Ajv); 30 language-agnostic scenarios (free-space timeline, reclaim behaviour, admissions) replayed by the independent Python oracle (`🐍️.py`) and by the real controller plus the real admission wait under a fake clock; both equal the authored trace. Further laws: every started command line is accepted by `cacheArgumentsV1` with ledger areas only and the compaction equals the idle pass vector; watermark arithmetic per platform, override, ordering; hysteresis; lease takeover; real child process (progress lines, exit codes, cancellation); machine file reader; state file round trip and en/de status; MOUNTED warden loop (tick every pass, stays alive while busy, stop on end, a throwing controller does not stop the loop); disk admission waits for the image for a heavy command and not for a light one.
- Related suites: `💽️disk` 10 pass, machine budget 15 pass, warden 78 pass, `🛂️admission` 6 pass 1 fail. The failure is `claim is classified exactly once`: a peer added the catalogue command `claim` without classifying it in the admission table; not caused by this change.
- Host-capacity suite and cancellation suite: see the end of this file.

## Wasm needed

No (repo tooling only). Wardens restart themselves on the next start (digest changed).

## Open items

- Growing an image automatically when the host has room is not done: the controller only publishes `growAdvised`; the grow port (`📈️grow`) needs the image lease and a resize protocol I did not wire.
- Shard images (`.cache/b/r/s/<id>/fixed.dmg`) are not measured individually: host blocks and free space are read from the main image of each partition only, so shard compaction is left to `repo cache gc --idle` and the host-low trigger sees only the main image's reclaimable bytes. Whether an image of 90 GB needs splitting to 32 GiB containers so macOS can unmap in place is a layout change of the shard module, not made here.
- `repo cache status` does not yet print the per-image reclaimable host bytes (only `repo capacity status` and its JSON do); the numbers exist in the published state.
- The real warden was not restarted and the controller was not run against the real 150 GB cache; the real-machine paths are covered by unit laws only (volume and image measurement go through injected ports in the tests).
- Observe mode keeps `busy()` true while a level is not ok, so an observing warden does not idle-exit while the disk is low.

## Host-capacity suite result

`🌡️host-capacity/🧪️tests/🟦️.ts`: 20 pass, 0 fail. `🛑️cancellation/🟦️.ts`: 0 pass, 2 fail (`capacity run holds its grant while the grandchild handles SIGINT/SIGTERM`: the grants directory holds 2 entries where the test expects 1). That fixture only runs `repo capacity run` with a grant; none of the grant files, the gate or the run path were touched by this change (only the status printer, the disk admission and the loop option were), so I did not investigate it further; it is likely a peer change to grant sidecar files.

## Finishing round (coordinator items 1 to 5)

### 1. Automatic image growth

- Existing machinery reused, nothing re-invented: `growElasticImageInPlaceV1` (detach, `hdiutil resize` of the sparse backing, attach, receipt rewritten) takes the exclusive non-waiting lease `native-fixed-image:<dir>`, so no build holds the image while it is resized; a holder answers `held` and nothing waits. It sizes the growth with `storageGrowDecisionV1` (host reserve, alignment, the elastic maximum of the Rust image).
- New script `grow rust` in `♻️reset/📜️script.ts` (`readElasticGrowArgumentsV1`, `runRepositoryElasticGrowV1`) with target `repo-cache-reset:cache-grow-rust` in that project's `📋️project.json`; the minimum free bytes inside the image come from `SEMIO_IMAGE_GROW_MINIMUM_FREE_BYTES`. It prints one JSON line (`grown`, `held`, `declined`).
- Controller scope `grow`, event driven by the image level: an image below its hard watermark, in a partition with a `growTargets` entry (Rust home image) and with the host keeping at least its soft watermark after the growth (`host free - (image target - image free) >= host soft`), is grown first (growing deletes nothing). A growth that freed less than 256 MiB cools down (60 s) and the same tick falls through to the in-image reclaim. State, `repo capacity status` and the law show the scope; `growAdvised` is removed. Soft-level images are reclaimed, never grown.
- Not changed: `cache-grow-rust` is not in the native image-recovery table of `🚀️bootstrap/⌨️cli` (that table only drives the bootstrap recovery path); bootstrap cli tests 11 pass.

### 2. Shard images measured individually

`measureDiskImageFactsV1` reads the shard ledger of each partition (`readNativeImageShardLedgerV1`, `nativeImageShardFoldV1`, `nativeImageShardLayoutsV1`, `measureNativeImageShardFreeV1`): the home image keeps the partition id (`rust`), every live shard becomes `rust/<id>` with its own capacity, free bytes inside and backing blocks, and carries `partition`. Each image has its own level and marks (shard capacity decides). Reclaims and compactions are asked once per partition (cool-down keys `image:<partition>`, `compact:<partition>`), growth per home image only; shard growth stays with `growNativeImageShardV1` at lane birth. The 32 GiB unmap limit is already handled by `repo cache gc --idle` (`retireOversizeImagesV1` retires an oversize image whole and births it again under the limit), which is what the compaction scope runs.

### 3. `repo cache status`

Rows of mounted partitions carry `hostAllocatedBytes` and `reclaimableBytes` (`hostBlocksV1`: home plus every shard from the shard aggregate's slack, else backing blocks less bytes in use) in the text and in `--json`; a line `the host holds X for this image, Y of it reclaimable at host level (repo cache gc --idle)` (en/de) appears from 256 MiB reclaimable.

### 4. `claim` and the admission table

`repo claim` is the file-claims command (`🏷️claims`): claim, release, check and list file claims of agents in the machine state, plus the claim check of `repo land`. It writes small records, builds nothing and spawns nothing, so it is ungated with that reason in the corpus (`🛂️admission/🧪️tests/🧫️fixtures/🔣️.json`). Result: `🛂️admission` 7 pass, 0 fail.

### 5. `🛑️cancellation`

Root cause: the test counted all entries of `grants/`; a grant now has by design sidecar files (`<id>.attached`, `.stats`, phases) beside `<id>.json`, so a running grant showed 2 entries. Not caused by this work, and a test problem (the product behaves as designed). Fixed in the test: it counts the `<id>.json` grant records (`grantRecords`) while running and keeps the strict "directory empty" check after release (sidecars must be gone too). Result: 2 pass, 0 fail.

### Runs (pass / fail)

`🧹️disk-watermark` 23/0 (34 scenarios incl. growth and shard cases, Python oracle equal; shard and cache status and grow script laws), `💽️disk` 10/0, machine budget ledger `🧾️ledger` 15/0, `🧹️cache-gc` 24/0, `♻️reset` 13/0, host-capacity 20/0, `🛂️admission` 7/0, `🛑️cancellation` 2/0, warden 78/0, bootstrap cli 11/0.

### Still open

- The growth path, the shard measurement and the compaction were exercised through injected ports and the language-agnostic scenarios; they were not run against the real sparse images on this machine, and the running warden was not restarted.
- Shard images are reclaimed through the partition's ledger areas (one command per partition); a per-shard reclaim command does not exist.

## Urgent round: thrashing and builds damaged by the automatic reclaim

### Step 0: observe-only first

`🧹️disk-watermark/🔣️.json` has `reclaimMode: "observe"` (schema-required): the controller treats every tick as observe mode whatever the warden mode is (the memory ladder of the warden is untouched), so the automatic reclaim only reports `[disk] ... observe mode, repo cache gc ... not started`. The policy files are part of the warden's code digest, so the running warden replaces itself with the new code; `disk-watermark.json` shows `"mode":"observe"`. It stays observe until someone sets `enforce` on purpose (one word in that file) after the real-machine check.

### Thrashing, root cause (from `warden.log` 06:40 to 07:10)

The loop was: host free sits at the hard watermark (13.5 GiB), the host reclaim is cooling down after a hard run that freed nothing, so the controller started an in-image soft reclaim of `rust/d` instead (allowed while the host cools), and in the next tick the host decision, now hard with a running non-hard job, said `escalate` and cancelled it ("cancelling the soft reclaim and escalating"); the hard reclaim could not start (cool-down), so the image reclaim started again next tick, and so on, every 0.5 s. Second contributor: every edit of the watermark sources changed the code digest, the warden restarted and `stop()` cancelled the running reclaim ("reclaim hard cancelled").

### Fix

- `decideDiskWatermarkV1` (pure, mirrored by the Python oracle): a running reclaim is replaced only when (a) the volume is hard, (b) a hard reclaim could start now (not cooling down, `diskWatermarkCoolUntilV1`), and (c) the running one cannot reach its goal: a host or compaction reclaim whose goal free space (`start free + goal`) stays below hard watermark + hysteresis, or that ran `escalateStallMilliseconds` (120 s) with the volume still hard, or a reclaim that frees no host space (image or growth). Entering a level below its watermark and leaving it only above watermark + hysteresis was already the rule and is unchanged.
- A warden replaced by new code no longer cancels the running reclaim: `stop({detach:true})` on the `code` end leaves it running; the lease file records the child pid (`childPid`, set when the child is spawned) and stays held while the child lives, so the successor never starts a second one; any other end (signal, machine file off) still cancels.
- Scenario tests (language-agnostic fixture, Python oracle and real controller equal): soft reclaim replaced only when it cannot reach its goal in time (escalates at 122 s), soft reclaim that can reach its goal is not cancelled by a dip, free space oscillating around the hard watermark with an image reclaim running (no cancel, one run), free space hovering just under the hard watermark (one level event, one start per cool-down); decision laws for every running scope; observe policy law; detach and lease laws.

### Builds damaged by the whole-machine reclaim: what I found and what is guarded

What I could establish: `.cargo/config.toml` points Cargo's `build-dir` into `.cache/b/r/m/u/l/d/b`, so even a native cargo with `CARGO_TARGET_DIR=~/t/src-e2e` keeps its `deps`, `fingerprint` and `build` directories in the shared default lane of the Rust image; that is what `extern location for unicode_ident does not exist` and `could not write output` name. The units, lane-unit and target collectors were guarded in the first fix; the other paths of the whole-machine `repo cache gc` were not. I could not reproduce the incident with the original logs, so every path below is guarded with one rule rather than one suspect:

- New `🧹️gc/🛡️compilers/🟦️.ts`: `activeCompilerProfilesV1` (profile active when Cargo's own build-directory lock is held, by a native `cargo`, a test runner or `repo cargo`, or its lane has a live marker or build lease; every probe lock is released at once), `compilersActiveV1`, `compilerActiveInLaneV1`, `compilerActiveAboveV1`.
- `collectRustImageV1` (what `repo cache gc` runs for `unit-cache` and `cargo-store`, and the automatic reclaim): temporaries of a lane a compiler compiles in are kept (an unknown holder, checked again before every removal), incremental sessions below an active profile are held (also checked again right before removal), component runs are kept while any compiler is active below the store (new message `runsKept`), units and target directories keep their atomic lock rules.
- The generic `--reclaim` budget path of the runner: every collectable area of the Rust partition is treated as held (`cargo build`) while a compiler is active below the Rust image, so "additional oldest eligible entries, including below-budget ones" are never taken from it.
- Image level (`repo cache gc` whole run and `--idle`): `reclaimImages` drops the Rust partition from retirement of oversize images, dismantling, refresh and in-place compaction while a compiler runs below it, with a bilingual line (these operations only knew build leases, which a native cargo never takes).
- Tests: new `🛡️compilers/🧪️tests` (3 pass): real flock held by a child process as a native cargo holds it; a collection at maximum pressure during the active build removes none of its units, sessions or temporary files, while an idle lane is collected in the same run, and after the build ends the same collection reclaims them; component runs kept and released.

### Runs (pass / fail)

`🧹️disk-watermark` 26/0, `🛡️compilers` 3/0, `♻️auto-reclaim` 15/0, `🌱️incremental` 8/0, `🗑️temporaries` 20/0, `🧱️units` active-build 5/0, `🧹️cache-gc` 24/0, `💽️disk` 10/0, `🛂️admission` 7/0, warden 78/0, ledger 15/0.

### Open

- The image-level gate (`reclaimImages`) is covered by the shared probe law but has no test that runs the whole `repo cache gc`; the retirement itself is not run against a real image here.
- The automatic reclaim stays `observe`; switching it to `enforce` should wait for a run on the real machine with a native cargo active, watching `warden.log` for `[disk]` lines.

## Review of the observe period and switch to enforce (10:10)

### What the warden logged in observe mode

`warden.log` has no time stamps; the observe period starts at the first `observe mode` line (line 9923 of 10023) and ends at the file end (10:03). In it:

- 5 `[disk]` lines, all of the form `observe mode, repo cache gc ... not started`: free space fell from 24.93 GiB (soft) over 24.87, 24.75, 19.02 to 13.47 GiB (hard), then, with no further level change, to 3.7 GiB at 10:03 (`disk-watermark.json`: level hard, mode observe, started 0, escalated 0, cancelled 0, failed 0, futile 0, gc idle).
- 0 starts, 0 escalations, 0 replacements, 0 cancellations, 0 repeated lines. No thrash. Seven `warden stopped: its own source changed` restarts in that window are the edits of this work (digest changes), none of them a reclaim cancel.
- Limit of the evidence: observe mode logs a level once per change, and the compiler guard runs inside `repo cache gc`, not in the controller, so this log cannot show what the guard would have skipped.

### Guard check against the live machine (native builds active)

`activeCompilerProfilesV1` on the real store at 10:07 named `u/l/d/b/debug` active (the shared lane of the restock editor tests). A real `repo cache gc --reclaim=20GiB --dry-run` at that moment (the whole-machine command the hard level runs) reported: `Keeping rust-tmp, nx-tmp, compile-cache-rust: in use (cargo build)`; `compiler temporaries: would remove 0`; `incremental sessions: would remove 0`; `component runs: would remove 0`; `build units: would remove 0 of 2468 (2468 held by running compilers)`; `target directories: would remove 0`; `Image rust not retired, compacted or refreshed: a compiler is running below it`. Nothing a running build uses is touched.

The same dry run shows how little the reclaim can give while builds run: `Cache cleanup would remove 0 ... 7 entries of live holders stayed protected`, the machine plan says 12 GiB to evict but 0 B removable now. So the reclaim is safe here but cannot by itself keep the volume from filling.

### Decision

Both conditions hold (no thrash in the log, guard confirmed live): `reclaimMode` is `enforce` again. Controller laws 27/0, warden 78/0. The switch is one word in `🧹️disk-watermark/🔣️.json`.

### Build directories outside `.cache`

Measured now: `/Users/ueli/t/src-wasm` 21.1 GiB, `src-hub` 19.6 GiB, `src-e2e` 13.3 GiB, 54 GiB together on a 228 GiB volume with 12 GiB free; nothing manages them, so no reclaim sees them. That, not the managed caches, is what took the volume from 25 to 4 GiB.

Done (accounting, no deletion): the controller now counts the child directories of `unmanaged.roots` (`{home}/t`, schema-declared, machine-file customisable via the policy file) with `du` at low priority in the background, only while a level is not ok, at most every 15 minutes, ignoring those under 1 GiB, and publishes them as `unmanaged` in the state; `repo capacity status` prints `Build directories outside the managed caches hold 54 GiB the reclaim cannot free (path size, ...)` with the way out (en/de). They are reported, never collected: nothing tells whether a build still uses one.

Recommendation (not done, live directories are not moved):
1. Point the native-fallback target directories at a managed lane instead of `~/t/*`: the repository config already names the lane (`target-dir = .cache/b/r/m/u/l/d/t`, `build-dir = .cache/b/r/m/u/l/d/b`), so the wave rule `CARGO_TARGET_DIR=/Users/ueli/t/src-e2e` duplicates what the managed lane `d` already provides and holds a second copy of the target data; a native build should use the lane (or one lane per project, `repo cargo --store=shared`), where the compiler guard, the budget and the image compaction see it. The `--target-dir` per project (hub, wasm, e2e) only needs a lane id, not a new location.
2. Until then run `cargo clean --target-dir /Users/ueli/t/<dir>` (or remove the directory) when its build is finished; src-wasm (21 GiB, last used Nov 27) and src-e2e (13 GiB, last used Nov 29) look finished.
3. If native directories outside the checkout must stay, register `~/t/*` as a ledger area with a quiet age and the Cargo lock check (the guard works on any directory with `.cargo-build-lock`), so `repo cache gc` may collect idle ones.

New test (27 pass in `🧹️disk-watermark`): the census measures once per period, only when asked, biggest first, drops small ones, and the status text carries the total and the advice in both languages.

## 00:35 fall to 1.0 GB free under enforce: why the hard level did not help, and the fix (2026-12-01)

### What the log shows (`warden.log`, last `[disk]` lines before the drop)

- 24.6 GiB free: a soft reclaim (`--area=unit-cache,cargo-store`) starts and ends `futile, freed 0 B` within seconds, free already 16.8 GiB.
- 13.48 GiB: the hard reclaim (`--reclaim=20GiB`) starts and ends `futile, freed 0 B` within seconds, free 1.3 GiB. Then the in-image reclaim of `rust` (413 MiB free inside) and a second hard start at 16.5 GiB.
- Earlier in the night the same whole-machine reclaim had freed 21.86 GiB once (no compiler was active then); a compaction `--idle` at 24 to 26 GiB had freed 9.87 GiB; many hard runs ended `failed` with 0 to 4 GiB freed.

So the hard level did trigger, immediately, and was effective in nothing. Four causes, in the order they cost space:

1. The compiler guard was too broad for the one operation that frees host space safely. With a native cargo active below the Rust image (always, in this wave), `repo cache gc` dropped the whole Rust image from `reclaimImages`: no retirement (right), but also no online return of its freed blocks. The Rust image holds about 62 GB of host blocks for 6.6 GiB of content (`du .cache/b/r`), and the online return (`kickRepositoryShardsOnlineV1`, TRIM under a shared lease, nothing moved or detached) is exactly what returned the 22 GB the manual run found. Content collectors have nothing to free while the build holds its lane, so the hard run freed 0 B.
2. Cool-down: a futile hard run waited 60 s before the next, while the volume lost 12 GiB in about 30 s.
3. Priority: the reclaim is a `repo` command and queues for a memory grant like any batch work (a dry run of it waited 221 s behind builds under load), so a hard reclaim could start late.
4. Admissions: below the hard watermark a heavy admission gave up as soon as the reclaim was cooling, idle or observed, and went on to run into the full volume.

A compaction job running (blocking) the hard reclaim was not what happened here (the compaction runs were over before the fall; and the escalate rule already replaces a compaction that cannot reach its goal), but a compaction of a long `--idle` pass could hold the hard level for up to the stall time (120 s); kept as is, documented.

### Fix

- Online return allowed under an active compiler: `reclaimImageIfQuiescentV1` takes `onlineOnly`; `repo cache gc` (whole run and `--idle`) now keeps the Rust image in the compaction step with `onlineOnly` while a compiler runs (no relayout, no exclusive detach cycle; skip reason `compiler-active` added to the receipt schema), and keeps retirement, dismantling, regrowth and refresh of the Rust image excluded while a compiler runs.
- Hard reclaims are interactive requests (`SEMIO_HOST_CAPACITY_PRIORITY`, schema-declared per level: hard `interactive`, soft `batch`); the hard futile cool-down is 15 s instead of 60 s.
- Heavy admissions wait below the hard watermark whatever the reclaim does (running, about to start, cooling, observed): they poll until space is back and give up only on no controller (the old in-process recovery then judges, collecting or refusing with the largest consumers) or after the 30 minute limit. Heavy now means cargo, wasm and journey targets (`heavyTargetPattern`), and `repo capacity run <non-repo command>` (journeys, test runners, compilers started by hand) waits too, only when a warden publishes a fresh state; `repo` commands never wait there (they pass the disk admission themselves, and the commands that free space must not wait for space).
- Diagnosis: every reclaim writes its output to `warden/disk-watermark.reclaim.log` (start line with level, scope, pid and arguments, every output line, end line with exit code), cut back above 1 MiB; the cause of a futile run is now readable.

### Scenario tests

- New in the language-agnostic fixture (39 scenarios, Python oracle and real controller equal): `a fast fill during an active compiler`: soft reclaim frees nothing (3 s), free falls to 13.5 GiB and then 1.5 GiB, the hard reclaim starts at the next tick, a heavy admission arrives mid-fill and waits until the hard reclaim made room (8 s). Changed scenarios: admissions that used to give up on cooling, observe or idle now keep waiting and go on when space comes back; hard cool-down 15 s.
- Laws: journey targets are heavy; `capacity run` waits for a journey/compiler command and never for `repo`; hard requests carry the interactive class and soft the batch class; the reclaim log holds start, output and end; the receipt schema has `compiler-active`.
- Runs (pass/fail): `🧹️disk-watermark` 31/0, host-capacity 21/0, `💽️disk` 10/0, `♻️reset` 14/0, `🛂️admission` 7/0, `🛑️cancellation` 2/0, warden 79/0, `🛡️compilers` 3/0. `🧹️cache-gc`: 24 pass, 1 fail (`a store over its quota with a declared dedupe place`): a peer is editing `🎚️machine/🔣️policy.json` right now (new dedupe target `dependency-generations`, changed weights and total), so that test follows their unfinished change, not mine.

### Still open

- The reclaim cannot free what the fill itself writes: the volume lost 12 GiB in 30 s to a build writing outside the managed caches. The accounting of unmanaged build directories and the recommendation to move native targets into a managed lane (previous section) remain the real fix for that.
- The online return depends on `repositoryPartitionReclaimDueV1`/the kick rule of the Rust image; it was not run against the real sparse images here, only the decision and the gate.

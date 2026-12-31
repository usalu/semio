# Cost of one cached compile unit (2026-12-31)

Read-only analysis. No build, test or compile was run, and nothing was measured. Every duration below is either one of the facts given with the task or marked as an estimate.

Short names used here:

- `U` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache`
- `L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`
- `ADM` = `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission`
- `🛰️broker` = `L/🏃️process/🦀️cargo/🛤️native/🛰️broker`

## First correction: which wrapper runs

The wrapper that runs in fleet mode (remote cache on) is `U/📜️script.ts`, not `U/📜️core.ts`. `U/🚪️launch/🟦️.ts` names `../📜️script.ts` as `UNIT_CACHE_SCRIPT_V1`. `core.ts` is only reached through `📜️local.ts` (local-only mode). The two files are near copies (554 and 546 lines) and have drifted: `script.ts` imports `🛰️fleet/🟦️.ts`, `core.ts` imports `🛰️fleet/⚙️core.ts`. Line numbers below are from `script.ts`. The duplication is a problem of its own: a speed fix must go into both, or one must go.

## The process chain per rustc call (macOS)

1. Cargo starts the sealed stand-in, a `/bin/sh` script: `U/🚪️launch/🟦️.ts:73-74`, `` exec <runtime> <script> "$@" ``.
2. `sh` replaces itself with **Bun** running the sealed `📜️script.ts`. It is not a native binary and not a bundle (only Windows compiles one, `launch/🟦️.ts:123`).
3. On a compile, the wrapper starts `SEMIO_UNIT_CACHE_INNER`, which is `[repo binary, rustc]` (`U/🔗️native-chain/🟦️.ts`, `inner:[input.scheduler,input.compiler]`). The repo binary in wrapper mode (`L/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs:829`, `SEMIO_CARGO_WRAPPER`) asks the broker and then starts rustc.

How much is imported: a static walk of the relative imports from `📜️script.ts` (my own script, over source text, approximate) reaches **about 800 files, 10 MB, of which about 500 TypeScript files with 7 MB**. It pulls in among others the host-capacity warden, the admission policy, lease retirement and several JSON schemas of 100 to 200 KB. This is loaded again in every process.

Bun's transpiler cache may be off as well: `L/../🚀️launcher/🗂️registry/🔣️.json:47-48` sets `"BUN_RUNTIME_TRANSPILER_CACHE_PATH": "0"` for every Bun the launcher starts. **I could not find out** whether the Cargo of the measured run inherited it. `ps -E` on a live wrapper answers that.

## (a) Miss that compiles and stores

"Holds" means the job token waits for it. With one token, the next compiler cannot start until the wrapper process has ended, so everything inside the wrapper holds.

| # | Step | Where | Holds? |
|---|------|-------|--------|
| 1 | `sh`, Bun start, load of the module graph | `launch/🟦️.ts:73` | holds |
| 2 | Argument canonicalisation; reads crate sources for the module remap; compiler probes are memoised per Cargo process | `script.ts:202-225`, `🔏️key/🟦️.ts:297` | holds |
| 3 | Input manifest: local file, else **one GET** to the hub (a "none" answer is kept only 30 s) | `script.ts:277`, `🛰️fleet/📋️manifest/🟦️.ts:11,124-126` | holds |
| 4 | Hashing: sources and externs, memoised by size, mtime, ctime and inode | `💾️store/🟦️.ts:90-98`, `🔏️key/🔗️sources/🟦️.ts:56-71` | holds |
| 5 | Local lookup (miss) | `script.ts:374` | holds |
| 6 | Unit claim lock on this machine; returns at once when free | `script.ts:413`, `🔒️lock/🟦️.ts:126-139` | holds |
| 7 | Root hint **GET** (only for "covered" units) | `script.ts:422` (`adopt`) | holds |
| 8 | Unit lookup **GET**, then claim **POST**, one after the other. Lookup budget 3 s floor, 10 s unknown cost, 30 s ceiling; claim 1.5 s | `script.ts:423`, `🛰️fleet/⚙️core.ts` `obtainFleetUnitV1`, schema `timeouts` | holds |
| 9 | Miss explanation (slot keys, up to 4 GETs and blobs) is started | `⚙️core.ts` `explainFleetMissV1` | runs beside, but see 14 |
| 10 | Offload gate (mode `distribute` by default): dynamic imports of offload, admission and sampling; may ask the fleet | `script.ts:339` and after | holds |
| 11 | Compile slot of the unit cache (ticket and lock files). Broker headroom answers `none` at once because the native chain sets `brokerReplay:"unsupported"` | `script.ts:238-247`, `⏳️admit/🟦️.ts`, `🛰️broker/🟦️.ts` `askableBrokerOfV1` | holds |
| 12 | Front-end thread policy (more dynamic imports); shared units are forced to one front-end thread | `script.ts:248`, `🔏️key/🟦️.ts:219-220` | holds |
| 13 | Repo binary starts, connects to the broker, **waits for admission**, starts a sentinel `sh`, runs rustc, reports `done` | `ADM/🦀️.rs:1137-1235`, `🧰️framework/🔨️modules/🏃️process/🪓️termination/🧹️session/🦀️.rs:77-89` | holds |
| 14 | Waits **up to 1.5 s** for the explanation of step 9 | `script.ts:453` | holds |
| 15 | `completeInputsV1`: when the input set grew **or no manifest existed yet**, writes it and **uploads it in the wrapper** (blob PUT, then AC PUT) | `script.ts:403` | holds |
| 16 | One `rustc -Z ls=root` per `.rmeta`, through the repo binary (two process starts) | `script.ts:471`, `🔭️interface/🟦️.ts` `listRootV1` | holds |
| 17 | Publish to the machine store: each output is read and hashed, cloned, read and hashed again; entry written | `script.ts:477-480`, `L/🏗️build/🗄️cas/🗃️store/🔁️sync/🟦️.ts:56-65` | holds |
| 18 | Fleet upload: a job file in the spool, detached uploader started if none lives | `script.ts:486`, `⚙️core.ts` `shareFleetUnitV1` ("Never waits for the network") | **beside / after** |
| 18b | Exception: spool full, the wrapper polls for room up to 30 s | `⚙️core.ts` `shareFleetUnitAwaitingV1` | holds |
| 18c | Root-keyed units: claim, root hint PUT and GET in the wrapper | `script.ts:494` | holds |
| 19 | Process exit; Cargo frees the token | `🏁️exit/🟦️.ts` | |

So a first-time miss makes, one after another, about 3 questions before the compile (manifest GET, unit GET, claim POST; 4 with a root hint) and 2 manifest writes after it. That fits the given 2,414 action-cache misses for 801 units (about 3 each), but it is my inference.

Each wrapper is a new process with its own HTTP client. `cacheTransportV1` (`L/🏗️build/🌐️remote-cache/🔌️keep-alive/🚇️relay/🟦️.ts:107`) sends short-lived processes through a local relay **only for `http:` endpoints and only while a relay socket exists**. I did not check which applied on the Mac mini. Without the relay every process connects (and for TLS, handshakes) anew.

## (b) Hit from the machine's own store

| # | Step | Where | Holds? |
|---|------|-------|--------|
| 1 | `sh`, Bun start, module graph | as above | holds |
| 2 | Canonicalisation, memoised probes | `script.ts:202-225` | holds |
| 3 | Manifest: local file; a unit whose slot has none asks the hub once per 30 s | `script.ts:277` | holds |
| 4 | Hashing of sources and externs | as above | holds |
| 5 | Lookup: read the entry, re-hash its dependencies, hard-link keepers, pin | `💾️store/🟦️.ts:241-257` | holds |
| 6 | Restore: clone each object, rename, touch, stamp | `💾️store/🟦️.ts:279-300` | holds |
| 7 | Checks: list the deps directory, compare crate hashes from sidecars (rustc is started only when a sidecar is missing); settle identities | `script.ts:309` (`serve`), `🔭️interface/🟦️.ts:333-340,412-427` | holds |
| 8 | Broker replay: none (`unsupported`) | `🛰️broker/🟦️.ts` `replayCachedUnitV1` | no cost |
| 9 | `event("hit")`, then upload of a never-shared manifest if one is held (network), lookup record, upload offer (job file) | `script.ts:365,374` | holds; the upload of the offer runs beside |
| 10 | Process exit | `🏁️exit/🟦️.ts` | |

Of the 231 s of the second run, about 0.29 s per unit include Cargo's own time and 18 compiled units. **Inference:** step 1 is the largest part of a hit. Nothing in the code settles this; the measurement below does.

Waits on the lock and the slot are unlikely on a quiet machine. The slot files sit in the cache root, so other builds that share the root compete for them.

## What already records a duration

| Source | File | What it holds |
|--------|------|---------------|
| Wrapper events (`emitUnitEventV1`, `💾️store/🟦️.ts:101`) | `<store>/u/x/<lane>.jsonl` | `atMs`, `pid`, `crate`, `kind`, `milliseconds`, `waitedMs` |
| Broker observations (`L/🏃️process/🦀️cargo/🛤️native/🛰️broker/🦀️.rs:1023-1031`, `record`) | `<store>/build-telemetry/units-<os>-<arch>.jsonl` | `wall_ms` = rustc only (after admission to exit), `cpu_ms`, `at_ms` = end; successful units only |
| Unit cost (`writeUnitCostV1`, `🚀️offload/🚦️admission/🟦️.ts:229`) | `<store>/u/c/` | per crate, smoothed: the whole inner call, admission included |
| Cargo phase ledger (`⏱️ledger/🦀️.rs:125`) | `<store>/timing/cargo-phases.jsonl` | phases of the launch only, nothing per unit |

Event kinds and what their `milliseconds` mean:

- `hit`: from `started` (`script.ts:257`) to after the restore.
- `miss`: from the end of the lookup (`compiled`) to after `completeInputs`. It contains offload gate, slot, scheduler, admission, rustc, the 1.5 s wait and the manifest upload.
- `publish`: from just before `completeInputs` (`published`, line 459) to after publishing. It contains manifest upload, rmeta listing and store write. It overlaps the end of `miss`.
- `remote-miss`, `remote-hit`: the unit lookup. `remote-claim`: up to the granted claim. `manifest-fetch`: only when the hub had one.
- `slot-wait`, `lock-wait`, `lock-timeout`: waits.

**Not recorded:** process start and module load, canonicalisation before `started`, single hub requests other than those above (manifest miss, manifest upload, root hint), broker admission wait, the tail after `publish`.

## Breaking a run down without new code

All of this reads files of a finished run. Use the runs that exist if their lane files are still there.

1. **Startup plus Cargo per unit.** Order events by `atMs`. For unit n+1, `start = atMs - milliseconds` of its `hit` (or of its first `remote-*` minus its duration). The gap from the last event of unit n to that start is: tail of n, Cargo, `sh`, Bun, module load, canonicalisation. On run 2 this splits the 0.29 s directly into `hit.milliseconds` and the rest.
2. **Startup alone.** Time the sealed stand-in under `<store>/u/bin/` with `--semio-unit-cache x`. It loads the whole graph and then fails on the missing `--root`. Repeat with `BUN_RUNTIME_TRANSPILER_CACHE_PATH` unset and `=0`. Compare with `bun -e 0`. Bun's `--cpu-prof` on the same call names the expensive modules.
3. **Lookups.** `remote-miss.milliseconds` and `remote-claim.milliseconds`, summed over the run.
4. **Around rustc.** `miss.milliseconds - wall_ms` (join by crate and time) = gate, slot, scheduler start, admission wait, sampler tail, manifest upload, explanation wait.
5. **Admission wait.** `miss.atMs - miss.milliseconds` to `units.at_ms - units.wall_ms` is the time from end of lookup to rustc start.
6. **After rustc.** `publish.milliseconds` for the post work; `miss.atMs - units.at_ms` for exit of rustc to the miss event.
7. **Hub share.** Run 2 with an empty store: once with `SEMIO_UNIT_CACHE_REMOTE=off`, once on. The difference is the fleet tier. Do it on a quiet machine, because other units disturbed the given numbers.

## Proposals, ordered by expected gain

Gains are estimates for 800 units unless a figure comes from the code. Measure step 2 above before building proposal 1.

### 1. Ship the sealed wrapper as one prebuilt file and load the rare paths lazily

Seal a bundle (`bun build --target=bun`, or `--compile`, which `UNIT_CACHE_NATIVE_BUILD_V1` already does for Windows) instead of about 800 loose files, and move gc, manage commands, offload, warden and uploader code behind dynamic imports that a hit never reaches. Also stop passing `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0` to the wrapper if it is inherited.

- Gain: applies to hits and misses. My guess is 0.1 to 0.2 s per unit (80 to 160 s per run). Not measured.
- Risk: code that resolves paths from `import.meta` breaks in a bundle (`checkoutRootOfScriptV1`, `UNIT_CACHE_SCRIPT_V1`, the uploader's script path, `physicalSourceOriginV1`). The reason for the launcher's `=0` (cache replays paths of another checkout, `🚀️launcher/README.md:62`) must stay solved.
- TypeScript only.

### 2. No hub write and no explanation wait while the token is held

Put manifest upload and root-hint publication into the spool job, so the uploader does them in order before the result. Do not wait for `explaining` (`script.ts:453`); print it only if it is already there, or let the uploader log it.

- Gain: per first-time miss 2 sequential round trips (more for root-keyed units) and up to 1.5 s when the compile was shorter than the explanation. With a slow hub (16 timeouts seen) this is probably tens of seconds or more.
- A related step: start manifest GET and unit GET together, or let the hub answer lookup and claim in one request (the latter needs a hub change).
- Risk: other machines see a manifest later and compute a different key; the root hint must still arrive before the result that depends on it.
- TypeScript only.

### 3. Remove two fixed sleeps around every compile

- The progress sampler sleeps in 100 ms slices and is joined after rustc has ended: `ADM/🦀️.rs:1149-1151` `for _ in 0..10 { if finished...; std::thread::sleep(Duration::from_millis(100)); }` and `:1161` `sampler.join()`. Mean extra about 50 ms. Use a condvar or `park_timeout` with `unpark`.
- The broker accepts with a non-blocking socket and sleeps when idle: `🛰️broker/🦀️.rs:1064` `std::thread::sleep(poll)`, `🛰️broker/🧬️schema/🔣️.json:26` `"listenerPollMilliseconds": 50`. Each compile opens a new connection, so mean extra about 25 ms. Block in `accept` and wake it on stop.

- Gain: about 75 ms per compiled unit, about 60 s for 801 units. This is the best founded figure: it follows from the code.
- Risk: stop and shutdown of the broker must still wake `accept`; the sampler must still end when the connection is lost.
- **Native release** (Rust).

### 4. Cheaper work after rustc

Call the real compiler (last element of `inner`) for `-Z ls=root` instead of going through the repo binary, run the listing while outputs are being published, and hash each output once (`putCasFileSyncV1` reads and hashes twice; hash the clone only).

- Gain: one process start and one extra read and hash per unit; my guess is 20 to 50 ms per compiled unit.
- Risk: the listing must use the same toolchain environment; hashing only the clone must keep the rule that the object name is the digest of the stored bytes.
- TypeScript only.

### 5. Keep the uploader out of the compiler's way

The collector is started one priority step lower (`launch/🟦️.ts`, `setPriority(child.pid,10)`), the uploader is not (`🛰️fleet/📤️uploader/🟦️.ts`, `startUploaderV1`: no `setPriority`). Lower its priority too, and the sidecar's restart of it.

- Gain: unknown. It only matters while 5,029 blob uploads run beside the compiler; the given numbers cannot separate this.
- Risk: the spool drains more slowly on a busy machine and other machines get hits later.
- TypeScript only.

## Other things to check, not proposals

- Compiled shared units are forced to `-Z threads=1` (`🔏️key/🟦️.ts:219-220`), the baseline used the repository's rustflags. With one job token the difference is probably small, but I did not verify it. Compare the summed `wall_ms` of the same crates in both runs; that also shows contention.
- The broker may make units wait for memory. The baseline of 334 s had no broker. Step 5 above shows how much of the 829 s is admission.

## What I did not read or could not find

- The keeper-link, pin and lane-ownership helpers only in excerpts; the gate logic of the offload only at its call site.
- Whether the relay ran, whether the endpoint is `http:` or TLS, and whether the transpiler cache was off in the measured run.
- The start cost of the `repo` binary in wrapper mode.
- Whether the sealed copy that ran in the measured run equals today's tree.

# 🔎 Store-write audit: eight test files (read-only, overlay `/Users/ueli/.l/3f08/warm-0`)

Scope: the eight `🟦️.ts` test files below `🔨️modules/📚️library/`. Read only; nothing was run or changed in the overlay.

Question per file: does it start a real cargo/rustc/bazel/`repo` process, and can it reach a real shared store (CAS, machine state, host capacity, fleet store, unit cache, `~/.local/share/semio`, `~/Library/Caches/semio`, `~/.cache/semio`), the native publish/seal/approve/install code, or another machine?

## Verdicts

| # | File (under `🏗️build/` or `⚡️caching/`) | Verdict |
|---|---|---|
| 1 | `⚡️caching/🦀️cargo/🗃️unit-cache/🧭️remap/🧪️tests/🟦️.ts` | SCRATCH ONLY |
| 2 | `🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/🟦️.ts` | SCRATCH ONLY (opt-in env `SEMIO_TEST_FLEET_OUTPUT_REPO` runs a named `repo` binary) |
| 3 | `🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/🟦️.ts` | SCRATCH ONLY |
| 4 | `🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/🎯️determinism/🟦️.ts` | SCRATCH ONLY |
| 5 | `🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/🕸️wasm-cdylib/🟦️.ts` | SCRATCH ONLY |
| 6 | `🏗️build/🌐️remote-execution/🛰️sidecar/⏸️release-yield/🧪️tests/🟦️.ts` | SCRATCH ONLY |
| 7 | `🏗️build/🚢️fleet-status/🧪️tests/🟦️.ts` | SCRATCH ONLY (opt-in env `SEMIO_TEST_FLEET_READER`, `SEMIO_TEST_FLEET_STORE_OUT` spawn a named native reader and write to a named path) |
| 8 | `🏗️build/🧭️selection/👁️watch/🧪️tests/🎟️phase/🟦️.ts` | SCRATCH ONLY |

No file calls native publish, seal, approve, receipt or self-reinstall code. No file contacts another machine. `publish` in files 2 and 7 is an injected callback or a reader name, not the native publish.

## Evidence per file

### 1. unit-cache remap tests
- Real processes: `python3 -I` (`:13`), `rustc` (`:40`, `:96`, `:102`, `:137`, `:189`, `:245`), `strings` (`:42`), `rustc --print sysroot` and `rustc -vV` (`:66`), `rustCommitV1` probe (`:80-84`, `unit-cache/🔏️key/🟦️.ts:324-325`).
- Environment: `process.env` is inherited whole (`:40`, `:66`, `testRustEnvironmentV1` in `🧪️tests/🧰️workspace/🟦️.ts:10`). Only `RUSTUP_TOOLCHAIN` is overridden. HOME, CARGO_HOME, CARGO_TARGET_DIR and SEMIO_* are inherited but never written by rustc.
- Output and temp dirs: all under `mkdtempSync(tmpdir())` (`:33`, `:68`, `:82`, `:89`, `:113`, `:128`, `:182`, `:209`, `:240`).
- `rustCommitV1` writes its probe memo under its `root` argument, which is the scratch dir (`unit-cache/🔏️key/🟦️.ts:324-325`).

### 2. remote-operation tests
- Real processes: `process.execPath` (Bun) children (`:227-228`, `:343-344`); `python3`/`testPythonV1` oracle (`:74`, `:456`, `:470`). The worker's `repo: "/bin/repo"` is string data only (`:56`, `:101`); `begin()` returns an argv and never spawns it.
- Opt-in: `:282-327` and `:300-327` run only when `SEMIO_TEST_FLEET_OUTPUT_REPO` is set. They then use that path as the native reader and call `repoProfileV1()` (`:287`).
- Store-like paths: `temporary()` uses `SEMIO_TEST_ARTIFACT_DIR` or tmpdir (`:49`). The fleet store is a temp dir via `SEMIO_FLEET_STORE_ROOT` (`:540`). Host capacity is a temp dir via `SEMIO_HOST_CAPACITY_DIRECTORY` (`:606`). The identity test writes under its root (`:537`; `ensureFleetIdentityV1` uses `machinePathV1(root)`, identity module line 59).
- Publish/adopt: `publish` and `adopt` are injected (`:364`, `:369`, `:371`, `:365`).
- Other machines: the endpoint `http://10.0.0.5:8980` (`:423-425`) is fixture data. `openOffloadSessionV1` with injected `content` skips the health probe (`offload/🟦️.ts:186-194`), so nothing is contacted.

### 3. offload tests
- Real processes: `rustc` (`:107`, `:176`, `:451`, `:582`, `:622`, `:692`), `python3` (`:109`).
- Loopback only: `Bun.serve` on `127.0.0.1` (`:487`), endpoints `grpc://127.0.0.1:1` (`:474`, `:490`).
- TEST-NET `192.0.2.1` (`:561`) appears in a fleet-headroom test whose scheduler is injected (`:561-564`), so no contact.
- Scratch: `SEMIO_TEST_ARTIFACT_DIR` or tmpdir (`:272`, `:280`, `:293`, `:305`, `:320`, `:448`, `:473`, `:489`, `:531`, `:610`, `:650`, `:656`, `:689`).

### 4. determinism tests
- Real processes: `rustc` at `:17`, `:19`, `:30`, `:58`, `:60`, `:97`, `:99`, `:121`, `:123`, `:149`, `:173`.
- Environment: `testRustEnvironmentV1` inherits `process.env` (`:12`). `machine()` sets HOME and CARGO_HOME to scratch (`:154`, `:168-169`), and the registry and dependant compiles use those (`:173`). The local compiles at `:58`, `:60`, `:97`, `:121` use `environmentOf` with no HOME, so they inherit the real HOME and CARGO_HOME. rustc does not write there.
- Temp dirs: `mkdtempSync(tmpdir())` at `:39`, `:75`, `:95`, `:127`, `:153`, `:184`.

### 5. wasm-cdylib tests
- Real processes: `rustc --print sysroot` and `rustc -vV` at module load (`:72`, `:74`), which run even when the wasm target is missing. The actual compiles are `compileLocallyV1` (`:94`, `:96`) and `runAction` (`:111`). Gated by `test.skipIf(!installed(target))` (`:128-129`).
- Env: inherited via `testRustEnvironmentV1` (`:111`). rustc writes only to the scratch `out` dir.
- Temp dirs: `:78`. Remote is faked with `Sink` (`:118`).

### 6. release-yield tests
- Real processes: `python3 -I` oracle (`:24`). `ps -A -o args=` is spawned only by `processCommandsV1` (`release-yield/🟦️.ts:16`). The tests call `releaseBuildRunningV1` with an injected list (`:50-57`), so the default `ps` is never reached.
- Store: `SEMIO_CAS_ROOT` is set to a temp dir (`:79`), so the spool registry is under it (`spool-registry` `:14`, `:16`, via `casRootV1`, which honours `SEMIO_CAS_ROOT`, `🏗️build/🗄️cas/📍️root/🟦️.ts:6`).
- Upload path: the sweep finds the root gone and only forgets the registration (`spool/🟦️.ts:30`). It never reaches `startUploaderV1` (`:36`) or the darwin custody branch (`:38`).

### 7. fleet-status tests
- Real processes by default: `python3` oracle (`:29`).
- Opt-in: `:725-760` and `:910-922` run only when `SEMIO_TEST_FLEET_READER` is set (native executable spawn at `:752`). The output path `SEMIO_TEST_FLEET_STORE_OUT` (`:726`) is written only if that env is set.
- Hostname apply (`:703-723`): all ports are injected (`hostname:{interactive, answer, run}`, `:707`), so no `sudo scutil` runs.
- Status with `readers: {}` (`:957`): `⌨️command/🟦️.ts:80` uses `??`, so an empty object means no readers run.
- Storage reader (`:273`) passes `process.env`, but the size ledger is written under the workspace root only (`🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts:207`, `cacheRootDirectoryV1(workspace)`).
- Heal audit (`:1033-1044`) reads a temp folder only.

### 8. watch-phase tests
- No `spawn` anywhere in the file. The watch owner's `runOwnedCommand`, `openWatchSetV1` and child ports are fakes (`:44-50`), and the child runner is faked (`:47`).
- Real module that runs: `processWatchCanaryV1`, which when subscribed creates a `mkdtemp` under tmpdir, calls `fs.watch` on it, and registers a process `exit` cleanup (`💓️watch-liveness/🟦️.ts:48`, `:56`). Scratch only.
- `compilerAdmissionBudgetV1` is a pure budget calculation (`🎫️lease/🟦️.ts:39-42`).

## Not opened (residual risk)
- Internals of `planOffloadV1` and `offloadRustcUnitV1` beyond the env reads I traced. The toolchain probe in `workerRustSourceRemapV1` is in-process memo with `spawnSync` read-only probes (`🧰️toolchain/🟦️.ts:115-121`).
- `repoProfileV1` (used only in the opt-in test of file 2).
- `readFleetStorageV1` beyond its size-ledger write path.

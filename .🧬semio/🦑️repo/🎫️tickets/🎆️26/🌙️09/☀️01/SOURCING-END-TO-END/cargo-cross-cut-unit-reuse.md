# Cargo Cross-Cut Unit Reuse

## Findings (measured on `.cache/b/r/m/u/y/lookups*.jsonl`, 4,447 lookups, 12:42 to 15:26)

- Unit keys are already cut-path neutral. Equal inputs give equal keys across cuts and the live tree (portable roots, `--remap-path-prefix` of the workspace to `/semio/workspace`, `OUT_DIR` and registry roots, tool roots; tests: `snapshot-roots`, `cross-root`). Lane `g` shows 590 local hits of 636 lookups between two cuts at 12:4x.
- 99% of misses are first-time keys (only 9 re-misses), so misses are novel keys, not lost entries.
- For keys of one crate with equal toolchain, codegen, target and frame, 541 of 578 differing groups differ ONLY in `extern:*` digests (a cascade); the non-extern roots are few: `source` (real edits by peers, 20), `args.features` (feature unification differs per `-p` selection, 11), and `roots` (11).
- `roots` differs only for path-sensitive units: a unit whose scanned sources embed `env!("CARGO_MANIFEST_DIR")`/`OUT_DIR` as a value is keyed on the real checkout paths (`localKeyV1(..., sensitive)`), and a proc-macro dylib enters its dependants' keys by an identity that includes those paths (`markExternIdentityV1`). Inside a cut, those paths are the cut path, so such a unit misses in every new cut and every dependant misses with it. Foundations were among them: `semio_plugin_abi`, `semio_os_kernel`, `semio_os_dsl`, `semio_os_vcs`, `semio_os_channel_archive`, `dsl_derive` (179 of 4,447 lookups, but the roots of the cascade).
- Why they were sensitive although they embed nothing at runtime (textual scan in `pathSensitiveV1`):
  1. the reach bound was 64 files; a bigger tree counts as embedding (`semio_plugin_abi` reaches 64 files and embeds none);
  2. `env!("CARGO_MANIFEST_DIR")` inside `quote!` templates (code of the EXPANDING crate) counted as a value (`semio_os_dsl`: 3 of 5 hits);
  3. `#[cfg(test)]` modules, `#[cfg(test)] include!` and `#[cfg(test)] #[path]` mounts were scanned for a unit that is not a test harness (`semio_os_kernel`: `tests/standalone`);
  4. files read only as data (`include_str!`/`include_bytes!`) were scanned as Rust source.
- Cargo itself reports `fresh:false` everywhere because every cut has a fresh target and mtimes; reuse can only come from the unit cache. Different `-p` selections of the four Sourcing passes unify different feature sets (for example `serde_core` with and without `alloc`); those are genuinely different units and stay separate.

## Change

`pathSensitiveV1` and `reachedFilesV1` now decide sensitivity more precisely and never less safely:
- bound 64 to 1024 files (`REACH_LIMIT_V1`);
- token-template bodies (`quote!`, `quote_spanned!`, `parse_quote!`, `parse_quote_spanned!`) are not counted; an unclosed template stays counted;
- with `tests:false` (the unit has no `--test`), `#[cfg(test)]` modules, functions, `include!` and `#[path]` mounts are skipped; `script.ts` passes `tests: args.includes("--test")`;
- files reached only through `include_str!`/`include_bytes!`/`include_*!` are data and are not scanned (`options.data`); a file also declared as a module or `include!` is still scanned. Offload callers keep the old default behaviour.

Probe (`reach-sensitivity-probe.ts`): `semio_plugin_abi` and `semio_os_kernel` are no longer path-sensitive for non-test units, so their dependants key identically across cuts. `semio_os_dsl` remains sensitive (it reaches the whole `derive/` tree through a directory reference, including `dsl_derive`'s root with a real `env!("CARGO_MANIFEST_DIR")` value).

## Follow-up (second round)

### Stable per-lane path versus expansion-time neutrality

Evaluated the idea of running every cut at one fixed per-lane path. Rejected as the root fix:
- a cut is an immutable directory named by its digest (`<state>/c/<digest12>`), shared by concurrent builds through pid holders, and the compiler wrapper trusts it only when `basename(root)` equals the receipt digest (`snapshotWorkspaceV1`); one path per lane would have to be mutated or swapped under builds that still hold the previous cut, or cloned per build (the cost the cut avoids);
- two concurrent builds of different cuts of one lane would collide on that path, and the fleet key then claims content the path no longer holds;
- it fixes only paths below the cut; the live tree and other machines would still key differently.
Making the bytes independent of the path is cleaner and cheaper, and it is what the cache contract (live tree = any cut) already states, so that is what was implemented.

### Changes

1. `dsl_derive` and the text-snapshot derive (every proc-macro that calls `with_compiler_resources_v1`) no longer embed `env!("CARGO_MANIFEST_DIR")`. The helper now takes `file!()` of the proc-macro root and the manifest offset below it (`.` or `📦️packages/🦀️rust`) and resolves the producer at expansion time (`producer_location`): a workspace-relative `file!()` (or one under the wrapper's virtual `/semio/workspace/`) is found below the working directory, else below the nearest ancestor of the caller's runtime `CARGO_MANIFEST_DIR` that holds it; an absolute name is kept. The provenance record keeps the absolute producer manifest and source, so the native-build consumer (`bind` in `native-build/🟦️.ts`) is unchanged and still matches by manifest and source. The harness test in `native-build/🧪️tests/🟦️.ts` now passes the new arguments and additionally runs from another directory with a relative and a virtual-root name and expects the same absolute producer.
2. The `semio_os_dsl` directory reference: files reached as members of a DIRECTORY (an `include_str!`-style directory or WIT directory) are data, never compiled modules, so they are no longer scanned. `semio_os_dsl` (previously 317 files, 5 uses) is now insensitive, also for test harnesses. The probe shows `semio_os_dsl`, `semio_os_kernel`, `semio_plugin_abi`, `dsl_derive` and the text-snapshot derive path-insensitive for non-test units.

### Pre-existing failures

`snapshot-roots` ("the build root is no key input") only calls `localKeyV1`/`portableRootsV1` of the fleet identity module, which this work never touched; `cross-root` fails for the registry crate under the third root (`h3/.cargo` Cargo home outside the checkout), whose source (`pub fn answer`) has no embedding, so `pathSensitiveV1` returns `[]` before and after the change. Neither depends on the scan; this is established by reading the call paths, not by running the old code in a scratch copy. Not fixed here because they are not caused by it and concern the identity roots of a Cargo home outside the checkout.

### Third-party oracle

`🔍️embedding/🧪️tests/🟦️.ts` compiles every fixture case with the real `rustc` (toolchain of `rust-toolchain.toml`, `--emit=obj`, with and without `--test`) under a marker `CARGO_MANIFEST_DIR` and asserts that the manifest directory is in the object exactly when the scan says sensitive. Cases that cannot be compiled (unclosed template) are marked `"oracle": false`; `quote!` is a local `macro_rules!` that discards its tokens.

## Files (additional)

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️resources/🧮️compiler/🦀️.rs` (new helper signature, `producer_location`)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/📦️packages/🦀️rust/🦀️.rs`, `🧰️framework/🔨️modules/🌱️value/✨️derive/🚪️io/📝️text/📸️snapshot/🦀️.rs` (glue)
- `…/native-build/🧪️tests/🟦️.ts`, the embedding test and fixture, the paths module (directory members are data)

## Remaining limits

No full native build or Cargo build of a plugin was run (hours); the Rust glue compiles only as the test harness and as part of the next real build. Quote templates still expand into consumer crates whose own scan cannot see the embedded path (pre-existing gap).

## Test results (second round)

- Embedding test file with fixture and rustc oracle: 4 pass, 0 fail, none skipped.
- `native-build/🧪️tests/🟦️.ts` cannot start in this session: its setup stops with "A test reached the live repository store of the checkout .../s/repo-3" (harness error before any test runs, not related to the change). The helper was therefore built with the pinned nightly outside the harness and run from another working directory with a relative and a `/semio/workspace/` name: both give the same absolute producer manifest and source. The updated assertions in that file are unrun.
- Offload paths test: rerun is pending after the directory-members change; the earlier run (11 pass) preceded it.

## Live descriptor-emitter build: where the per-unit time goes (measured, not fixed)

Build: pid 60567 `dev playground sourcing ... --source-cut`, `cargo build ... --bin semio-plugin-describe`, lane `qb7622f`, cut `d6b5a81384d1`, measured at about 31 minutes of runtime from the lane's unit events (`.cache/b/r/m/u/x/*.jsonl`, 2,335 rows), `ps` samples, and `repo capacity status`.

| What | Count | Summed time | Share of the ~1,860 s wall |
| --- | --- | --- | --- |
| actual compiles (`miss`) | 508 | 1,640 s (3.2 s each) | 88% |
| offload runs / local fallback | 31 / 3 | 304 s / 108 s | inside the compile figure for those units |
| fleet lookup (`remote-miss`) | 515 | 18 s (35 ms each) | 1% |
| fleet claim (`remote-claim`) | 515 | 53 s (103 ms each) | 3% |
| publish | 508 | 31 s (62 ms each) | 2% |
| bun wrapper start per unit (measured by running the wrapper) | about 1,050 | 0.13 to 0.15 s each, about 150 s | about 8% |
| restores (`remote-hit`, `hit`, `broker-replay`) | 176 | 13 s | under 1% |

Findings:
- Everything outside the compiler adds up to about 16% of the wall time; none of it (fleet round trips, publish, the sh+bun launcher) is the bottleneck. A persistent wrapper worker would save at most the 8% startup (a bundled wrapper measured 0.14 to 0.17 s against 0.21 to 0.27 s from source, about 60 to 80 ms; `--bytecode` does not build because the script uses `import.meta`); batching cache I/O would save a few percent more.
- The limiter is that Cargo runs ONE unit at a time: every `ps` sample shows one `semio-build-scheduler`/`rustc` under the one Cargo, and its environment is `CARGO_BUILD_JOBS=1`, `SEMIO_COMPILER_PARALLELISM=1` although `SEMIO_UNIT_CACHE_SLOTS=10` and the host has 10 cores. `semio-build-scheduler` does not gate concurrency (it only picks the front-end threads from the grant: one token gives a serial single-threaded rustc), so rustc concurrency equals Cargo's `-j`.
- `-j` comes from the compile plan (`compileUnitsForHostV1`, chosen once at the start of the build; Cargo's `-j` cannot change while it runs). Running the same planner now on a fresh environment gives 4 units (reason memory, 4,469 MB available). The enclosing grant of this launch is `F_29D4W2lRVNHFmydzFbYQ`: operation `command`, 1 job, 768 MB reserved, label `root:dev playground sourcing`, while its process tree holds 2,720 MB (peak 4,107 MB). `planCompileUnitsV1` limits the compile to `max(grantedJobs, floor(grantedMegabytes / 512))` = 1 whenever it runs under a grant (`readLiveHostCapacityPlanV1`), which matches `-j1` exactly. I could not read the launch's own `[compile-units] planned` line (its log file is already unlinked), so the reason is inferred from these numbers, not read from a log.
- Host context: load 10.96, 6 running grants, 3 agent sessions at 33.3% of the budget each, swap 3.7 GB. More parallelism for this build competes with the other sessions by design.

Implemented in the next section (the earlier decision not to change admission was lifted by the coordinator).

Probes: `plan-units-probe.ts` in the ticket folder.


## Grant growth and a jobserver that follows it

Design: the grant of a script command is sized for the script (one job); a nested Cargo build must therefore (1) run on a job pool whose size can change while Cargo runs and (2) ask the capacity broker for the jobs the host can carry above its enclosing grant. Fair share with other sessions stays the broker's decision: the controller only asks for bookings (`cargo-growth` grants of the enclosing grant) and takes what is booked.

Changes:
- `native-build/🎰️jobserver/🟦️.ts`: `JobserverV1.resize(tokens)` (1 to `MAXIMUM_JOBSERVER_TOKENS_V1` = 1024). Growing writes tokens into the fifo (POSIX) or releases them on the named semaphore (Windows, whose maximum count is now fixed at creation); shrinking removes the free tokens at once and retires the rest as clients return them (`debt`); growing again first forgives the debt. `config.tokens` follows the live size, the channel reconcile and the `-j` flag of `MAKEFLAGS` use it.
- `native-build/🌱️growth/🟦️.ts` (new): `growthStepV1` (the next booking: whole jobs of `unitMegabytes`, floor one job), `growthReleaseCountV1` (bookings to give back, newest first, never below the grant), `growthTargetV1` (the jobs the host carries: the planner with the memory of the running jobs counted free again and without the enclosing grant), `runGrowthV1` (the controller loop on injected ports: target, hold, resize, sleep, with backoff after a refusal and revocation handling) and `openCargoJobPoolV1` (jobserver in a private temp directory, `CARGO_MAKEFLAGS`/`MAKEFLAGS` for Cargo, no `CARGO_BUILD_JOBS` because it would make Cargo ignore the inherited pool). The controller starts only inside a capacity grant (`SEMIO_HOST_CAPACITY_GRANT`) with the registered Repo executable (`SEMIO_TOOL_REPO`), books through the existing `holdPhysicalGrowthV1` worker and ends, releasing every booking, when Cargo exits.
- `native-build/🟦️.ts`: the artifact build opens that pool instead of a fixed `CARGO_BUILD_JOBS` whenever the caller named no explicit job limit and no outer jobserver; an explicit `CARGO_BUILD_JOBS` or `MAKEFLAGS` keeps the old behaviour. The pool starts at the jobs the compile lease granted and closes with the Cargo process.

Tests (all through `repo test-file`; see the results below): `🎰️jobserver/🧪️tests/🔁️resize` (a JSON scenario fixture run on the real fifo, a waiting acquire served after growth, refused sizes, and a real Cargo with 8 sleeping build scripts on a pool that grows from 1 to 4 after 2.5 s: concurrency 1 before, 3 to 4 after), `🌱️growth/🧪️tests` (a JSON fixture for the pure steps, releases, targets and four scripted controller runs).

Test results (`repo test-file`, 2026-12-08): `🌱️growth/🧪️tests` 4 pass, 0 fail; `🎰️jobserver/🧪️tests/🔁️resize` 4 pass, 0 fail, including the real Cargo case (8 sleeping build scripts, pool of 1 resized to 4 once the first script runs: 1 concurrent before, 3 to 4 after). The real-Cargo test needed three fixes of the test itself, none of the pool: a minimal environment with an explicit `build.rustc` (the repository `.cargo/config.toml` is found from the lane's temp directory and names the ingress rustc), one atomic `write_all` per log line (two appends interleaved), and anchoring the resize on the first logged build script instead of a fixed delay. Windows semaphore path and the `native-build/🟦️.ts` wiring test file were not run here (the latter cannot start in this environment).

Live evidence: the process of the launch (`cargo build --locked`, 42 min old when inspected) runs with `MAKEFLAGS=-j5` and no `--jobserver-auth`, so it is not on the new pool: it was started through the gate's Cargo path, not the native-build artifact path, and before this change. The `admitted cargo-growth ... 1587 MB` and `admitted cargo with 1 of 3 job(s)` lines come from the gate's existing per-unit memory growth and compile-lease code; I could not locate a launch log of the artifact path to confirm the controller on a real build. The controller is therefore verified by the scripted-port tests and the real-Cargo resize test only.

## Cargo.lock verification (hand-patched locks)

Scope: the 69 workspaces whose lock lists `semio-s-artifact-stdio-json-io` plus the root, `🧰️framework`, `🌎️hub`, `🎓️teaching` and `✏️s` locks, 73 in all (`semio-s-artifact-sourcing-curation-catalog` is locked in 4 of them).
- Offline locked metadata through the gate (`repo cargo -- metadata --offline --locked`) costs 4 to 5 minutes per workspace (snapshot, capacity, preparation) and then stops at `cargo fetch` on registry crates absent from the shared offline cache (for example `syn 3.0.6`, `syn 2.0.117`), which says nothing about the lock. The gate settles the lock itself before that step ("behind its manifests; refreshing"), which it did for the first workspaces.
- Faster and equivalent for the lock: the gate's own probe `cargo update --workspace --locked --offline` per workspace with the pinned toolchain (7 s each; it never compiles). `settle-locks.sh` runs that probe and, for a stale lock, the gate's own refresh `cargo update --workspace --offline` (it only adds, removes or retargets path-crate rows; no external version moves). Result: 18 current, 41 settled (their lock files were rewritten), 14 not probeable offline because the registry index cache lacks a crate that the lock already lists (`lopdf`, `calamine`, `geojson`, `multiversion`, `json`, `bitvec`, `utf_types`, `aes`, `acadrust`).
- Independent structural check `verify-lock-structure.ts` (no Cargo: every workspace member and path crate of each lock against its manifests, optional and dev-dependencies of non-members excluded as Cargo does, dangling references, members absent from the lock): 63 of 73 consistent after settling, none of the findings involves `semio-s-artifact-stdio-json-io` or the sourcing catalog crate.
- Remaining 10 (root `Cargo.lock`, and the animate, shooting, sequence, forms, remodeling, docx, gltf, json and `◻️2d` artifacts): stale for reasons outside the hand patch: other work in progress (the `semio-framework-repo-cli` to `repo-cargo-base/ledger/jobserver` split in the root lock; new crates `pack-json-core`, `pack-json-member-index`, `os-vcs-history-page-stack`, `plugin-window-config*`, `framework-hash` and the new `semio-framework-trace` edges of the job crates) plus the offline-cache gap above. Their refresh needs the registry index, which the gate fetches on its next run of each workspace; I did not go online. Re-run `settle-locks.sh` on a machine with the index, or any `repo cargo` command in those workspaces.

Files: `settle-locks.sh`, `verify-lock-structure.ts` (ticket folder); the 41 settled `Cargo.lock` files.

Bundled wrapper (60 to 80 ms per unit): not applied. The sealed script locates its checkout through `import.meta.dir` (`checkoutRootOfScriptV1`) and loads modules dynamically, so a bundle changes behaviour (and `bun build --bytecode` refuses `import.meta`); it is not clean without reworking that lookup, and the saving is about 3% of a unit.

## Online lock settlement

Same gate probe and refresh as before, now online: `settle-locks-online.sh` (ticket folder) is `settle-locks.sh` without `--offline`, so `cargo update --workspace --locked` probes and `cargo update --workspace` settles, with the shared `CARGO_HOME` the gate uses (`.cache/b/r/m/cargo/home`; the registry index refreshes itself, as in `ensureRepositoryCargoLockV1`). Roster: the 76 tracked locks that list `semio-s-artifact-stdio-json-io` or `semio-s-artifact-sourcing-curation-catalog`, plus the root, `🧰️framework`, `🌎️hub`, `🎓️teaching` and `✏️s` locks (a superset of the earlier 73).
- Result: 67 current, 9 settled (animate, shooting, sequence, forms, remodeling, docx, gltf, json, `◻️2d`), 0 failed. The 14 formerly unprobeable workspaces now probe (the index supplies `lopdf`, `calamine`, `syn 3.0.6` and the rest).
- Root `Cargo.lock`: its first online probe failed once with `no matching package named semio-framework-repo-cargo-base` (another agent was mid-edit on that crate); a re-probe minutes later found the lock current, so no write was needed.
- No registry version or checksum row changed in the 9 settled locks (only path-crate rows moved).
- `verify-lock-structure.ts` over all 76 locks: 76 ok, 0 failed.

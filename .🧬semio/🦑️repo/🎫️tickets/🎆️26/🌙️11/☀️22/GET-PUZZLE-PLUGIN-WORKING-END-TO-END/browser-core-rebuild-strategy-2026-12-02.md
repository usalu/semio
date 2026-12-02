# Browser Core Rebuild Strategy

The December 2 browser-core retry reached its 4,900 MB admission but the nested Cargo process received SIGTERM before producing Cargo output (`codex-browser-core-dec02.log`). This does not identify a compiler unit or demonstrate a source error. An older `codex-browser-wasm-current.log` completed the prototype core compile in 205m25s and then its separate wasm-bindgen process was killed. The registered bindgen retry also received SIGTERM separately. These are different phases and neither is evidence of a current core.

The retained `🗑️generated/current-wasm` has 2,618 Cargo fingerprint JSON records; its completed target core is 170,108,161 bytes and dated December 1, before the current Job changes. The 145,977,227-byte debug-stripped core and 138,166,138-byte dead-element-reduced core are likewise old. They are useful for binding experiments, not current-source evidence. The completed build used `CARGO_INCREMENTAL=0`, one Cargo job, the same pinned nightly and retained build/target directories, `prototype` opt-level 1, debug 0, 256 codegen units, no LTO, the existing selective package overrides, hashed symbols, and selective no-parallel backend flags. Altering global profile or target flags would invalidate more of this cached graph.

A distinct bounded next compile is a **core-only** incremental fingerprint reuse using that same graph and exact profile, with binding deliberately deferred. From the repository root, after current heavy owners finish, run:

```bash
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END"
TOOLCHAIN="$PWD/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin"
OWNER="$PWD/🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/📦️packages/🦀️rust"
export XDG_CACHE_HOME=/tmp/semio-puzzle-cache SEMIO_LANGUAGE=en CARGO_INCREMENTAL=0
export CARGO_HOME="$PWD/.cache/b/r/m/cargo/home" RUSTC="$TOOLCHAIN/rustc" RUSTC_WRAPPER="$T/lweb-browser-rustc.sh"
export CARGO_BUILD_BUILD_DIR="$T/🗑️generated/current-wasm/b" CARGO_TARGET_DIR="$T/🗑️generated/current-wasm/t"
export ZIG_GLOBAL_CACHE_DIR="$T/🗑️generated/zig" ZIG_LOCAL_CACHE_DIR="$T/🗑️generated/zig-local" PATH="$TOOLCHAIN:$PATH"
cd "$OWNER"
repo capacity run --memory=4900 -- "$TOOLCHAIN/cargo" build --offline --locked --profile prototype --target wasm32-unknown-unknown --jobs 1 -Z profile-rustflags --config "$T/🗑️generated/p4-profile-selectors.txt" --config 'profile.prototype.package."semio-plugin-actor-input-decoder".rustflags=["-Zno-parallel-backend"]' --config 'profile.prototype.package."semio-plugin-actor-input-wire".rustflags=["-Zno-parallel-backend"]' --config 'profile.prototype.package."semio-hub-puzzle".rustflags=["-Zno-parallel-backend"]' --config 'profile.prototype.package."semio-s-artifact-puzzle-3d-model".rustflags=["-Zno-parallel-backend"]' --config 'target.wasm32-unknown-unknown.rustflags=["-Csymbol-mangling-version=hashed","-Zunstable-options"]'
```

The selector file parses as TOML and has the same settings previously supplied one by one. This proposal is untested: Cargo freshness, pressure at its final link, and managed producer equivalence must be checked from the actual run. Capture the full Cargo log, the source hashes before and after the build, and the resulting core hash; report only a completed Cargo exit as a fresh compile. Then run the separately pinned registered binding producer with its real flags; prior CLI SIGTERM remains an independent open issue. No new build was started in this audit.

## Current Attempt

The core-only wrapper's dry run resolved 20 targeted source and configuration paths. A concurrent attempt obtained a 4,900 MB admission and printed the source count. Rustup's pinned Cargo received SIGTERM before emitting a compiler diagnostic while the separate WASIp2 build continued. The previous warm target was populated with the matching Repo-managed toolchain under the repository cache. The wrapper now chooses that same managed toolchain when it is present with the browser target. The successful staged binding and Vite probes use the older stable browser core. [Binding and delivery](browser-delivery-dec02.md)

The exact warmed browser configuration and a reduced dual-target planning probe both ended in SIGTERM before Cargo diagnostics. The dual probe did not enter code generation and returned the same signal for `wasm32-unknown-unknown` and `wasm32-wasip2` when using `cargo build --unit-graph`. Pinned version, offline locked no-deps metadata and the browser target sysroot query passed. The focused browser retry is therefore set to select the component library explicitly with `cargo rustc --lib`, following the separate WASIp2 command that is actively compiling. The cause of the planning SIGTERM remains unproven.

## Shared Source Witness

The browser and WASIp2 fallback runners now use a single source witness across authored Puzzle, Store, Value, Job and plugin ownership inputs, including Rust packages and applicable WIT. The dry plans passed with 3,781 browser inputs and 3,780 WASIp2 inputs. The build already in progress keeps its original 12-path witness. Its artifact and any actor results will be reported with that scope until the warmed build repeats with the expanded witness.

A registered browser dry-run through the explicit Semio executor independently failed at the same default start lock under `/run/user/1000/semio-repo/1000` with EROFS. The command could not publish an actual target plan.

The planning-only nested Repo-Python wrapper also received SIGTERM before Cargo diagnostics at a 1,200 MB admission while WASIp2 was in progress. A separate restricted signal trace failed during ptrace startup and did not execute Cargo. [Local plan route audit](repo-local-plan-route-dec02.md)

The [browser-core verifier](verify-current-browser-core.py) consumes the fresh core receipt, checks the current input hashes and core digest, then runs the staged pinned binding, Node WASM smoke, production Vite story bundling and the four Board factories. Its argument parser and Python syntax passed. The integrated run still needs a fresh Cargo receipt.

## Browser Cargo Plan From the Authored Profile

The retained profile had 88 selectors. The repository browser profile generator now emits 121. The 33 additions include Job and Value, actor polling, 2D computation and BIM package settings. The browser runner now consumes the authored selector output directly and witnesses its profile source, workspace manifest and lock. Its exact locked Cargo planning invocation succeeded after this change with 1,559 units and one library root, `semio_hub_puzzle_component` for `wasm32-unknown-unknown`. Receipt `codex-browser-unit-graph-current-profile-dec02.log`. This is a planning verdict. A separate admitted warm compile now uses those same settings and the verified staged binder after a fresh receipt.

Two compile attempts used the authored browser profile. Both pinned Cargo processes received SIGTERM before the first compiler unit while the independent WASIp2 lane was running. The second explicitly disabled the Rust compiler wrapper and moved its Puzzle root one-thread option into normal package configuration. The three original browser Cargo locks were available after the attempt. The planning receipt remained successful. The signal has not been attributed to an application source error.

The browser checker now accepts an explicit managed Cargo route under the same admitted memory, authored Cargo profile and warmed cache. This invocation reached Cargo’s actual fingerprint creation for `semio-plugin-window-config-registry` and reported filesystem ENOSPC. The earlier direct-run SIGTERM moved out of this observed path. Receipt `codex-browser-core-managed-cargo-dec02.attempt-1.log`. The next managed attempt waits on the same local filesystem as the WASIp2 build.

After verified archival of dormant native fingerprints recovered inodes, the managed Cargo route advanced into actual browser-target Rust units. This replaces the earlier planning-only browser verdict. The core link and fresh binding receipt are still in flight.

The active Repo-managed Cargo build progressed past the corrected 2D text-inverse library and through the 5D mutation packages. It has continued through the stdio member libraries with no Rust errors in this attempt. A separate current WASIp2 rustc probe reproduced the editor-kit typecheck, and a narrow probe compiled the exact 2D import producer method against the real command and bridge types.

During this browser compile the live durable-group tree acquired a test file change and a change to the unconditionally included map-assembly open and recovery source. The build-input check must evaluate the linked artifact against the full captured source inventory. If Cargo finishes and the source receipt rejects that epoch, its raw Wasm can be inspected with the browser verifier's linked-artifact mode using an immutable ticket-local copy. The fresh source warm build still has to produce its own digest receipt. [Verifier identity audit](current-verifier-identity-audit-dec02.md)

The managed Cargo run completed the browser prototype link after 169m 52s and 1,056 compilation starts. The source check reported live input drift after the successful Cargo result, before issuing a current-source receipt. The 165,115,763-byte linked Wasm copies exactly to `codex-browser-linked-first-dec02.wasm` with SHA-256 `0b00523ad8ce5e38cd5d4a47cdc569fd2cf3297816f110eef700ea375b951f69`. The functional packaging checks read that separate copy while the warm Cargo attempt captures 3,890 live inputs.

The preserved linked artifact passed binding generation, Ajv validation and the 180-node/179-edge Nakagin Board interaction, 3D and 5D fixture decode, production Vite builds for all three Puzzle stories and the Board, and four distinct Board sessions with one Wasm load and seven runtime assets in Node. The first warm source run ended before Cargo output. When the host memory guard returned to calm, a second warm browser run and a warm WASIp2 run both began actual Rust compilation.

The active storage-recovered runs captured 3,890 files. Five shared Store Rust sources then changed in the live tree. The changed engine and durable-group sources inspected had mtimes at 10:34 and 10:35 UTC. Their target-specific completed Cargo units started at 10:38 and 10:40 UTC in the browser lane and 10:39 and 10:40 UTC in the WASIp2 lane. Both runs advanced past those units. The pre/post witness still requires a warm recheck if that source inventory difference persists. The observed compiler timestamps make an immediate restart unnecessary. Existing witnessed receipts were not changed.

The second managed browser link reached Cargo success after 914 compilation starts in 165m 45s. Its updated core has 165,129,682 bytes and SHA-256 `8f0ff3979d8a8dd01859f688fb7f32205d4f93bcee3c6bd56acb921999234681`. The current-source witness again reported drift. Both that check and the independent source audit confirm subsequent shared Store and Value changes beyond the initial five. The immutable second core at `codex-browser-linked-calm-dec02.wasm` passed generated bindings, the real 2D board selection, 3D and 5D fixture decode, the Board and three Storybook Vite builds, and four Board sessions with the seven runtime assets. Receipt `codex-browser-linked-calm-functional-dec02.log`.

## Compiler archive restoration limits

An inventory read of both verified browser recovery archives found 5,206 host members and 45,755 target members. Neither original build subtree is present. The longest absolute destination path would be 279 characters for the host archive and 349 for the target archive. At the original destination, 477 host and 17,197 target members exceed 256 characters. The target's affected files account for 8,559,889,621 bytes in 980 build families. An unrestricted extract would formerly have restored the entire warm cache. A length-filtered per-file extract would restore incomplete Cargo units. The archives remain intact, and no extraction was attempted. Any selective restore must admit complete family inventories under the existing Cargo locks and leave the omitted units for Cargo to recreate.

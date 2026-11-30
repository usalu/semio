ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H338/stage (gate check pending (train); 15 base files, 4 new; bases = live, 0 stale at 02:25)

# Result H338 (F4): content-only unit-cache keys
Deutsch: Ergebnis H338 (F4): Schlüssel des Einheiten-Caches nur aus Inhalt.

## Why 618 compiled, 92 restored (measured)
Script: T/🧰️scripts/H338/key-anatomy.py (reads this machine's lookups, read only). Cross-host: `repo fleet status --json --section=fleet` (sections.fleet.keys, 5 origins, 150 units seen by 2+ origins).
- Root, overlay dir, machine name, mtime, CARGO_TARGET_DIR are NOT causes (already tokenised; H161/H168 hold).
- Cross-host (5 origins, 49 of 150 units differ, 46 with the same source): cargo 44, extern cascade 43, env:SDKROOT 35, toolchain 27, roots 27, args.remap 27, source only 3.
- This machine (3593 lookups, 1973 compile misses): 1148 (58 %) have a twin of ANOTHER FRAME with the same crate, source digest, toolchain and profile. Two frames exist: the crate as member of the root workspace (rustc runs in the workspace root, remap root=.) and as path dependency of a standalone (plugin) workspace (rustc runs in the package dir). Components that differ: args.source, args.remap, CARGO_MANIFEST_DIR token, recorded name, roots, Cargo's extra-filename (-C metadata was already canonical) and, as cascade, every extern of the dependants.
- Verified with real rustc (nightly-2026-07-20): output bytes differ between the frames (the crate hash hashes the remapped working directory: "." vs "pkg") and with every Cargo extra-filename (recorded in the rmeta); same frame in other roots is byte-identical.
- env:SDKROOT: keyed for every unit on macOS though only a unit the linker writes depends on the SDK; machines with other SDKs (Xcode vs CLT) split 35 of 49 differing units.
- toolchain/roots/args.remap (27 units, 3 origins): older launcher/tree revision on those workers (toolchain digest = hash of rust-toolchain.toml); legitimate, fixed by landing/restarting, not a key defect.

## Fix (all in unit-cache, schema first)
1. Frame: `workspaceFrameV1` (🧭️remap): a unit Cargo compiles in its package dir inside the workspace is compiled in the workspace root (source named by its path below the root, relative path options absolute, Cargo's cwd remap moved to the root). rustc is spawned there (new run option directory).
2. Canonical file-name suffix: -C extra-filename = "-" + canonical metadata (slot identity) next to the already canonical -C metadata; Cargo's identity leaves the key (unitKeyV1, parts, components, Python oracles). After a compile and a restore every output (sidecars included) is hard-linked under Cargo's name (`linkCargoNamesV1`), the .d rewritten for Cargo's directory (`cargoDepInfoV1`); the rmeta is linked before the pipelining announcement reaches Cargo (stderr is forwarded per line after the hook).
3. SDKROOT only in the key of a linked unit (schema key.linkerEnvironmentNames / linkerCrateTypes, `linkedUnitV1`).
4. Determinism contract 2 -> 3 (rules cargo-identity-canonical, workspace-frame): key-space reset, every Rust unit key changes once (one compile wave, no migration).
Expected: up to the 58 % cross-frame twins plus their dependants, the SDK splits and Cargo-hash splits across hosts become hits (upper bound; cascades make the real share larger than the first level).

## Proof (local, coordinator, nice 10, real rustc; mirror of 📚️library with live node_modules; NOT worker gates)
- New real-rustc test 🧪️tests/🖼️frame: member in checkout A and package-dir dependency in checkout B (other Cargo metadata, other cache) give one key and byte-identical outputs; one cache: second is local-hit, own files under Cargo's names, .d spelled for its cwd, rmeta linked before the announcement; two SDKs: library is a hit. FAILS on live (keys differ, no hit), passes on stage.
- 🆔️metadata test (red on live: 2 workspaces with other Cargo identity must be one key): green on stage (4/4).
- Fixture + Python oracle: 🧭️remap/🧪️tests/🖼️frame (frames, dep-info), SDK vector in the key oracle, parts/components oracles without cargo: green.
- Whole unit-cache test tree (124 files) on live vs stage: 4 stage-caused reds (rooted, session count rlibs, churn expected a cargo component, cutoff looked up id a-a), all four tests updated and green; 30 files red identically on live and stage (pre-existing, e.g. jobserver, windows, scratch, gc, cross-root registry kind); 0 new regressions. rooted and session build with real Cargo through the wrapper and pass.
- tsc strict on the changed files: 0 errors in them (2 pre-existing errors in warden and ceiling files).
- Not run: worker gates, landing check, offload round trip (remote worker returning canonical names is exercised only through local code paths), Windows (hard link falls back to copy, untested).

## Prebuilt components / server binaries by source hash
Not staged. bin, cdylib and proc-macro units are already cached by the same key (cacheableCrateTypes), so a launcher restores a server binary or wasm component unit whenever its dependency chain hits; the key fixes above are what makes that chain hit across frames, SDKs and machines. The post-cargo component step (jco/composition) has no cache and no measurement here. Lever for later: hostIndependent only covers lib/rlib wasm units; wasm cdylib components are still bound to the linking machine's OS (platform.linker/os) though wasm-component-ld output should not depend on it (unproven).

## Open items
- Registry kind of cross-root test is red on live and stage (toolchain stub has no commit-hash, so the rustup path leaks into the rlib); unrelated.
- Worker-side lookup logs are still not centrally readable; fleet keys comparison (150 units) is the only cross-host view. Publish per-origin lookup summaries.
- Land order: any time; touches script.ts (check H253/H267 etc. stages on the same file via --rebase).

## Rev 2 (02:4x): content-keyed cache for the post-cargo component step
Finding: it already exists, no stage-component staged (nothing to add that I can prove).
- The step: wasm component -> strip debug -> native transpile (jco-identical, tool crate 🌐️browser-bundle/🏗️materialization/🦀️native-transpile) + jco rewrites -> wasm-opt of each core -> descriptor probe/describe -> assemble. Orchestration: 🏗️materialization/🚀️commands/🟦️.ts, driver 🏗️build/🧩️driver-stages.
- Each of transpile, optimize, probe, describe is a `StageCacheV1` request keyed by content (stripped component digest, tool identity, import maps, module name; no path) and the driver wraps the cache with `stageFleetDecoratorV1` (library ⚡️caching/☁️stage-fleet): fleet key = namespace + platform + stage key digest, single-flight claim, slot supersession, upload by every machine that computed.
- Test, live tree, run now: ☁️stage-fleet/🧪️tests 13/13 green, including "two machines at different paths: the first computes and shares, the second computes nothing and gets the same bytes" and the racing/dead-holder cases. 🪞️two-checkout (materialization tests) covers the component build from two checkouts.
- Server binaries and wasm cdylib components are link units of the cargo unit cache (key fixed by the main stage).
- Time of the step on one plugin: NOT measured. No component and no semio-native-transpile binary exist on this machine (nothing published under .cache/b/p/m/browser) and building one is a heavy cargo build (load 23-30 > 22 rule). Only measured: building the transpile tool itself, 42 units compiled, 575 s of unit compile (components/runs/*/l/job-native-transpile.log). Stage timings are not recorded anywhere centrally; recommend a `served`/`computed` seconds row per stage in the fleet event.
- One real gap (not staged, needs a design decision): the key's tool identity is the digest of the BINARY (`native` in transpileStageRequestV1). Two hosts whose semio-native-transpile differs byte-wise (a link unit that was not restored from the fleet) never share a transpile entry. Keying by the tool's source identity is unsafe today because `nativeTranspileRequiresBuildV1` keeps a published binary whatever the source is (a stale binary would be keyed as the new source). Fix needs a receipt on the publication that names the source digest and a rebuild when it differs; with the unit-cache stage landed, the bin unit restored from the fleet gives equal binaries on equal platforms, which closes most of it.

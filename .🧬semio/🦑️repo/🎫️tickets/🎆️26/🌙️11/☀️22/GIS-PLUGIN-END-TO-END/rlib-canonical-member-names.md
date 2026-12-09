# Rlib canonical member names: the premise does not hold

Status: no code changed. The member-name theory is refuted by the failing log and by experiment, so the renaming fix would not cure the Hub link failure.

## Evidence against the theory

1. `🗑️generated/supervisor-1796572169496-65852-hub.log` line 24962 holds the linker error. Parsing the 1,288 "could not parse bitcode object file" entries: 1,276 are members whose hash equals their rlib's own hash (`libserde_core-c109a5875a378a3c.rlib(serde_core-c109a5875a378a3c...)`, `futures_io`, `semio_framework_value_retirement`, ...). Only 12 are aliased (Cargo hash differs from canonical hash). Correctly named members fail the same way, so the names are not the cause.
2. The link line passes whole rlibs (`.../out/libsemio_hub_routes-3419d342b63a9af3.rlib`) to `cc`. rustc did not consume the Rust objects through its own LTO for these crates.
3. Tiny experiment, `🗑️generated/rlib-names` (crates `a.rs`, `b.rs`, binaries `m.rs`, `m2.rs`; same rustc nightly 1.99.0, 9f36de775):
   - rlib built with `-C extra-filename=-f5b07579e68cf5ee -C linker-plugin-lto -C embed-bitcode=yes`, moved to `libalib-3419d342b63a9af3.rlib`, bin with `-C lto=thin` or `fat`: rustc skips or consumes the objects by itself and links fine, aliased or not (o2, o3, o4). The rlib never reaches `ld`.
   - Same with `#![no_builtins]` (o5): rustc passes the whole rlib to `ld`. Verified with `-Wl,-t`: ld loads `alib-f5b07579e68cf5ee...rcgu.o`. After rewriting the member to `alib-3419d342b63a9af3...` (o6) ld loads it identically. The member name changes nothing.
   - Bin with `-C lto=thin -C linker-plugin-lto` fails earlier with `ld: unknown options: -plugin-opt=O3` (a different error, not the Hub one).
   So no experiment shows a failing-then-passing pair from member names alone.

## Real cause (hypothesis, not yet proven)

Apple `ld` loads bitcode through libLTO 21.0.0, while the nightly writes LLVM 22.1.8 bitcode (attribute kind 105). Every rlib whose objects are bitcode and which rustc hands whole to `ld` fails. For all deps to reach `ld` as bitcode, `os-hub` must be linked without rustc-side LTO consuming them (for example the bin got no effective `-C lto`, or deps were built bitcode-only via `-C linker-plugin-lto`). Next step: capture the exact rustc argv of the `os-hub` link (wrapper log or `RUSTC_LOG`/`--print link-args` under the profile) and check whether the `lto` option reaches it. `📐️canon/🟦️.ts` `canonicalLtoArgumentsV1` (lines 43-54) only touches rlib-only units, so it is not suspected for the bin, but its effect on the deps' flags should be checked.

## Files

- Read only: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧭️remap/🟦️.ts` (`linkCargoNamesV1`), `📐️canon/🟦️.ts`.
- Experiment files: `🗑️generated/rlib-names/` (delete when the ticket is done).

## Follow-up: where the bin loses LTO (open)

- Cargo is not the culprit. `cargo build --release --bin os-hub --unit-graph` through `repo cargo --store=shared --configuration=release` (`🗑️generated/hub-unit-graph.out`, 2,228 units) gives the root bin `lto=thin`, `opt-level=3`, `codegen-units=8`; the 1,770 library units are `lto=thin` too. A tiny Cargo workspace (`🗑️generated/cg`) with the same selectors shows Cargo's argv: deps `-C linker-plugin-lto`, bin `-C lto=thin`; rustc then consumes the deps and never hands the rlibs to `ld` (also with `-Z embed-metadata=no`, `-Z threads=0`). So Cargo and rustc behave as the coordinator expects.
- The failed lane's `os-hub` output dir held only the bin's own 8 codegen-unit objects plus the allocator shim (the link line says "9 object files omitted"). A thin-LTO link adds one `.rcgu.o.rcgu.o` per dependency crate (seen in the tiny experiment). So rustc ran no LTO for `os_hub`: the bin did not reach rustc with an effective `-C lto=thin`, or it reached it with `-C linker-plugin-lto`.
- Not found in the sources read: no code in `🔏️key`, `📐️canon`, `🧭️remap` (`workspaceFrameV1` only rewrites path options), `🚪️launch` or the admission scheduler edits `-C lto` of a bin. `canonicalLtoArgumentsV1` only touches rlib-only units. `projectCargoRlibProfileV1` (native-build `🕸️units/📐️profile`) emits `-Clinker-plugin-lto` for every `thin`/`fat` rlib unit it projects, without knowing whether the final bin is LTO-linked; it is a candidate if the Hub build used the direct-rlib adapter for dependencies (not confirmed; Cargo emitted the deps in the failing log).
- Not proven: the exact argv the wrapper passed to rustc for `os_hub`. The lane `q8abce3` was removed meanwhile, and re-running through the managed wrapper failed twice with `ENOENT .../🪓️termination/🎟️admitted/🦀️.rs` (another agent's in-flight edit). Next step once the tree is stable: run `🗑️generated/cg` through `repo cargo -- build --release -v` while sampling `ps` for the `rustc --crate-name app` argv, and compare with the tiny plain-Cargo run above.

## Resolution: the Hub release lto=off hack (found by the coordinator, fixed)

Root cause: `🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts` released the Hub with `-- -C lto=off` appended to the final crate only (and `command:"rustc"`). Cargo still planned `profile.release.lto="thin"`, so every dependency was compiled bitcode-only (`-C linker-plugin-lto`); the final link without LTO then handed LLVM 22 bitcode to Apple `ld` (libLTO 21). Member names were never involved.

Fix, schema-first through the profile policy:
- `🎚️mode/🦀️profile/🧬️schema/🔣️.json`: new protocol list `nativeReleaseLtoOffOwners: ["🌎️hub/Cargo.toml"]`.
- `🎚️mode/🦀️profile/🟦️.ts` (`planCargoProfilePolicyV1`): for a native release `artifact` plan of a repository workspace whose owner is listed, the target setting is `lto:"off"`, so the rendered profile says `profile.release.lto="off"` and the effective-profile verification expects it. Other native release workspaces keep `thin`; `codegen-units=8` for `semio-hub` is unchanged.
- `🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts`: the `-- -C lto=off` tail and the `command:"rustc"` special case are removed; the release build is the plain `--bin os-hub` build.
- Tests: `🎚️mode/🦀️profile/🧪️tests/🟦️.ts` (two Hub tests now expect `lto="off"`; the root owner row keeps `thin`), new `🧪️tests/🔗️hub-lto-link/🟦️.ts` (rendered Hub selectors build a tiny dependency plus bin workspace with real Cargo: no `-C linker-plugin-lto` on the dependency, the binary links and prints 42; another owner keeps `thin`), `🌎️hub/🚀️local-bootstrap/🎛️host/🧪️tests/snapshot-host.test.ts` (expects plain args and no `command`).

Results: profile test file 22 pass; `🔗️hub-lto-link` 2 pass; `snapshot-host.test.ts` 1 pass when run on the live tree with `repo tools exec --light bun -- test`. Through `repo test-file` it still ran against the stale replica `/Users/ueli/.l/3f08/s/repo-2` (old `lto=off` text), so it fails there until that replica syncs. `⚙️arguments` and `🦀️profile-precedence` fail in this environment with "reached the live repository store" before and independent of this change. Promoted with `SEMIO_REPO_SEAL=promote repo capacity status`. Not verified: a full signed Hub release build (too large for this Mac).

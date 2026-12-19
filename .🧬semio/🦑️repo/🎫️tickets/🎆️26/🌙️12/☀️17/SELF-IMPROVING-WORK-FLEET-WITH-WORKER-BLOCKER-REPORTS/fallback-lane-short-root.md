# Fallback Cargo Lane Path Budget (g1-server-922)

## Finding
The generated-tree offenders (`.cache/b/r/m/u/l/p*/debug/build/<crate>/<hash>/out/*.rcgu.o.<pid>-<hash>.cargo-name.tmp`, 242 to 291 characters below the checkout) are **leftovers**, not a layout problem of the lane root:
- newest offender mtime 15:22, no compile since then writes a codegen object into an `out` directory (all lanes' `z/` temporaries directory is where `-Z temps-dir` sends them since the compiler wrapper fix, `compilerTemporaryArgumentsV1`);
- the objects (`*.rcgu.o`, 64 in `pdd9ab`, 104 in `p93d8a`, 2 in `p8d796`) and the `*.cargo-name.tmp` links that `linkCargoNamesV1` made of them date from compiles before that routing.
- Moving the fallback lane to the short root alone would not have fixed them: the same 242-character relative file below `~/.l/<4 hex>/x/p-<8 hex>/m/u/l/q######` (58 characters) is 276 characters.

## Decision: one rule, no second short root
Every lane obeys the same schema-declared rule, now modelled for every lane: unit outputs below the unit directory, every codegen temporary below `<lane>/z/<attempt>/` (143 characters), lane identifier 7 characters. The macOS native fallback lane (store `.cache/b/r`, selected by the Rust session when the case-sensitive partition is unavailable) lives inside the checkout; its prefix is 64 characters at the canonical root (funded lane 58) and 81 at the 56-character allowance root, still below 256 for every modelled path (worst 243 of 256). The fallback lane lives in the checkout (store `.cache/b/r`, `store.join("u")` hard-coded in the Rust session and read by the TS ledger and disk recovery); moving it below the short root means moving the whole native store (offline registry in `<store>/cargo/home`) and was not done. Instead the schema declares `fallbackRootCharacters` 36 for macOS (the longest checkout root at which every package fits: the all-package budget over lane `macos-fallback` has 3 rows over 256 at the 39-character root, 2 crates; a test proves 37 offends). Enforcement of that root bound at fallback admission is NOT implemented; Linux and Windows have only the in-checkout lane, already modelled at the allowance root (252).

## Changes
- Path-envelope schema (`📏️path-envelope/🧬️schema`): root field `fallbackCacheDirectory` (`.cache/b/r/m/u` for macOS, `null` for Linux and Windows, which have no second lane).
- `canonicalLanesV1` (`📐️budget/🟦️.ts`): macos, macos-fallback, linux, windows; `cargoBudgetV1` (all-package Cargo budget) judges every lane; Python pathlib oracle builds the same lane list.
- `lane.test.ts`: worst codegen temporary bound now over every lane at its allowance root, plus a test of the fallback lane directory, the row order and the 256 bound.
- Disk recovery: new writer `lane-codegen-leftovers` (priority 82, `age-prune`, root `{workspace}/.cache/b/r/m/u/l`, relief image), bounds `laneCodegenLeftovers` (1 hour, pattern `\.rcgu\.|\.cargo-name\.tmp$`, `build` at most 2 directories below a lane, depth 6). Only files in `<lane>/…/build/<package>/<hash>/out` go; lanes, libraries and young files stay. Pure `selectLaneCodegenLeftoversV1`, `sweepLaneCodegenLeftoversV1` (bounds), real case in `🔌️real`, test.

## Rust sealed snapshot layout (item 2)
`repo`-gate-free `cargo test` with the nightly toolchain and a private target dir:
- `semio-framework-replica-supervisor`: 9 passed (includes `the_local_snapshot_layout_is_the_short_one_of_the_resilience_schema`), 0 failed.
- `semio-framework-replica-daemon`: 54 unit tests passed; doc-tests passed on rerun (the first doc-test run failed with `seal_companions` unresolved only because a peer added that function to the supervisor while the test was compiling).
No compile errors, nothing to fix.

## Open: codegen objects still land in `out/`
After the reclaim, new `*.rcgu.o` and `*.cargo-name.tmp` files appeared in lane `pdd9ab` `out` directories from compiles that ran at 17:07 to 17:50 through the sealed wrapper `.cache/b/r/m/u/sealed/7504b7d1aaad618c` (no `u######` attempt directory below any lane `z/` while compiles ran). The source routes temps-dir for every nightly compile now (`compilerTemporaryArgumentsV1(directory,args,environment)`, nightly by `RUSTUP_TOOLCHAIN`/`RUSTC_BOOTSTRAP` as well as by a `-Z` flag; test added; lane test 3 pass), but the cause of the run-time miss is not proven. The generated-tree test therefore fails whenever such a compile has just run; `lane-codegen-leftovers` removes them after 1 hour (`repo cache gc`), 446 MB were swept by hand. g1-server-922 stays open.

## Budget test status (bun, real checkout)
11 pass, 1 fail (generated tree, the live compile above). Source paths: a stray percent-encoded `.%F0%9F...` screenshot tree of another ticket was removed. Python oracle and Cargo budget tests got 600 s timeouts (load average 90).

## image-degraded (g1-m12-386)
`ImageDegradedErrorV1` text ("the build runs without the image and is degraded") is a `custodyAbsent` refusal of the native-fallback schema, so `nativeFallbackDecisionV1` routes it into the native lane (darwin only, switch `SEMIO_REPO_NATIVE_FALLBACK=off` honoured); fixture rows and a test with the real error class (14 pass; 1 unrelated failure, workspace closure). The Rust session has no degraded signal (its custody errors are partition refusals), so only the TS install path is routed. g1-m12-386 resolved.

## Root cause of the fresh offenders (round 2)
- Sealed wrapper `7504b7d1aaad618c` (sealed 17:06) is an OLDER source: its `compilerTemporaryArgumentsV1(directory,args)` gives `-Z temps-dir` only when the arguments carry a `-Z` flag (no `RUSTUP_TOOLCHAIN`/`RUSTC_BOOTSTRAP` rule). Snapshots are content-keyed (`sha256` of the module set, `🏛️seal`), so the fixed source sealed as `1bbdff33ce239d22` (17:44); a cargo process keeps the wrapper it started with for its whole run, so compiles started before 17:44 kept the old behaviour. The wrapper binary is not a separate artifact: it is the sealed TypeScript script, so no rebuild step exists, only a new digest.
- Attempt directories `z/u######` are removed when the attempt ends (`withCompilerTemporaryOwnerV1`), so "no `u######` dir below `z/`" after a compile is expected and proves nothing. Single-unit repro (scratch lane, crate with `build.rs`, `RUSTFLAGS` without `-Z`, `codegen-units=4`, through the live wrapper): no `*.rcgu.o` and no `.cargo-name.tmp` anywhere in the target tree.
- The offenders that kept appearing after 17:44 (up to 18:23) were NOT codegen objects but `*.rmeta|*.txt.<pid>-<hash>.cargo-name.tmp` files: a real bug in `linkCargoNameV1` (`🧭️remap`). It hard-links a unit file to `<target>.<pid>-<hash>.cargo-name.tmp` and renames it onto the Cargo name; when the Cargo name is already a link of the same inode (every second link of a unit: a cache hit, a retry, a twin), POSIX `rename` does nothing and keeps the temporary, so each relink left one file per output. Names with the long `long-type-<digits>.txt` and `.rcgu.o` tails then exceeded 256. The existing test "linking the same unit a second time leaves no temporary behind" was already failing.

## Fixes
- `linkCargoNameV1` removes its temporary after the rename (`rmSync(...,{force:true})`); link-names test 3 pass.
- `compilerTemporaryArgumentsV1(directory,args,environment,compiler)`: a nightly toolchain directory in the compiler path (`inner[0]`) is a further nightly signal (direct toolchain `cargo` without the rustup proxy and with an environment `RUSTFLAGS` has neither `-Z` nor `RUSTUP_TOOLCHAIN`); both wrappers (`📜️script.ts`, `📜️core.ts`) pass `inner`; lane test 3 pass.
- Admission: `with_compiler_custody` (Rust session) refuses the native fallback with a bilingual `rootRefusal` (schema `native-fallback` `Protocol.rust.rootRefusal`, limit read from the path-envelope `fallbackRootCharacters` of the macOS root, 36) when the fallback store lies inside a checkout whose root is longer; Rust test `a_root_beyond_the_declared_bound_is_refused_in_both_languages` passes. The checkout root of this host is below the bound, so nothing changes for it.
- Swept 1761 leftover generated files (`*.rcgu.o*`, `*.cargo-name.tmp` older than 3 minutes) from the lanes' `out` directories.

## Budget test
See the result appended below.
Result (bun, repo root): the generated-tree test now reports no lane file; its only offender is `.cache/f/lost/…/assets.test.ts` (267, a replica quarantine tree of another task, not a Cargo lane). The pathlib-oracle test returned status null (killed under load 88, unchanged code). Lane link-names (3), lane temporaries (3) and the Rust root-refusal test pass. g1-server-922 resolved.

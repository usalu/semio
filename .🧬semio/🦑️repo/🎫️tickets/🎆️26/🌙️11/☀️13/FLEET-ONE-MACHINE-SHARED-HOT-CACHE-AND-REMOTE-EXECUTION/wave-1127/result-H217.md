READY: SP/H184/stage-A (Rust derive change compiled and tested on the coordinator in a private standalone scratch workspace, 2026-11-29 about 05:55, nightly-2026-07-20; the integration call site in expand_mutations was NOT compiled, see Limits)

# H217: compile and test of the staged derive change

SP = /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad. No change to the stage was needed (live base hash of the derive file still a6f576ad... = stage base).

## Why not the real crate
The package is `semio-os-kernel-dsl-derive-expand` (`✨️derive/🧩️expand`). Its path-dependency closure is about 165 workspace crates (value, pack, replication, ui contract, ...). Per the lane rule I did not build it. The new code only needs `syn`/`proc_macro2`/`serde_json` and the real `semio-framework-native-build-compiler-resources` (+ `semio-framework-hash`, no runtime deps), so those two were copied.

## What was built (scratch, no repo lease, own target dir, deleted afterwards)
- Scripts kept: `T/🧰️scripts/H217/{setup.py,run.sh,scan.rs}`. Run: `sh T/🧰️scripts/H217/run.sh`.
- Workspace `SP/H217/ws` = standalone `[workspace]` (root lints copied), copies of the two real crates (manifests stripped of workspace inheritance), crate `h217-laws` whose module file is the staged text VERBATIM: from the docstring of `require_retire_cold` through `hot_identifiers`, plus the `retire_cold_laws` test module, with only `fn require_retire_cold` made `pub` and a stub `MutationAggregateSourceAuthority { mutation_root, source_path }`. The staged contract (`🧬️schema/🔣️retire-cold.json`) and shared table (`🧪️tests/🔬️retire-cold/🔣️.json`, 20 cases) sit at the same relative `include_str!` paths. Proc-macro crate `h217-derive` (fixture `#[derive(Mutations)]`, attribute `mutations`) calls `require_retire_cold` when the attribute does not name `retire_cold`, as the staged `expand_mutations` does.
- Commands (cwd `SP/H217/ws`): `RUSTUP_TOOLCHAIN=nightly-2026-07-20 CARGO_TARGET_DIR=SP/H217/target nice -n 10 /Users/ueli/.local/bin/cargo test --offline -j 2 -p h217-laws`; `cargo check --offline -j 2` in each of four fixture crates; `cargo run --offline -j 2 --release -p h217-laws --example scan`. The pinned toolchain comes from the repo `rust-toolchain.toml` (the `cargo` found by `repo tools list` is the rustup proxy).

## Results
- `cargo test -p h217-laws`: compiled without warnings; `retire_cold_laws::hot_values_stand_in_type_positions_exactly_as_the_shared_table_says` ok (all 20 table cases: hot values found exactly as the table says).
- Fixture expansions (real proc-macro expansion, real leaf files read through the real compiler-resources `read_dir`/`read_to_string`):
  - `pos-attr` (leaf struct holds `Dictionary`, aggregate has `#[mutations(retire_cold = dispose)]`): compiles.
  - `pos-no-hot` (`Dictionary` only in a fn body and return type, no attribute): compiles (law stays silent).
  - `neg-missing` (hot `Dictionary` in a struct, no `retire_cold`): fails with `error: #[derive(Mutations)] on Agg needs #[mutations(retire_cold = <fn(Self)>)]: the leaves a own hot values (Dictionary) ...` followed by the German text, spanned at the aggregate.
  - `neg-bare` (hot `OrderedMap`, no `mutations` attribute at all): same error naming `OrderedMap`.
- Real-tree false-positive scan with the compiled function: 631 files with `derive(...Mutations`; excluding ticket files, 551 non-grouped aggregates without `retire_cold` checked (mutation_root = aggregate file folder), 2 name `retire_cold`, 4 grouped: `refused=0`, `unparsed=0`. Matches the earlier Python scan (0 `retire-cold-missing` today), so landing refuses no existing crate.

## Limits (what never ran)
- The 3 lines `if attrs.retire_cold.is_none() { require_retire_cold(input, authority)?; }` inside the real `expand_mutations` (after the `grouped` early return) were read, not compiled: they use only items already in scope (`attrs`, `input`, `authority`, `?` on `syn::Result`) and the 3-way merge onto the live file was clean. The first real consumer build after landing is the backstop: `repo cargo --store=shared --configuration=prototype -- check -p semio-s-artifact-flow-mutations`.
- `authority.mutation_root` is the real field type `PathBuf`; the stub uses the same field names and types.
- Whether the real `compiler_resources::read_dir` capture asserts (`require_capture`) inside the real proc-macro entry was not exercised (env `SEMIO_COMPILER_RESOURCE_ROOT` unset in scratch); the real entry already wraps `expand_mutations` in a capture for its existing reads.

## Changed
Nothing in the stage or the live tree. Scratch target deleted; `SP/H217/ws` (sources, no build output) and the scripts kept.

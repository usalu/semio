# Component without a full lane (2026-12-25)

A changed energy crate reaches a described component in about 15 minutes instead of 1–1.5 hours. Inputs: a finished lane (`~/.frz/energy-lane-p98b3dd`), its recorded unit graph and component call (`~/.frz/energy-last-run`), and a copy of its source tree with the fix (`~/.frz/energy-tree`).

1. `crates.py` rebuilds every crate that depends on a changed one (`SEED`), in order, from the unit graph: 9 crates, 2 minutes. `--check` only lists.
2. `make.sh`: `link2.py` compiles the component crate and records the linker call (`shim-record`); `ld-core2.py` links the core with ThinLTO (about 6 minutes, 3 GB, cached); `dfe` (from `dfe.rs`) merges functions that are equal up to equal callees; `sections.py` drops repeated component-type copies; `wasm-component-ld` packages the result.
3. `../site/finish-component.ts` describes, verifies and hashes it (about 3.5 minutes). A new `crates/` and `linker-new.txt` must be removed before a changed crate is linked again.

Measured: 1,173,309 functions before merging (the packager refuses more than 1,000,000), 667,007 after; 526 MB to 409 MB in 2.5 s.

Faults found by the first run of the component: three export routes declared a foreign source dialect; `rename-model` and `change-model-version` had no description. Both are corrected in the live source.

## One framework crate, seconds instead of a full lane

- `replace.py <crate>` recompiles one crate of the finished lane under its own identity. The second archive name in its `out` folder is the `-C metadata` value, which decides the crate's symbol names, so the crates that use it stay valid. The new archive lands in `replaced/`, and `ld-core2.py` and `ld-named2.py` take it instead of the lane's. Only for changes inside bodies that are not generic.
- `unit.py <source.rs> <crate…>` links a small `cdylib` against the rebuilt crates, `unit.mjs <wasm>` runs its `unit` export in Bun. `following.rs` compares a shared edit with a full conversion, `growth.rs` measures how a document grows, `same.rs` compares the directly built document with the bounded receiver's for every bundled case, and checks refusals. One round takes under two minutes.
- `trap-at-text.py <core.wasm> <out.wasm> <text>` turns every place that loads a message into `unreachable`, so the producer of a typed error shows its call stack.

## Memory of the large crates

`semio_s_artifact_energy_model_mutations` needs 10.4 GB with parallel code generation and 7.5 GB for about a minute with `-Zno-parallel-backend` (measured 2026-12-25, 400 s). The host memory warden cancels a run far above its grant (exit code 130). Declare what it needs, or avoid touching a crate below it: a schema change of one mutation recompiles it.

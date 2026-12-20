# Codec Registry Recovery Wiring

The managed native build reported three errors in native snapshot receiving: missing recovery methods on the field cursor and a missing validation checkpoint argument. The recovery contract and its full nested dispatch chain were absent from the live DSL replica. Authenticated g1-m04 supplied recovery-only changes in the owned contract, intrinsic receiver, vector, persistent list, wrapping, storage, mapping, transparent receiver and generated record/enum delegates. Each peer payload was verified against its byte count and SHA-256; each live file was re-read immediately before writing. The validation checkpoint is now forwarded to the existing six-argument admission method. Unrelated peer batching changes were not applied.

A focused static check verified that each of eight concrete nested implementations has both recovery methods, generated record and enum routes exist, and the checkpoint is passed. The intrinsic source APIs and contract re-export were also verified in the live owners. No independent Rust build or behavioral test was run; the coordinated managed build provides the compiler verdict.

## Source inventory

- `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/✨️derive/📥️owned/🦀️.rs`
- `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/📋️vector/🦀️.rs`
- `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/🧬️contract/🦀️.rs`
- `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/📋️persistent/🦀️.rs`
- `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/🌳️intrinsic/🦀️.rs`
- `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/🎁️wrapping/🦀️.rs`
- `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/📦️storage/🦀️.rs`
- `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/🔄️mapping/🦀️.rs`
- `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🪞️transparent/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📸️native-snapshot/🫴️receiving/🦀️.rs`

## Boxed checkpoint regression

Extended the existing receiving test to admit the boxed receiver, check allocation accounting, deny output on each intermediate turn, observe all three checkpoint positions, and compare the final output to the neutral record. The added `🧪️tests/🔣️checkpoint.json` carries the language-neutral sequence and expected readiness count. SQLite independently produced the same sequence in repo run `20261220T145849998Z-97790-e16ebj`. Rust test execution remains pending the coordinated build; this check does not establish a Rust test pass.

- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📸️native-snapshot/🫴️receiving/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📸️native-snapshot/🫴️receiving/🧪️tests/🔣️checkpoint.json`

## Focused Rust test preflight

The package is `semio-os-store-codec-registry`, owned by `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📦️packages/🦀️rust/Cargo.toml` in workspace `🧰️framework/Cargo.toml`. The library mounts `native_snapshot::original_receiving::tests` under `cfg(test)`. After admission, run from the repository root:

```sh
repo cargo --store=shared --configuration=prototype -- test --locked --manifest-path 🧰️framework/Cargo.toml -p semio-os-store-codec-registry --lib native_snapshot::original_receiving::tests::boxed_validated_snapshot_keeps_output_until_every_checkpoint_is_funded -- --exact
```

Shared store requests the managed warm store; reuse depends on matching lane, source, flags and profiles. `--lib` limits the target, and the full libtest path plus `--exact` selects one test at execution, but Cargo must compile the library test harness and its dependencies; it does not compile only that single test function. Confirm that the runner reports one executed test, since an exact mismatch can report zero successfully. No compiler was started during this preflight.

## Repeated checkpoint regression

Frozen cut `858d1eb322b4` and then live source again lacked the checkpoint argument. Restored the exact forwarding under a scoped advisory claim, run `20261220T170203283Z-60513-y7oc36`. The receiver export, DSL contract and generated recovery routes remain present; static check `20261220T170214809Z-61032-fstpl3` confirmed all eight nested recovery delegates. The claim stays held until the coordinated new cut is verified; no compiler was started.

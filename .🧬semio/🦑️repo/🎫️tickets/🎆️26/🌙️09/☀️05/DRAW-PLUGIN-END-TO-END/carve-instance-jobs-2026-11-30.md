# Carve of semio-plugin-instance-jobs (2026-11-30)

Blocker: source boundary 262590 of 262144 bytes, 19 of 32 files.

## Module carved

`📥️staging/🏷️reserved` (`ReservedPreparation`, 26581 bytes plus its `🧪️tests/🔣️.json` law table).
Chosen because it is self-contained (no `crate::` references), has exactly one inbound edge inside the crate (the `reserved_preparation` field type in `🧱️components`), and the other staging modules are inherent `impl` blocks on `PendingReserved` / `ToolOperations`, which cannot leave the crate that defines those types.

## New crate

- Name: `semio-plugin-instance-reserved` (id `plugin-instance-reserved`, project `@semio-tech/plugin-instance-reserved-rs`)
- Path: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🏷️reserved/` (lib root `🦀️.rs`, manifest `📦️packages/🦀️rust/Cargo.toml`)
- Dependency direction: `instance-jobs -> instance-reserved`; the new crate depends only on decl, job, stores, framework and kernel crates (no cycle).

## Budget

- Before: 262590 / 262144 bytes (over).
- After (staging `.rs` sum): about 236009 bytes, about 26 KB headroom; one file fewer.

## Updated references

- `ReservedPreparation` path now `semio_plugin_instance_reserved::ReservedPreparation` in `🧱️components`, plugin-app-impl (2), render `🏷️reserved-jobs`, dispatch `🎟️producers`, `🧪️tests/🧬️mutation-fixtures-surface/📄️natural-file-reserved-job-laws`.
- Dependency added in: instance-jobs, instance-dispatch, instance-render, instance-app, surface-fixture manifests.
- Registered in: `Cargo.toml`, `🧰️framework/Cargo.toml`, `Cargo.lock`, `📋️build-owners.json`, `📋️surface-fixture.json`, `📋️surface-fixture-lock.json`, native-build paths fixture.
- The old public `semio_plugin_instance_jobs::reserved_preparation` module is removed (greenfield, no re-export).

## Check result

Check 1 of 3 passed (exit 0, no compiler errors): `cargo check -p semio-plugin-instance-jobs -p semio-plugin-instance-reserved -p semio-plugin-instance-dispatch -p semio-plugin-instance-render -p semio-plugin-instance-app`; reserved, jobs, render and dispatch were checked.

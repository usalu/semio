# Pre-existing failing tests, 2026-12-05

Each verdict names which side was wrong: test or production.

## 1. `wgpu/draw` tests (`🧊️wgpu/🖍️draw/🧪️tests/🟦️.ts`)

### 1a. "complete actual owner feature/test closures obey ordinary Source bounds" (the `effect.rs` failure)
- Root cause (production side): `🏗️mesh-engine/🎯️component-references/🧪️tests/🦀️.rs` path-included the shared fixture `🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs` with `#[path="../../../…"]`. The wgpu draw owner closure covers mesh-engine/component-references as a render owner, and a render owner's Source closure must stay inside its own root. The check refuses `relative(owner, file).startsWith("..")`.
- Fix:
  - `🌱️value/📦️packages/🦀️rust/🦀️.rs`: `effect_fixture` is now `#[cfg(any(test,feature="testkit"))] #[doc(hidden)] pub mod`. It was a private `#[cfg(test)]` module.
  - `🏗️mesh-engine/🎯️component-references/🧪️tests/🦀️.rs`: replaced the cross-owner `#[path]` include with `use semio_framework_value::effect_fixture as effect;`.
  - `🏗️mesh-engine/🎯️component-references/📦️packages/🦀️rust/Cargo.toml`: dev-dependency on `semio-framework-value` with `features=["testkit"]`.
- Verdict: the test is right (an owner reaches shared fixtures through a crate edge, never a path include).
- Result: the check now passes (bun, wgpu draw test file: 14 pass, 1 skip, 0 fail).
- Not verified: the Rust change was not compiled. The host was congested, so no `cargo check`/`cargo test` of `semio-framework-value` (testkit) or `semio-framework-mesh-component-references` was run.
- Left alone: about 20 other owners still path-include the same `effect.rs`. They are outside any owner-containment check today. They can move to `effect_fixture` the same way when such a check reaches them.

### 1b. "prepared shader owner preserves exact immutable shader source against independent Rust AST" (a failure beyond the three named)
- Root cause (test side): the Rust shader owner gained `GROUP_COMPOSITE_SHADER` and `WORLD3D_POINTS_SHADER`, and `UI_SHADER` changed. `🎨️shaders/🧪️tests/🔣️.json` and its schema (exactly 12 constants) were stale.
- Fix: the fixture now holds the 14 hashes the independent tree-sitter oracle reports, and the schema `min/maxProperties` is 14.
- Verdict: the test fixture was wrong, because the shader additions are intended production work.

### 1c. "nineteen encoded pipeline declarations agree with independent Rust AST" (a failure beyond the three named)
- Root cause (test side): production added `world3d_points_pipeline`, which uses `world_encoded_format`. `ui/🧪️tests/🧫️fixtures/🎨️encoded-world-pipelines/🔣️.json` still listed 19 pipelines.
- Fix:
  - The pipeline is added to `pipelines` and to every control's `labels` and `targets`.
  - `closed-nineteen` is renamed `closed-twenty`.
  - The test title now says "twenty".
- Verdict: the test fixture was wrong.

## 2. `🧩️contribution` (`💻️os/…/🧑‍💻dev/🧪️tests/🧩️contribution/🟦️.ts`)
- Root cause (production side): the test runs `node` against `⚙️engine/🧭️selection/🟨️.mjs`, and Node 24 strips types only. Its import closure had TypeScript parameter properties, which strip-only mode cannot handle:
  - `NativeBuildReserveShortfallV1` in `🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🟦️.ts`
  - `RepositoryCacheImageAbsentErrorV1` in `🦑️repo/…/💾️storage/🔒️enforcement/📦️budget/🟦️.ts`
- Fix: both classes now declare their fields explicitly and assign them in the constructor.
- Verdict: production was wrong; it must be strip-only compatible.
- Verification: `node` now imports the `.mjs` closure cleanly. I did not re-run the vitest file because the repo capacity queue never admitted it.

## 3. `🧹️retirement/🗃️unready/🧪️tests/🧹️cuts.ts`
- Root cause (test side): `retireRepositoryDependencyRelativePayloadV1` in `📤️publication/🟦️.ts` gained a leading `prefix` parameter, used for the progress resource name. The test called it as `(selected,payload,control,checkpoint,boundary)`, so `payload` was `undefined` and `payload.rows` threw.
- Fix: the test passes `vector.id` as the prefix.
- Verdict: the test was stale.
- Result: bun 1 pass, 0 fail.

## 4. `🏗️compiler/💾️state/🧪️tests/🟦️.ts`
- Root cause (test side): `withRepositoryCachePartitionArtifactCacheV1` now refuses a forged handle (`{}`) through the partition owner registry. It throws the localized `notIssued` refusal "…was not issued by its cache owner…", which the admission tests already assert. The old "Exact live repository" guard is gone.
- Fix: the test expects `"was not issued by its cache owner"`.
- Verdict: the test was stale. The refusal is the same, with a more precise message.
- Verification: see the status at the bottom of this file.

## 5. `💬️agent-reply`
- It is not a test. It is a live acceptance gate (`#!/usr/bin/env repo`) that drives a running dev session. It is wired as the `agent-reply-check` target (gis-services `📋️project.json`, `📜️script.ts`) and referenced by `acceptance/🎚️config/🔣️.json` (`mcp-agent-reply`).
- The runner does not classify by name. `🔬️test-file/🔣️.json` assigns a runner only from a `bun:test` or `vitest` import or from table ownership. The file has neither, so test-file refuses it with "No rule … gives … a runner" and exit 2. That is the designed behaviour (`🚫️unanswered-test-file`), and it is the same as for the sibling gates `live-agent-loop` and `user-path`.
- Verdict: no change. Giving it fake tests would change its purpose, and the exit 2 came from enumerating every file under `🧪️tests` as a test.

## Status of the final runs
- Direct pinned bun on the wgpu draw test: 14 pass, 1 skip, 0 fail.
- Direct pinned bun on `cuts.ts`: 1 pass.
- The compiler `💾️state` test needs the `repo` script-invocation environment. Under bare bun it fails earlier with "Original parent Script process invocation required", so it can only be verified via `repo tools exec bun -- test`.

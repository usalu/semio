# 🦀️ Rustc Launcher Refusal: Diagnosis

Read-only diagnosis of why native `cargo` in the Semio monorepo fails and why agents bypass it with `CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER=`.

## Verdict

The refusal is intentional. It is not a missing import and not a capacity or warden refusal. The repo configures `rustc` as a refusal stub, so any plain `cargo` run is refused by design. The supported path is `repo cargo --store=shared --configuration=prototype -- <cargo args>`. The bypass works only because it removes both the refuser and the admission scheduler.

## 1. Configured launcher and wrapper

Only one cargo config applies to the repo. Both the `🌎️hub/...🦀️rust` and `✏️s/...📕️xlsx` directories have no `.cargo/` folder and no `rust-toolchain.toml`, so the root config is the one that matters for them.

File `/Users/ueli/Documents/semio/.cargo/config.toml`, section `[build]`:

```toml
rustc = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/📜️script.ts"
rustc-wrapper = "repo"
```

Other relevant sources checked:

- `/Users/ueli/Documents/semio/rust-toolchain.toml`: `channel = "nightly-2026-07-20"`. Active via rustup override.
- `~/.cargo/config.toml` and `~/.cargo/config`: do not exist.
- Environment: no `RUSTC`, `RUSTC_WRAPPER`, `CARGO_*`, or `RUSTUP_*` variables set.
- `[env]` in the root config sets `SEMIO_BUILD_MODE` and `RUSTC_ICE` only.

## 2. Source of the launcher

Launcher script (`rustc` target):
`/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/📜️script.ts`

Its entire body:

```ts
#!/usr/bin/env repo
/** 🚪️ Refuses unissued default Cargo compiler ingress before its version probe creates outputs. */
import policy from "./🔣️policy.json" with {type:"json"};
throw new Error(policy.refusal);
```

Policy: `.../ingress/🔣️policy.json`. Its `refusal` is `"Original compiler ingress requires the repository launcher and authentic enforcing store"`. Its `grantVariable` is `SEMIO_CARGO_WRAPPER`.

Supporting modules, all checked on disk and present:

- `.../ingress/🟦️.ts` (decision logic, `repositoryCompilerWrapperV1`, `repositoryCompilerLaunchEnvironmentV1`)
- `.../ingress/🌍️environment/🟦️.ts`
- `.../ingress/🧬️schema/🔣️.json`
- `.../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts` (re-export)
- `.../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts`
- `.../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts`
- `.../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/⚙️configuration/🎟️admission/🟦️.ts`

The contract for this refusal is pinned by `.../ingress/🧪️tests/🚫️raw-cargo/🟦️.ts`, which asserts that a raw cargo or rustc run is refused within 100 ms with the exact `repo cargo` command.

## 3. Exact error (reproduced)

Probe: a tiny crate in `/Users/ueli/Documents/semio/.cache/b/tmp/launcher-probe` with its own empty `[workspace]` table. Plain `cargo check` with `CARGO_TARGET_DIR` set to the probe target.

```
error: process didn't exit successfully: `repo '/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/📜️script.ts' -vV` (exit status: 1)
--- stderr
error: Original compiler ingress requires the repository launcher and authentic enforcing store.
Run it through the launcher instead: repo cargo --store=shared --configuration=prototype -- check
Fehler: Der Originalcompiler-Zugang erfordert den Repository-Starter und einen echten erzwingenden Speicher.
Stattdessen über den Starter ausführen: repo cargo --store=shared --configuration=prototype -- check
```

Note: `cargo metadata` succeeds without a probe, because it never invokes rustc. The refusal only fires on cargo's `rustc -vV` probe, so `cargo check`, `build`, `test` and `clippy` all fail.

The same probe through the suggested launcher succeeds (exit 0):

```
repo cargo --store=shared --configuration=prototype -- check
[capacity] admitted cargo with 1 of 3 job(s): the host cannot carry more right now
[repo cargo] 1 job tokens, memory broker budget 2.0 GiB for compiler units
    Checking probe v0.0.0 (.../.cache/b/tmp/launcher-probe)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.31s
```

The capacity line is queueing, not refusal. The launcher waited for memory and then admitted the job.

## 4. Root cause

- The `[build] rustc` path points at a deliberate refuser, `script.ts`, which always throws. It exists so that unattributed cargo runs cannot bypass the shared store, the capacity admission and the unit-cache lanes.
- Plain `cargo` runs `repo <script.ts> -vV` as its version probe. `repo` runs the script, which throws. Cargo then fails on the probe.
- The launcher `repo cargo` sets `RUSTC` and `RUSTC_WRAPPER` itself and sets `SEMIO_CARGO_WRAPPER` as the grant. That is why it works.
- Not the cause: the missing-module pattern from the `🔩️native/🚮️unlink/🟦️.ts` incident. Every import on the chain resolves. The one path I initially mis-resolved was my own relative-path error, and the correct path exists.
- Not the cause: admission or warden refusal. Capacity admission only queues. Nothing in the chain returns a refusal for the `repo cargo` path in this run.

Why the bypass works: `CARGO_BUILD_RUSTC=rustc` replaces the `[build] rustc` value with plain `rustc` from PATH, and `CARGO_BUILD_RUSTC_WRAPPER=` empties `rustc-wrapper`. The refuser never runs. But this also drops the capacity and memory admission and the unit-cache lane. On this host (memory notes: at most 2 concurrent heavy jobs, a 30% memory floor) that is a real risk, and the repo treats it as the wrong path.

## 5. Minimal correct fix

No code fix is needed in the launcher. The fix is in how agents invoke cargo.

- Replace raw `cargo <args>` with `repo cargo --store=shared --configuration=prototype -- <args>`.
- Stop setting `CARGO_BUILD_RUSTC` and `CARGO_BUILD_RUSTC_WRAPPER`. Remove that bypass from any agent prompt, script or ticket notes.
- Optional, to make the same command the default: a `repo` task or script in the ticket folder that wraps the invocation, so nobody types the flags.

Secondary items found during the diagnosis (not changed, for the user to decide):

- Stray probe directories `/Users/ueli/Documents/semio/🧰️framework/--print` and `/Users/ueli/Documents/semio/🧰️framework/-vV` exist (dated 2026-12-04, not created by this diagnosis). They are cargo probe outputs from an earlier raw invocation. They should be removed by whoever owns that run.
- The `repo cargo` run in this diagnosis kept its output under `/Users/ueli/Documents/semio/.cache/f/runs/20261214T081934584Z-24484-sen30s`. Delete it when no longer needed.
- The user-specified directories `🌎️hub/.../🦀️rust` and `✏️s/.../📕️xlsx` have no `.cargo/` folder of their own. Only the root config applies to them.

## Probe cleanup

`/Users/ueli/Documents/semio/.cache/b/tmp/launcher-probe` was deleted after use.

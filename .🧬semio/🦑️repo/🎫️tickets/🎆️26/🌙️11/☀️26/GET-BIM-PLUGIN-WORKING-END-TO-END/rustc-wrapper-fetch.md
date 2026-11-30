# `repo rustc -vV` during `cargo:fetch`

## Cause
`cargoWorkspacePreparationInvocationV1` (`🗂️workspaces/🦀️cargo/🟦️.ts`) copies the caller's environment into the `synchronize` child. That child runs `cargo update` and `cargo fetch --locked`. The environment carries `RUSTC=rustc` and a rustc wrapper `repo` (from `[build] rustc-wrapper = "repo"`, or from the launch environment). `cargo fetch` probes `rustc -vV`, so Cargo executed `repo rustc -vV`. The `repo` CLI refuses that with `unknown flag: -vV`. `update` passed because it makes no probe. Preparation compiles nothing, so it must not run through the launcher wrapper.

## Fix
Added `cargoPreparationCompilerlessEnvironmentV1` and assigned it onto the synchronize child environment. It sets `RUSTC_WRAPPER`, `RUSTC_WORKSPACE_WRAPPER`, `CARGO_BUILD_RUSTC_WRAPPER` and `CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER` to the empty string. Cargo documents an empty wrapper as resetting the configured wrapper. `RUSTC` is unchanged, so the probe reaches the real compiler.

## Files
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts`
- Test: `…/🗂️workspaces/🦀️cargo/🧪️tests/🪶️lock-only/🟦️.ts`. The existing workspace test now asserts that the synchronize child environment has empty wrappers and keeps `RUSTC`.

## Verification
- `repo test-file` on the lock-only test: 3 pass, 0 fail.
- `repo cargo --store=shared --configuration=prototype -- test --workspace --no-run` in the bim `🏢️model` directory: it got past `cargo:fetch` and into source admission (1622 units) with no `rustc -vV` error. I killed it at the 150 s timeout. Compilation had not started.

## Unverified
- `repo run semio-hub-bim-component:component` was not re-run, since it compiles.
- I did not find where `RUSTC_WRAPPER=repo` enters the environment. A peer's in-progress edit in `🏗️compiler/🚪️ingress/🟦️.ts` adds `repositoryCompilerWrapperV1`, which defaults an unset wrapper to `repo`. That is a plausible trigger, but I did not confirm it.
- The production synchronize script is defined under a `🧪️tests` path (`🛠️preparation/🧪️tests/🔬️script-commands/🟦️.ts`). I did not move it.

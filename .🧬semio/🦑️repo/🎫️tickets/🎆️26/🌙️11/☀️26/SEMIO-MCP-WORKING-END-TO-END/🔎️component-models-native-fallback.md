# Component Models Native Fallback

Status: incomplete. Stopped on the coordinator's instruction. No model was republished and the MCP verification was not run.

## What the `component` target runs

- Inference: `component-targets` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧩️component-targets/🟨️.mjs`, function `componentBuildTargets`.
- A crate gets the target when `[package.metadata.component] package` is set and `[package.metadata.semio] component-kind` is `plugin` or `extension`. It must be a cdylib-only crate.
- Command: `repo "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts" component --manifest <crate Cargo.toml>`.
- `dependsOn`: `@semio-tech/os-plugin-describe-rs:build`, `@semio-tech/os-plugin-native-transpile-rs:build`, `@semio-tech/framework-plugin-web:support` and `workspace:deps-wasm-opt`. The target is serial and cached.
- The script calls `buildComponentClosureV1(repoRoot, {pluginId}, {facet: "browser", ...})` from `driver-stages/🟦️.ts`. Steps: Cargo pass restricted to one package, describe, receipt, transpile, wasm-opt, probe, module. It publishes into `.cache/b/p/m/browser/<mode>/component-models/<key>/` (`head.json` plus one generation directory). The path comes from `componentModelOutputV1` in `📍️coordinates/🟨️.mjs`.
- That script refuses to start without an original native-caller invocation. Running it directly fails with "Original parent Script process invocation required".

## Native route that skips the graph plan

Root script command `components iterate <plugin-id>` calls `iterateComponentV1`, which calls the same `buildComponentClosureV1` with the same facet. It is defined in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/🟦️.ts` and `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/📦️materialization/🟦️.ts`. It requires the prototype Original. Its plugin ids have no `semio:` prefix: use `note`, `stdio-text`, `gis`, `stdio`. `semio:note` fails with "Release plan names no discovered component".

Command shape (bun is the copy under `~/Library/Caches/semio/runtimes/bun/<sha>/bun`):

`$B ./📜️script.ts repo capacity run --memory=4096 -- $B ./📜️script.ts components iterate note`

`components describe <ids> --profile prototype --facet browser` is the other native entry.

## What I ran

- `repo capacity status` failed in my shell: the launcher starts the bun under `.cache/b/t/m/bun/<sha>/`, which hangs and trips the 8 s probe. That is the TCC block in the Documents folder. The Library-cache copy of bun starts fine, so I used it directly instead of `repo`.
- `$B ./📜️script.ts repo capacity status` worked. Host had about 8.7 GB available.
- `components iterate semio:note` failed fast on the wrong id.
- `components iterate note` passed capacity admission (4096 MB) and source admission. It then sat in the `components:iterate` stage for about 175 s with no further progress, waiting on the Library bun as a shared resource. I killed it, and all three of my processes are gone.
- Log: `🗑️generated/native-iterate-note.log`.
- The other three components were not attempted. `component-models/` is unchanged by me.
- The model directory `6d8a4f7ae2584b94ed7f1643` has head `44bdb45e73ccf971b2b24867` dated 12:01 today. I did not check which component it belongs to.
- I did not run the MCP verification (`mcp_call.py`).

## Next steps

1. Dismiss the macOS consent dialog for the Documents folder, or move the image volumes outside protected folders by setting `SEMIO_MACHINE_STATE_DIRECTORY`.
2. Run the iterate command for `note`, `stdio-text`, `gis` and `stdio`, each under `timeout` and `repo capacity run`.
3. Run the MCP check and look for "withheld" in stderr.

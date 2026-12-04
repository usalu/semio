# 🔎️ Catalog stdio-text Audit

Read-only audit of whether regenerating the MCP catalog (`repo run @semio-tech/s-dev-composition:generate:prototype`) includes the `stdio-text` plugin with kind `s.stdio.txt`, and whether the MCP launcher can build its component model on demand. No source, build, or git state was modified.

## Verdict

A regeneration should include `stdio-text` with `s.stdio.txt@utf-8/*#editor` and `#viewer`. Every declaration, registry row, Cargo workspace entry, and path checked resolves. The remaining risks are unverified at runtime (see "Risks to verify by running").

## 1. Composition source read by `generate`

The target is declared in `✏️s/🧑‍💻dev/📋️project.json` (`@semio-tech/s-dev-composition`) as `generate`. The MCP launcher stages it as `generate:prototype` through `mcpStagingTargetV1` (`🧰️framework/.../🌉️mcp/📦️binary/🎯️staging/🟦️.ts`).

- Command: `repo ./🧩️catalog/📣️publication/📜️script.ts generate`, run in `✏️s/🧑‍💻dev`.
- Publication source: `✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🔣️.json`. It has one contribution, `✏️s/🔌️plugins`.
- `🧩️catalog/📣️publication/🟦️.ts` adds the hub contribution `🌎️hub/📇️catalog/🔣️.json`, whose `packageRoots` is `🌎️hub/🧩️compositions`. `stdio-text` lives under this root at `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text`, so it is in scope.
- Output: `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🦀️catalog.json` (stale, Nov 25). It has 74 plugin rows, including `stdio` and `stdio-image`, but no `stdio-text`.

Declarations found for `stdio-text`:

| File | What it declares |
|---|---|
| `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🧩️component/📦️packages/🦀️rust/Cargo.toml` | Crate `semio-hub-stdio-text-component`. `[package.metadata.component] package = "semio:stdio-text"`. `[package.metadata.semio]`: `role = "hub"`, `deployment-directory = "🔠️stdio-text"`, `component-kind = "plugin"`, `depends-on = ["stdio"]`. Eight `[[package.metadata.semio.playground]]` rows (`s.stdio.txt@utf-8/*#editor`, plus csv, tsv, json, json i-json, xml, xml valid, html). |
| `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🧩️component/🔣️.json` | Plugin `stdio-text`, version `0.1.0`. Apps for `s.stdio.txt@utf-8/*` editor and viewer, plus csv, tsv, json, xml, html. `hostedArtifactKinds` includes `{id: "s.stdio.txt", schema: "stdio.txt", owner: "stdio"}`. Dependency `stdio =0.1.0`. |
| `🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🔣️.json` | Composition unit `id: "stdio-text"`, `root: "🧩️extensions/🔤️text/🦀️.rs"`, `enum: "StdioTextApps"`. |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/🧩️composition/🔣️.json` | Apps `TxtEditor` and `TxtViewer` and playground `stdio-txt` with `owner: "stdio-text"`. |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/📜️artifact-definition.json` | Artifact `id: "s.stdio.txt"`, directory `🔤️txt`. This is the kind's owner-side definition. |

The kind `s.stdio.txt` is owned by the `stdio` artifact definition in `✏️s`, and it is hosted by `stdio-text`. This matches the "kinds moved" premise: the apps and playgrounds moved to `stdio-text`, while the artifact definition stayed in `✏️s`.

The discovery rules in `🧰️framework/.../🔌️plugin/📇️registry/🔎️discovery/🟦️.ts` are satisfied. A Rust package needs a `[package.metadata.semio]` component kind (`declaredComponentKind`) and a `deployment-directory` (`declaredComponentDeploymentDirectoryV1`). The authored `name` and `package` identity are also needed (`parseComponentSourceOwnerV1`). The owner root must hold a `🔣️.json` and `🛂️.descriptor.semio` pair two levels above the crate directory. The `🧩️component` directory has both.

The deployment directory `🔠️stdio-text` is unique. The playground ports `react` 6211–6218 and `wgpu` 6311–6318 do not collide with any other crate.

## 2. MCP launcher and on-demand component build

Launch configuration (`.mcp.json`, server `semio`):

- `--catalog ✏️s/🧑‍💻dev/🧩️catalog/🤖️generated`
- `--catalog-target @semio-tech/s-dev-composition:generate`

`takeMcpPluginCatalog` (`🌉️mcp/🟦️.ts`) accepts the target because it matches `^@[a-z0-9-]+/[a-z0-9-]+:[a-z0-9-]+$`. The launcher then sets `SEMIO_PLUGIN_CATALOG` and passes the target to `servePublishedMcpStdioV1`.

Launcher flow in `servePublishedMcpStdioV1`:

1. Stage `@semio-tech/framework-os-mcp-rs:build:prototype` (`MCP_BINARY_TARGET`).
2. Stage the catalog target `@semio-tech/s-dev-composition:generate:prototype`.
3. `withMcpComponentEnvironmentV1` (`📡️stdio/📦️component-models/🟦️.ts`) reads `$SEMIO_PLUGIN_CATALOG/🦀️catalog.json` and iterates `catalog.plugins`. A plugin with no retained model is reported as missing. That is the only path that builds `stdio-text`, so a stale catalog without the row means it is never built on demand.
4. `buildMcpComponentModelV1` (`📡️stdio/📦️component-models/🚀️child/🟦️.ts`) runs the target below, with `cratePath` read from the catalog row.

On-demand target: `repo run semio-hub-stdio-text-component:component:prototype --output=stream`.

- The project name is the Cargo package name of `cratePath`. It is `semio-hub-stdio-text-component`.
- The `component` target is implemented by `🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts`. It calls `buildComponentClosureV1` for `semio:stdio-text`, which also builds `stdio` because of `depends-on`.
- The mode is `prototype`, matching `MCP_STDIO_BUILD_MODE_V1`.

Expected catalog row after regeneration: `pluginId: "stdio-text"`, `cratePath: "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🧩️component/📦️packages/🦀️rust"`, `role: "plugin"`, `extends` none, `activationEvents` including `on-artifact-kind:s.stdio.txt`.

## 3. Missing declarations, registry rows, Cargo packages

Checked and present:

- `📋️build-owners.json` rows: `@semio-tech/stdio-text-plugin` (root `…/🔤️text/📦️packages/🦀️rust`, manifest `📋️project.json`) and `semio-hub-stdio-text-component` (root `…/🔤️text/🧩️component/📦️packages/🦀️rust`, manifest `Cargo.toml`). The `catalogProviders` consumer roots include `🌎️hub/🧩️compositions`.
- Hub Cargo workspace (`🌎️hub/Cargo.toml`) members include both `semio-hub-stdio-text` (`…/🔤️text/📦️packages/🦀️rust`) and `semio-hub-stdio-text-component` (`…/🔤️text/🧩️component/📦️packages/🦀️rust`). Both `workspace = "../../../../../.."` paths resolve to `🌎️hub`.
- Workspace dependencies for every `{ workspace = true }` entry are declared in `🌎️hub/Cargo.toml`: `semio-s-artifact-stdio-txt`, `-xml`, `-json`, `-csv`, `-tsv`, `-html`, `-contract`, `semio-framework-dispatch-macros`, `semio-framework-job`, `semio-os-kernel`, `semio-plugin`, `semio-framework`, and `semio-hub-stdio-text`.
- All `path =` dependencies in both crates exist on disk.
- `🌎️hub/Cargo.lock` contains `semio-hub-stdio-text` and `semio-hub-stdio-text-component`.
- The `stdio` parent component (`semio:stdio`, `deployment-directory = "🗄️stdio"`) exists in `🌎️hub/🧩️compositions/🗄️stdio/🧩️component`.
- Nx project `@semio-tech/stdio-text-plugin` has a `test` target (`📦️packages/🦀️rust/📋️project.json`, `📜️script.ts`).

## Risks to verify by running (not run, read-only)

1. Descriptor pair freshness. `🛂️.descriptor.semio` and `🔣️.json` both have mtime Dec 1 08:33:56. A `find -newer` check lists `🔣️.json` as newer than the descriptor, so the pair may not match after the last edit. The descriptor-verification gate (`🛂️descriptor-verification/🟦️.ts`) requires a fresh pair. Re-run `repo ./📜️script.ts describe` in `🧩️component` for the pair to be re-emitted (wasm32-wasip2 build needed). Confirm before running generate.
2. Generate cache. The `generate` target in `✏️s/🧑‍💻dev/📋️project.json` declares `inputs: ["sharedGlobals"]` only, with `cache: true` and `sourceInputObservation: freshness`. If freshness observation does not cover the hub composition sources, Nx may return a cache hit and skip regeneration. Check the regenerated `🦀️catalog.json` for the `stdio-text` row rather than trusting the exit status.
3. Sources newer than the descriptor. Several stdio-text-adjacent sources were modified after the descriptor, including `🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🔣️.json`, `🗃️apps/📽️pptx/🦀️.rs`, `🗃️apps/📊️xlsx/🦀️.rs`, `🗃️apps/📝️docx/🦀️.rs`, and the stdio-text composition `Cargo.toml`. These are not all stdio-text inputs, but the descriptor may need re-emission after any change to the txt app crates.
4. Duplicate owner for `s.stdio.txt`. The kind is owned by `stdio` (`hostedArtifactKinds`), and its apps are owned by `stdio-text`. Confirm the generator accepts this split (it is the intended design per the `owner` fields), since a second owner would fail registry validation.

## Not verified

- The Nx graph inference of `semio-hub-stdio-text-component:component` from the Cargo package. The sibling crates (`semio-hub-stdio-bim-component`, `…-text` shape) have the same layout and rows, so inference should behave the same.
- Whether `repo run ...:generate:prototype` actually runs with the current build mode. The `:prototype` suffix is appended by `mcpStagingTargetV1`. The `generate` target itself has no mode configuration.

## Files read

- `✏️s/🧑‍💻dev/📋️project.json`, `✏️s/🧑‍💻dev/🧩️catalog/📣️publication/{📜️script.ts,🟦️.ts,🔣️.json}`
- `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🦀️catalog.json` (stale)
- `🌎️hub/📇️catalog/🔣️.json`, `🌎️hub/Cargo.toml`, `📋️build-owners.json`, `.mcp.json`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/**`, `🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🔣️.json`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/**`
- `🧰️framework/.../🌉️mcp/{🟦️.ts,📦️binary/🎯️staging/🟦️.ts,📡️stdio/📦️component-models/**}`
- `🧰️framework/.../🔌️plugin/📇️registry/🔎️discovery/🟦️.ts`, `🧰️framework/.../🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts`, `🧰️framework/.../🛍️products/🦑️repo/.../🎛️commands/🛠️dev/🟦️.ts`

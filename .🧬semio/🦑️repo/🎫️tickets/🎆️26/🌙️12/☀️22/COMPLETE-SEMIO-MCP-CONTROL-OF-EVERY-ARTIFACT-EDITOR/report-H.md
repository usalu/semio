# 🏗️ Report H: rebuilding the component models of the editor plugins

## What the `component-model` target does (one plugin)

All paths are relative to the repository; `plugin/` is `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`, `library/` is `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`, `native/` is `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/`.

1. The target is inferred, not authored: `library/🏗️build/🕸️graph/📥️inference/🧩️component-targets/🟨️.mjs:88` (`componentBuildTargets`) runs `plugin/🏗️build/🧩️driver-stages/📜️script.ts component --manifest <Cargo.toml> --facet model` after `@semio-tech/os-plugin-describe-rs:build`.
2. `ComponentScript` → `buildComponentClosureV1` (`plugin/🏗️build/🧩️driver-stages/🟦️.ts`, near the end of the file) prepares the owners, plans with `componentPassPlanV1` (`library/⚡️caching/🦀️cargo/🟦️.ts`) and runs `runNativeBuildDriverV1` (`native/🧩️component-pass/🟦️.ts:550`).
3. Cargo, one invocation per pass: `build --locked --manifest-path <workspace> -p … --lib --target wasm32-wasip2 --profile prototype --keep-going --message-format=json` (`native/🧩️component-pass/🟦️.ts:179`), with `CARGO_UNSTABLE_FEATURE_UNIFICATION=true`, `CARGO_RESOLVER_FEATURE_UNIFICATION=selected` (`native/🧩️component-pass/🧬️schema/🔣️.json:58`), and profile `--config` selectors from `library/🏗️build/🎚️mode/🦀️profile/🟦️.ts` (`opt-level=s`, `codegen-units=16`, `strip=symbols`; LTO `thin`, `off` for the "lean" list, `false` for `remodel`; the lists are in `…/🦀️profile/🧬️schema/🔣️.json`, `componentLinks`). RUSTFLAGS come from `.cargo/config.toml` `[target.wasm32-wasip2]`.
4. No encoding step: the `wasm32-wasip2` linker already emits a component.
5. Stages for facet `model` (`…/🧩️driver-stages/📋️contract/🟦️.ts`, `componentStagePlanV1`): `describe` → `model` → `complete` → `discard`.
   - `describe`: `describeComponentModelV1` (`plugin/📦️model/🟦️.ts`) runs the emitter binary `semio-plugin-describe describe <wasm> --out <dir> --prepare-actor` (descriptor pair and actor image).
   - `model`: `publishComponentModelEvidenceV1` (same file) builds the receipt (wasm SHA-256 and size, semantic digest, toolchain, `sourceTreeDigest`, `provenanceSha256` from the driver's observed Cargo units), writes sources, host/guest contract identity, emitter binding and actor receipt, stages them under `.cache/b/p/m/browser/prototype/component-models/<key>/<generation>/` and moves `head.json` (`plugin/📦️model/🧭️head/🟦️.ts`).
6. Readers: `readRetainedComponentModelV1` (`plugin/📦️model/👓️reading/🟦️.ts`) requires the exact file list, descriptor pair, receipt bound to the real wasm bytes, sources matching the receipt, contract identity, actor image and a generation name equal to the digest of these. The MCP launcher (`🌉️mcp/📡️stdio/📦️component-models/🟦️.ts`) passes the verified locations to the Rust gateway, which only checks the manifest shape and layout (`🌉️mcp/🏠️workspace/🧭️plugin-paths-and-descriptor/🦀️.rs:138`). `semio-os-mcp-compiled-components` compiles and caches the wasm it is given.

## Plain Cargo cannot produce published models

The publisher accepts only what its own driver built, on purpose:
- `plugin/📦️model/🟦️.ts`, `publishComponentModelEvidenceV1`: needs the privately retained emission of the same `LinkedComponentV1` object ("Actual privately retained model emission required").
- `withComponentModelPublicationV1` (same file): needs the caller's script invocation, a native storage reservation and compiler writer custody.
- `describeComponentModelV1` needs a branded `DescriptorEmitterV1`; `LinkedComponentV1` and the provenance exist only inside `runNativeBuildDriverV1`.

There is no input for a prebuilt wasm. The lower-level functions (receipt, generation name, head swap) are exported and pure, so a script could assemble a directory that readers accept. That would go around the check, so it was not done.

## The legitimate route that avoids one graph task per plugin

`components describe <id…> --profile prototype --facet model` (`library/🎛️commands/🚀️release/🟦️.ts:48` → `describeComponentsV1`) runs one driver over all named plugins: one Cargo pass per workspace and LTO group, shared crates compiled once per group, a model published per plugin as it links, and the committed descriptors written (`describeMode: "write"`). The driver script needs the envelope that `repo run` issues (checked: without it, it stops with "Original parent Script process invocation required"), so the command is `repo run workspace:components -- describe …`: one graph planning for all 48 instead of one per plugin (the measured 25 minutes under memory contention, blocker `g1-m14-387`).

`native-models.mjs publish` does exactly that for the plugins whose published model is missing or stale (`readComponentSourceVerdictV1`), stops its own process group below 7 GiB free, and can be repeated after an interruption. The driver owns and cleans its intermediates; the script deletes nothing in that store. `publish` compiles in the repository's store, so running `descriptors` first would compile everything twice.

## Committed descriptors (`🔣️.json`, `🛂️.descriptor.semio`)

- `publish` writes them for every selected plugin.
- `native-models.mjs descriptors [plugin …]` does it without models: plain Cargo with the arguments and profile selectors above (`native-cargo.sh`), the repository's emitter binary, `verifySemanticDescriptorPairBytesV1`, `settleComponentDescriptorV1(…, 'write')`. It removes each component wasm after use. It covers editor plugins only.
- The stale ones are `wfc` and `procedural`: they still declare `artifact-pack-base64` (report E). Command: `<bun> native-models.mjs descriptors wfc procedural` — note that with feature unification `selected`, a two-plugin selection compiles its own unit set.

## Measurements (no compilation was run)

| What | Value |
|---|---|
| `plan` | 26 s; 48 plugins, 0 current (Note is stale too) |
| Passes | lean LTO off 22, thin LTO 24, `remodel` 1, `✏️s` playbook extension 1 |
| Compile units (`units`, 120 s) | 3,591 + 2,342 + 953 + 35 = 6,921 distinct |
| Published model | about 148 MB (Note), 6.6 GiB for 48; a superseded generation may be kept too |
| Free disk during this work | between 5.1 and 21.5 GiB (other agents) |
| `.cache/native-mcp/b` / `.cache/b/r/m` | 26 GiB / 15 GiB |

Not measured: wasm intermediate size (no wasm32 rlibs exist in either store), link time per component, emitter run time.

## Third round: built from the frozen copy

This replaces the second round's commands and lockfile notes. No Cargo build was run.

- `native-models.mjs` takes manifests, lockfiles, aggregates, WIT, the plugin catalog, the emitter source and every Rust file from `.cache/native-mcp/src` (`MODEL_SOURCE`), with `CARGO_HOME=.cache/native-mcp/home`. The repository modules the script calls itself are read from the live tree, because the copy holds TypeScript and schemas of different times (`snapshot-rebase` TypeScript needs `Messages`, its copied schema has none).
- It sets `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT` to the live checkout, the repository's own variable for a source snapshot, so stores, leases and capacity are the live ones. Models are published below the live `.cache/b/p/m`, where the gateway reads them.
- Earlier rounds computed the wrong store directory (`.cache/b/p` instead of `.cache/b/p/m`), so every model showed as missing. Fixed. Note is now reported `stale` against the copy.
- Descriptors and generated catalog files are written in the copy and mirrored to the live tree, unless the live file changed meanwhile (then listed under `mirror.conflicts` in `models.json`).
- The script brings the copy's lockfiles up to date offline before it builds. A `freeze.py` refresh replaces them with live ones again (seen at 20:59 for `🌎️hub` and `🧰️framework`). Live files were not touched in this round.
- `missing` lists what has no current model or no descriptor built from the current copy.

### Publishing models: blocked by two things, neither one worked around

`publish` runs the repository's driver (`repo run workspace:components`) inside the copy. It refuses to start until:

1. `freeze.py` `FILES` also lists `.gitignore`, `.nxignore`, `.mcp.json`, `bun.lock`, `📜️script.ts`, `🟦️.ts`, `🔒️dependencies.json`, `.🧬semio/🦑️repo/📋️config.toml`.
2. The copy is a git checkout of its own (`git -C .cache/native-mcp/src init`). The build graph takes its file list from `git ls-files` (`library/⚡️caching/🕸️graph/🔏️seal/📥️membership/🟦️.ts:24`); inside the live checkout's ignored `.cache` that list is empty. This was not run: it is a git operation and needs the user's decision.

Even then the route is untested: `repo run` in the copy executes the copy's TypeScript, which must be consistent (`freeze.py` only checks `.rs` and `.toml` for missing files), and it may want tools or a graph of its own. The first `publish stdio-media` is the test. A managed checkout snapshot (`--snapshot-root`) is not an alternative: it is captured from the live tree.

A missing module `📡️replication/🎮️mutation/🖼️image-reference/🟦️.ts` stopped the script for a while; it arrived in the live tree during the work. `missing-imports.mjs <root>` lists such gaps.

### Checks (no build)

- `dry-run`: lockfiles of all five workspaces match, 15 groups, 48 models, `descriptors route: READY`, `publish route: NOT READY` (the two points above).
- `units stdio-media`: Cargo accepts the pass arguments on the copy, 788 compile units.
- `descriptors stdio-media` against a stub `repo`: runs to the end, records `compile failed` (nothing was compiled); `models.json` restored.
- Never executed: `publish`, a real `descriptors`, the mirroring of changed files.

### Disk and time

- Free: 29.5 GiB, floor 7 GiB. Models need about 6.6 GiB (48 × 148 MB, measured on Note).
- `publish` compiles in the live rust store `.cache/b/r`; the script cannot prune it. `descriptors` compiles in `.cache/native-mcp/models` and removes each finished pass; a pass stopped by the disk guard keeps its build folder for the rerun.
- Build time is not measured: no wasm32 component build has run here.

### Commands

```
cd /Users/ueli/Documents/semio
B="$PWD/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
M="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR/native-models.mjs"
"$B" "$M" dry-run
"$B" "$M" publish stdio-media      # models; after the two points above
"$B" "$M" publish
"$B" "$M" descriptors stdio-media  # descriptors only; works today
"$B" "$M" descriptors
"$B" "$M" missing
```

## Fourth round: the publish route up to graph planning (replaces "blocked by two things" above)

The copy now has its own git index, and `freeze.py` copies the listed files. `repo run workspace:components --dry-run -- describe stdio-media --profile prototype --facet model` was run inside the copy (peak 1.65 GB, memory-capped). No Cargo build.

**Result: not ready.** It passes the Cargo manifest check, the import check (4,834 files) and the kernel snapshots, starts the graph service, and stops there: `Case-sensitive host filesystem required for a directory partition` (fault `21d6df69` in the copy's `.cache/f/faults`). This Mac has no funded case-sensitive compiler lane, for the copy or for the live checkout (`repositoryAdoptableDarwinCompilerPlacementV1` is false for both; the live `.cache/f/faults` hold the same refusal from 18 December). The repository's own hint: run `repo tools setup all` once, which creates the case-sensitive disk images. That changes the host and was not run; it needs the user. Whether a plan succeeds afterwards is untested.

Fixed on the way:

- `.storybook` was missing from the copy (copied by hand into it). `freeze.py` `TREES` needs `.storybook`.
- `freeze.py`'s as-of cut kept old versions of two tooling schemas whose TypeScript is current: `🏗️native-build/🔀️snapshot-rebase/🧬️schema/🔣️.json` and `📸️checkout-snapshot/🔒️lock-settle/🧬️schema/🔣️.json` (copied by hand). It should not hold back `.ts`, `.mjs` or `.json` under `🦑️repo` and `🏃️process`.
- The copy's `node_modules` was one link to the live one, so every `@semio-tech/*` package resolved into the live tree. `native-models.mjs prepare` now gives the copy its own `node_modules` (109 directories) with workspace links pointing into the copy, then runs `git add -N .`. `publish` does both before each graph read. `freeze.py` keeps it (it only creates the link when nothing is there).

`dry-run` now reports the missing lane under `publish route`. `descriptors route: READY` is unchanged.

## Fifth round: creating the compiler lane (not created)

- **Where it goes:** not below `.cache`. The lane is `~/.l/3f08/x/p` (16.0 GiB) plus `~/.l/3f08/x/p-16c1dec9` (15.9 GiB), the checkout's short root, the same for live checkout and copy (quoted with `repositoryFundedDarwinCompilerPlacementV1`, a read). The images are sparse, but builds may fill the 15.9 GiB: from 26 GiB free that leaves 10 GiB, below the 12 GiB wanted, before 6.6 GiB of models.
- **No small command creates it:** `tools setup toolchains rust` has no birth authority. `cache gc --dry-run` (live) ends before the birth step. `repo cargo … metadata` (copy) stops: the copy's path has 49 characters, the in-checkout fallback allows 36, "provision the case-sensitive compiler partition". `repo run` fails at the graph service first.
- **`tools setup all` was not run.** It downloads `wasm-pack` 0.15.0, `wasm-bindgen` 0.2.129 and `trunk` 0.21.14 (sizes not measured; `repo tools verify`, 27 of 30 pins fine) and, with a lane present, quarantines and removes the anchor-less live compiler store `.cache/b/r` (`observeOriginalCompilerCaseV1` says `orphaned`; 1.7 GiB with cargo home and unit caches others are using) and its `-stranded` siblings (`🌱️birth/♻️retire/🟦️.ts`).
- **Side effect to know about:** `repo cargo` run inside the copy found that the installed `repo` does not match the copy's contract and started `repo run repo-mcp:install` in the background, which would replace `~/.local/bin/repo` with a build of the frozen copy. I stopped it (PID 56759). Its attempts had all ended with exit 75 (no memory) and `~/.local/bin/repo` is unchanged (21 December). Do not run `repo` build commands with the copy as working directory; `publish` does exactly that and must not be run as it stands.

## Sixth round: local test build (`local`)

The Rust gateway reads an unreceipted location manifest from `SEMIO_MCP_COMPONENT_MODELS` (`🌉️mcp/🏠️workspace/🧭️plugin-paths-and-descriptor`). It checks layout, file names, plugin id, crate path, build mode and the actor image hash; it has no receipt or publication check, so a local build needs no imitation of one.

```
NATIVE_FIRST=1 bun <T>/native-models.mjs local stdio-media
NATIVE_FIRST=1 bun <T>/native-models.mjs local note
NATIVE_FIRST=1 bun <T>/native-models.mjs local
node <T>/all-editors.mjs --gateway .cache/native-mcp/t/debug/semio-os-mcp --models .cache/native-mcp/local-models/location.local-test.json [plugin …]
```

- Builds go through `native-cargo.sh` (queue, 2 jobs, 3072 MB); `NATIVE_FIRST=1` is required.
- Per plugin: `.cache/native-mcp/local-models/<plugin>/` holds component, descriptor pair, actor image, `local-test-build.json` (label: local test build, no receipt) and a one-plugin `location.local-test.json`. The manifest one level up lists every model of the current source. The label is a sidecar because the gateway rejects unknown manifest fields.
- Nothing is written below `.cache/b/p`. Changed descriptors are mirrored to the live tree. All 48 committed editor descriptors name app channel 25 while the source is at 26, so all are expected to be rewritten.
- Resumable by source stamp; a plugin that fails is recorded in `🗑️generated/H/models.json` and the rest continue; after each pass the build folder and wasm outputs are pruned, so shared dependencies compile again in the next pass.
- Checked without compiling: `local note` twice against a stub Cargo and stub emitter, with descriptor verification and settling stubbed (second run skips). The manifest for 48 models is about 20.3 KB of the 24,000 allowed, longest root 170 units of 224. Not checked: a real compile, actor image preparation, a real emitter pair, the gateway loading a model.
- Not measured: compile time, size of one pass's build folder, actor image size. Components alone were about 148 MB each when published (6.6 GiB for 48), against about 24 GiB free and a floor of 7 GiB.

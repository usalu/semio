# Shortest path to a static Architect build (2026-12-27, about 12:40 CET)

## Result

Three steps, all `prototype`, without the Play graph, `publish-pages.ts` or `build-standalone:release`:

1. `components describe architect --profile prototype --facet browser`
2. `dev browser-build architect prototype`
3. `static-site programming <dist> <checkout>`

No step consumes the `.wasm` from the running `repo cargo build`. The component driver compiles in its own run and takes reuse only from its own product store (`…/🧩️driver-stages/🟦️.ts:342-343`). Both use the compiler store `.cache/b/r/m` (lane `u/l/pb592d`), so dependency units may be reused (INFERRED).

This route builds the Architect OS shell (variant entry `✏️s/🧑‍💻dev/🎭️variants/🏛️architect`), not the Play landing shell. It is a prototype build, not a release: large, uncompressed, never browser-verified.

## Commands (repository root, one at a time)

Check `memory_pressure` and `sysctl vm.swapusage` before each.

### 1. Component, descriptor, jco, bridge, receipt (NOT RUN; only its usage text was run)

```
SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype repo components describe architect --profile prototype --facet browser
```

- Inputs: live tree; `🌎️hub/🧩️compositions/🏛️architect/🧩️component/📦️packages/🦀️rust/Cargo.toml`; descriptor emitter and native transpiler (rebuilt by the driver if stale); browser support (published by the command).
- Writes: the committed pair `🧩️component/🔣️.json` and `🛂️.descriptor.semio` (channel 25 to 28), and `.cache/b/p/m/browser/prototype/modules/🏛️architect/` with `semio_hub_architect_component.js`, `.core.wasm`, `.core2.wasm`, `.core3.wasm`, `🌉️bridge.js`, `🧾️receipt.json`, descriptor files.
- Cost: not measured. Heavy (Rust compile of the component, then jco and optimisation).
- Use `describe`, not `components iterate` or `component --manifest`: in prototype those describe as `local` (`closure/🟦️.ts`, `componentClosureRunV1`), which leaves the committed pair stale, so the catalog keeps withholding Architect.
- `--facet browser` is required; the default is `model` (`component-stage/🟦️.ts:189`).
- `dev browser-describe architect` is release-only (`🌐️browser-describe/🟦️.ts:13`). Do not use it here.
- `--snapshot-sources` is optional: slower, but immune to concurrent edits.

### 2. Catalog, session, Vite bundle (NOT RUN)

```
SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype SEMIO_SITE_ENGINES=surface,editor,graph repo dev browser-build architect prototype
```

- Does, in order: refreshes the S catalog if stale, stages the Architect playground session, links the browser entry, runs Vite (`🎛️commands/🛠️dev/🟦️.ts:63-92`, `🚚️distribution/📜️script.ts:47-90`). Sets `SEMIO_PLUGIN=architect` itself.
- Inputs: step 1 modules; prototype engines, fonts and canvas assets (present, below).
- Writes: `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📤️distribution/prototype/` (path derived from code; does not exist yet). `emptyOutDir` is false, so remove leftovers before a rebuild.
- `SEMIO_SITE_ENGINES` drops Flow (puzzle is already outside the `renderer` facet). That Architect needs no Flow comes from the earlier `standalone-engine-selection.md`. If Vite or the browser refuses, omit the variable; Flow prototype is staged too.
- Cost: not measured. Vite over several thousand modules, memory heavy.

### 3. Pack and transactional install (NOT RUN)

```
SEMIO_LANGUAGE=en repo ./🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts static-site programming \
  "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📤️distribution/prototype" ../programming.semio-tech.com --dry-run
```

Then the same without `--dry-run`. The `repo <script>` form is the one `publish-pages.ts` uses (`installer`).

- Needs `index.html` with a module script, and in the Architect module folder the descriptor, bridge, receipt, JS and three cores (`🎛️sites/🔣️.json`, `programming`).
- Splits files above 20 MiB (`📦️pack/🟦️.ts:25`); limits are 100 MB per file, 1 GB total (`📏️rules/🔣️.json`).
- `CNAME` (content matches) and `README.md` survive: unowned files are not removed, and a built `CNAME` is excluded from the write list. A built `README.md` is refused.
- `--verify-with <ticket>/verify-programming-proof.ts` adds the Chromium gate; omit for the minimum. To serve locally: `static-site serve <dir> 8799`.
- Cost: not measured; far lighter than steps 1 and 2.

## Present (verified on disk)

All under `.cache/b/p/m`:

| Item | Path |
| --- | --- |
| Surface, Editor, NodeGraph, Flow prototype wasm with artifact receipts | `c/5e66…4511/browser/prototype/wasm-packages/` (built today 05:10 to 09:21) |
| Flow browser package | `c/5e66…4511/browser/prototype/flow/` |
| Fonts | `infinite/prototype/fonts` |
| Canvas runtime assets (4 port, 3 guest) | `canvas/prototype/` |
| preview2 shim, shard | `browser/prototype/modules/{🪞️vendor,🧵️shard}` |
| Descriptor emitter (today 08:48), native transpiler (25 Dec) | `browser/prototype/tools/` (freshness is rechecked by the driver) |
| Proof the prototype component route completes | `browser/prototype/modules/🌊️flow` and others, built 26 Dec |

## Missing

- `browser/prototype/modules/🏛️architect` (step 1).
- Current descriptor: committed one is channel 25, host is 28 (`🧾️app-channel/🔢️request-sequence/🟦️.ts:15`).
- Catalog row: `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🎠️playgrounds.json` is `[]` (step 2 regenerates).
- Playground session and distribution folder (step 2).
- No other wasm is needed. The React renderer is selected, so no wgpu build.

## Prototype acceptance per step (from code)

1. Yes. `--profile` must equal the build mode (`closure/🟦️.ts`, `componentsDescribePlanV1`); the mode defaults to `prototype` (`🏗️build/📥️caller/🟦️.ts`). Write mode has no profile restriction (`component-stage/🟦️.ts:142-151`).
2. Yes (`distributionSelectionV1`). Module receipts must match the build profile (`🚚️distribution/🔌️components/🟦️.ts`), so steps 1 and 2 must both be prototype.
3. Yes. No profile check in pack or installer; it scans content and size only.

## Risks and blockers

- Channel: without step 1 writing the pair, step 2 stops with "Selected playground requires current compiled descriptors" (`🛠️dev/🟦️.ts:82`).
- Size: the Flow prototype core is 350 MB. A similar Architect core plus engines (126 MB for Flow alone) could approach the 1 GB limit (`📏️rules/🔣️.json:3`) and will load slowly. No gzip without a `site` in the contribution (`🚚️distribution/🔌️components/🟦️.ts`, `gzipSiteCoresV1`).
- Privacy scan: absolute `/Users/...` paths are refused (`📏️rules/🔣️.json`). The existing prototype Flow core and engine wasm have no match (checked). The Vite bundle is unchecked; the Vite config passes a `/@fs/<absolute>` browser entry (variant `🌐️vite/🟦️.ts`), so read the dry-run findings. Do not edit the rules to pass.
- Step 1 compiles from the shared live tree. Earlier runs failed on missing sources during concurrent landings.
- `static-site programming` is versioned: the pack rewrites asset URLs under `/r/<id>`. Never exercised for this dev distribution, so open the served result before installing.
- Variant entry has no `site`, so the build is not in static-safe mode (`distributionStaticSiteV1`). The pack is expected to cope (INFERRED).
- Release fallback is much longer: no release engines, fonts or Architect module exist.

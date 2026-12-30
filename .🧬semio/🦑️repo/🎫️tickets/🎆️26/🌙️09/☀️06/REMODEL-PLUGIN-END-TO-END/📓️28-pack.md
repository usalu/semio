# 📦 28 pack: plain-Cargo component to audited site candidate

## Command

```sh
T="<this ticket folder>"
sh "$T/🐍️native-site.sh"                       # default component ~/.rb/t/native/t/wasm32-wasip2/release/semio_hub_remodel_component.wasm
sh "$T/🐍️native-site.sh" /path/to/component.wasm
```

Variables: `SEMIO_REMODEL_STAGES="module site"` (run either), `SEMIO_REMODEL_SOURCE_ROOT` (default `~/.rb/rc-bdc1`), `SEMIO_REMODEL_RUN_DIR` (default `T/🗑️generated/28/pack`), `SEMIO_REMODEL_TRANSPILED=<dir>` (proof mode, no raw component), `BINARYEN_CORES` (default 4).

Outputs in the run folder: `modules/📸️remodel`, `modules/core.sha256`, `modules/🧾️ticket-build.json`, `candidate/`, `asset-audit.json`.

## Stages

1. module (`📜️native-module.ts`, holds `native-turn.lock`): the release source's `transpilePluginComponentModulesAsync` (native jco 1:1), `optimizePluginCoreModuleAsync` (binaryen 130 native, size policy `-Oz`), `hostShimSource`, preview2 import rewrite, `describe()` probe of the transpiled component under node JSPI, `finalizePluginDescriptor`, `pluginComponentBridgeSource`, receipt, sources, transpile receipt, `.semio-artifact.json`.
2. site: `🐍️release-build-1226.sh --bundle-only` (web overlays, `site-build.sh`, worker regeneration, pack, publish), then `📜️audit-remodel-pages.ts`. `📜️vite-private-modules-config.mjs` swaps only the Remodel module root to the private folder.

Small changes to existing scripts: `release-build-1226.sh` accepts `SEMIO_REMODEL_TICKET_SOURCE_ROOT` as renderer source without the official provenance probe; `site-build.sh` accepts `SEMIO_REMODEL_VITE_CONFIG`.

## Descriptor

The descriptor is what the component itself answers to `describe()`, so it cannot disagree with the component. The script stops if the probe fails, the plugin id differs or the pack is not canonical, and prints whether it differs from the shared release module. `--expect-descriptor` of `📜️native-module.ts` additionally compares with a given pack.

## Difference from the official route

- No `repo` component driver: no leases, stage cache, offload, unit provenance or browser receipt under `.r/`.
- `🧾️receipt.json` is a ticket build receipt. Raw and core bytes, descriptor, toolchain are measured; `sourceTreeDigest` covers the in-source-root files of Cargo's `.d` file (not the official unit observation); `provenanceSha256` is the digest of `🧾️ticket-build.json`, not a Merkle root of units. The browser reads only pluginId, packageId and wasmSha256 from it. Do not treat it as release evidence.
- `release-passed.json` is not produced, so the installer refuses this candidate until the verification run passes.
- No `folder-guest-probe.ts` provenance check.
- Shard worker source, preview2 vendor, fonts and canvas assets come from the existing shared release products, not rebuilt.
- The private Vite config selects the module; the official config reads the shared modules folder.

## Measured

- Cargo release keeps the `name` section: the linked component is 310,419,077 bytes and exceeds the optimizer bound (256 MiB). The script strips debug and name sections with the repo's `stripWasmDebugSectionsV1(bytes, true)` first (166,322,723 bytes). The receipt names these stripped bytes; `🧾️ticket-build.json` also records the linked ones.
- The optimized core is 119,356,428 bytes against 102,446,123 for 8fee71. Whether this is source growth or compiler profile settings of the official driver is not determined.

### Proof on 8fee71

The raw 8fee71 component is no longer on disk, so the proof started from its cached transpile stage (transpile itself was not rerun).

- All three optimized cores equal the existing release transpile receipt (main core `d31ee576…`), with the same wasm-opt binary and arguments.
- The `describe()` probe answers the shared release module's descriptor byte for byte.
- Candidate: `🧾️packed.json` and `🔌️plugin-modules` identical to `candidate-1227-native-8fee71-transfer-progress`; audit 0 findings. The only file list difference is 10 extra `renderer-modules/` font and icon files: the shared canvas runtime assets were published (27 Dec 14:10) after that candidate was built.

### New component (native build 2)

| Step | Time |
| --- | --- |
| cargo (`native-build-2.log`) | 12 min 35 s |
| module stage (wasm-opt 277 s, `BINARYEN_CORES=3`) | 290 s, peak RSS 4.03 GB |
| site stage (measured on 8fee71) | 120 s, peak RSS 1.7 GB |

- Candidate: `T/🗑️generated/28/pack/candidate` (112 MB, 1,206 files, audit 0 findings). The next site run replaces it.
- Core `0cb928637f8c86cc22aae6beced103e74e030d5e65211215a82cb537c3a42b63`, descriptor `be807ef7…`.
- The descriptor differs from 8fee71 in 12 values (no keys added or removed); those inspected are `inPalette` true to false on editor actions.
- No component source under R was newer than the component at packaging time.
- The first wasm-opt run on the new core (`BINARYEN_CORES=4`) got `SIGKILL` from outside after about 200 s, sender unknown; swap was 4.6 of 5 GB used. The rerun passed. Peak memory is at the 4 GB limit.
- Not verified: the candidate was not loaded in a browser. The web shell's generated plugin catalog in `~/.rb/pg` was not regenerated.

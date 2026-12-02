# s Boot Closure and Staged Modules

Read-only inspection of the live generated catalog and browser prototype product root. The root playground calls `playgroundComponentClosureV1(variant, "boot")`, which passes the selected plugin as `appScoped: true` to the repository's `runtimeComponentClosure`. Evaluated against `🔌️plugins.json`, the exact current boot closure for `s` is **space** only. The full host session closure contains all 73 currently deployed catalog components; this is broader than the boot set. The current GIS app closure is **gis, stdio**. The generated catalog does not yet include a `stdio-text` row; the split publication is still in progress, so recalculate after refresh.

Prototype modules root `.cache/b/p/m/browser/prototype/modules` contains only `🌍️gis`, shard and vendor. `🪐️space`, `🗄️stdio` and `🗄️stdio-text` are absent. Therefore the shell must build or stage its Space host even after Stdio becomes reusable. The GIS module has its descriptor, bridge, marker and component receipt, but lacks `🧾️sources.json`; the current source-verdict code classifies a receipt with missing source list as `unattested/sources-missing`, so it is not `prepared` under the normal activation rule. This is a structural finding, not a claim that the staged Wasm is invalid. The Preview2 vendor marker and shard worker exist. A prior `sessions/s` publication exists, but `runtime/react/s` is absent and its 74-row plugin inventory contains an older Remodel row; session refresh and activation are expected.

For the requested journey, minimum relevant work is: validate and stage Space as the boot host; publish matching current GIS and Stdio components/receipts (including source attestation); refresh catalog/session and activate/serve the s runtime. The launcher can report and exclude other unprepared catalog components, but the GIS journey specifically requires GIS and its Stdio dependency. Renderer assets, fonts, and generated-input freshness may independently trigger their owned producers; their full freshness was not established by this inspection.

## Space cache and admission

Local component run outputs, describe and transpile stage caches, published entries, and prototype and release browser module roots contained no Space component and matching descriptor. The normal shell launcher calls `ensureBootComponents`, then `preparePlaygroundModels` and `buildComponentClosureV1`, which is the supported path to reuse matching cached work or build and attest the missing boot component. No manual artifact copying was performed.

A capacity sample reported 3,495 MB available, −657 MB spare, an enforced critical memory guard, and a Cargo growth request waiting. Shell startup was held to avoid competing with the active Stdio build. This sample does not establish whether a remote cache has a reusable Space artifact; the managed build must decide that from its keys and provenance.

## Lazy publication

The development activation runtime calls `buildComponentClosureV1` for the requested plugin, then `publishOne` writes source freshness and activation receipt for that requested plugin. Both the activation route and prefetch skip modules with an existing bridge. The existing GIS bridge has previously been observed without its source freshness list, so this path does not guarantee its attestation. A normal GIS2D or GIS3D prototype launch prepares the GIS and Stdio boot closure through the managed driver; then the shell should refresh its session catalog and activation before browser acceptance. No intermediate artifacts were copied.

## Shared module versus serve receipt

After core describe completed, `stagedComponentFacts` against `.cache/b/p/m/browser/prototype/modules` found Stdio published with its matching descriptor, bridge, marker, component receipt, and source list. Its source verdict was `stale` with 11 changed live framework sources; GIS remained `unattested/sources-missing`. This shared source module publication is distinct from a launched `s` serve-instance activation receipt. A rebuild may be needed because of source changes, not because Stdio was absent.

# Layout catalog disappearance audit

Read-only audit, 2026-12-27. No browser/build/source edits.

## Root cause

`✏️s/🧑‍💻dev/🧩️catalog/🟦️.ts` defines `composeSpecificOsCatalogV1` as:

`const all = [...PLUGIN_BUILD_TARGETS, ...EXTENSION_TARGETS]`

and then admits rows only from `all` (or its selected subset). The Layout boot entry `✏️s/🧑‍💻dev/🎭️variants/📏️layout/🚀️entry/🟦️.ts` calls `composeSpecificOsCatalogV1(...).rows` and passes those rows to `bootFrameworkOsDev`.

The current generated catalogue module `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🧩️plugins/🟦️.ts` contains:

`export const PLUGIN_BUILD_TARGETS: readonly PluginBuildTarget[] = []`  
`export const EXTENSION_TARGETS: readonly PluginBuildTarget[] = []`

It does contain `layout` in `COMPONENT_MODULE_DIRECTORIES`, but that directory map is not used by `composeSpecificOsCatalogV1` to produce catalog rows. Thus the browser can fetch every asset while the boot catalog has no Layout target; the resulting `plugin-catalog-invalid: selected variant layout is absent` is expected.

The generated receipt diagnostics independently identify Layout as stale-channel (`descriptorChannel: 27`, `hostChannel: 28`) in `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🩺️diagnostics.json`. This explains why target rows were filtered/omitted during catalogue generation while the module-directory inventory still retained `layout`.

## Narrow owner/fix

The owner is catalogue generation/population of `PLUGIN_BUILD_TARGETS` (not HTTP assets or the Layout boot entry). Regenerate/admit the Layout descriptor at the current host channel, then verify the generated plugin module contains a concrete `PLUGIN_BUILD_TARGETS` Layout row before rebuilding the static candidate. Do not patch the boot to synthesize a row from `COMPONENT_MODULE_DIRECTORIES`; that map lacks the descriptor, wasm, capabilities, and contribution fields required by `admitPluginCatalogV1`.

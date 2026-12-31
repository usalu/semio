# Route projection admission

A targeted invocation of `parseCompiledComponentOwnerV1` for the fixture’s `stdio-mesh` component returned `StaleChannelDescriptorError`: the compiled descriptor declares app channel 28, while the host requires 29. The descriptor is read from the component producer root by `readDescriptorJson`; it fails channel admission before contribution projection. This observation is from the current local descriptor and is not evidence about a future release build.

The test calls `renderCatalogFiles(..., "exclude")`. `generatePluginRegistryReport` catches stale descriptors and withholds their entries, while `projectPlaygroundRegistryV1` constructs `projection.playgrounds` only from admitted entries. `renderCatalogFiles` separately adds withheld source playgrounds to `catalogPlaygrounds` and `🚀️playgrounds.json`; it does not add them to the returned `playgrounds`. Consequently `find` returns undefined at line 107, yielding the assertion failure on line 108. The source contribution and its standalone loader are not the failing admission.

Relevant owners: `📇️registry/🔎️discovery/🟦️.ts:273–285,347–352,395–428`, `📇️registry/🧬️schema/🟦️.ts:39–41`, and `📇️registry/📽️projection/🟦️.ts:320–340`. No duplicate test suite was run and no product source was changed.

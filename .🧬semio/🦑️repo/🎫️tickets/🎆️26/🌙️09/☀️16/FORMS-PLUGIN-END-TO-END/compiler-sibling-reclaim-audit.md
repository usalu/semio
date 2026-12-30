# Compiler sibling reclaim audit

On the active compiler image at `/Users/ueli/.l/3f08/x/p-16c1dec9/m`, `repo cache gc --area=cargo-store --dry-run --reclaim=96MiB --language=en` (run `20261228T095318682Z-15399-48dew8`) found zero eligible entries and zero reclaimable bytes. It reported one held active lane, two held and three kept component runs, and no superseded published outputs. Cargo-store and unit-cache share the same image reclamation path in the cache-gc command.

`repo cache gc --area=cargo-home --dry-run --reclaim=96MiB --language=en` (run `20261228T095341828Z-16370-cal27g`) explicitly left cargo-home to Cargo and found zero entries and zero bytes. This does not establish that the registry is safe to remove.

The descriptor cache owner has `retireRustUnitDescriptorCacheV3` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/📦️units/📥️descriptor/💾️cache/📂️files/🟦️.ts`. Descriptor publication invokes it with a complete working set under an exclusive namespace lease; its catalog selects inactive victims. No standalone owner dry-run or external capture cleanup command was identified. The apparent sizes of the release and prototype captures therefore do not establish eligible physical reclaim, especially with hard-linked content. No storage or active job was changed.

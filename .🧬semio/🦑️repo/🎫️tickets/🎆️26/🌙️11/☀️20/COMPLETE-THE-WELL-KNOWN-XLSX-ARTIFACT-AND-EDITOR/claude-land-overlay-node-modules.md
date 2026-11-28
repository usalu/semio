# Overlay node_modules wrote absolute workspace links into the shared dependency store

## Root cause (reproduced)
`landBindDependenciesV1` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🔬️gates/🟦️.ts`) built the overlay `node_modules` with `mkdirSync(target,{recursive:true})` and then created one link per entry of the live generation, mapping workspace packages from the live root to the overlay root. When `~/.l/<lane>/node_modules` was already a symlink to the shared generation (a cloned link, or one a dependency install left), `mkdirSync` succeeded on the link and every `symlinkSync` wrote THROUGH it into the shared store. Any workspace link missing there (e.g. after an install cleaned it) was recreated as `/Users/ueli/.l/<lane>/...`, which broke the main checkout (`Selected compile source escapes workspace`).
The dependency generation key itself is already root-specific: `javascriptDependencyInputsV1` hashes `sourceRoot=resolve(workspace,scope)` (💾️storage/🟦️.ts line 177), and the install-side workspace links (`publishJavascriptDependencyExportsDescriptorV1`) use that same root, so an install from a second root addresses its own generation and cannot hit the first root's. The only cross-root write path was the land overlay binding.

## Fix
`landBindDependenciesV1` now unlinks a link found at `overlay/node_modules` before creating the real folder, so it never follows a link into a shared store. Docstring updated.

## Test
`🚉️land/🧪️tests/🟦️.ts`: "binding a second root never alters the links of the generation the live checkout shares, even when the overlay already holds a link at node_modules". Overlay `node_modules` is a symlink to the shared generation, a workspace link is missing from it; after binding, the generation links are unchanged and the overlay holds a real folder. Verified red without the fix (34 pass, 1 fail), green with it (35 pass, 0 fail) via `repo test-file`.

## Files changed
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🔬️gates/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧪️tests/🟦️.ts

Not touched: ~/.l/hpilot (its `node_modules` link stays until the next land rebinds it; with the fix that rebinding replaces it with a real folder). Not exercised: the unproven alternative that a machine-state directory (`SEMIO_MACHINE_STATE_DIRECTORY`) shared the store between roots; the generation key stays per root either way.

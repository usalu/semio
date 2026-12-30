# Browser document listing ownership

`ShellHost` passes its current browser folder and path to `BrowserDocumentsV1`. Delayed asynchronous reads were not scoped to the current folder and path: a previous listing could replace the new listing, and a previous availability failure could mark a new folder unavailable. This could expose a previous folder's document in the reopen control or hide controls for the current folder. The listing is path-scoped; this finding does not establish document-byte corruption.

The component now associates a listing with its current folder/path owner, ignores completed reads for an inactive owner, and accepts only its newest refresh. Its availability probe ignores completions after its effect is cleaned up. The former listing is hidden immediately when the owner changes.

The existing React component suite supplies deferred folder reads; accessible control names are checked with `dom-accessibility-api`. The delayed old listing regression failed before the fix (run `20261227T073110879Z-95119-blpl4t`), as did the old availability failure regression (run `20261227T073445832Z-25024-sznpqr`). The complete suite passes 16 tests after the fixes (run `20261227T073641595Z-40779-aqq8mr`). It also covers pending replacement and reversed refresh order. `repo limits` passed for both changed files.

Focused command, from the workspace root:

```sh
repo tools exec --light bun -- node_modules/vitest/vitest.mjs run --config '/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️06/☀️08/PROCEDURAL-FEATURE-COMPLETE/browser-docs-vitest.config.ts' --root '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗃️browser-documents/🧪️tests/🧩️component'
```

The test demonstrates the race when the mounted component receives a different folder/path; it does not demonstrate which Procedural navigation paths retain that component, nor does it test a real browser storage backend, native editor mounting, variant navigation, or short disconnect recovery. A live pages-smoke acceptance run remains necessary for those behaviors.

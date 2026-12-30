# Prepared Layout catalogue preflight

Read-only audit, 2026-12-27. No browser/build/source edits.

## Captured candidate identity

Run `20261227T072503624Z-80676-cjtoly` retained host digest `5a128737be5888ac41ba25b8896e1ddcee7a875d1a9baaea99a81e5bee6e7e5e`, from Vite output:

`.cache/b/p/m/vite/release/782893b4e15ce45f/out`

Run `20261227T072513872Z-81298-s5ga42` published `🗑️generated/cv-5a12` with 214 files / 70,960,097 bytes. The candidate contains a valid Layout descriptor, receipt and sources under `/🔌️plugin-modules/📏️layout/`; its release receipt is profile `release`, target `wasm32-wasip2`, and semantic descriptor digest `9499f80b...`.

## Remaining boot blocker

The candidate’s `assets/entry-DE0RHPjd.js` still contains the old generic catalogue path: it has no `preparedAppBootCatalogV1`, `Prepared browser session required`, or `Prepared session does not match app variant` strings. It contains the Layout variant metadata and the directory inventory, but not a prepared target/session catalogue. The old failure is therefore expected even though all 214 HTTP assets pass: the strict entry change was not part of this captured Vite session.

The current Layout source entry now imports virtual `PLAYGROUND_SESSION`, `virtual:semio-playground-plugins`, and `virtual:semio-playground-variants`, then calls `preparedAppBootCatalogV1`. A new Vite capture must be made after that source is admitted; replacing files inside `cv-5a12` cannot retrofit the virtual modules or their session data.

## Exact session compatibility gates

`preparedAppBootCatalogV1` requires exactly one `layout` playground; session `variant === "layout"`, `hostMode === false`, `registryPluginId === "layout"`, and `defaultAppId === playground.app`. Every session guest must match a descriptor’s dependency/contribution/consumption/activation arrays and use the canonical route:

`/🔌️plugin-modules/<declared-directory>/🌉️bridge.js`

For Layout the declared directory is `📏️layout`. The function also rejects missing descriptor/guest pairs, duplicate identities, and guests outside the selected app dependency closure. The stale-channel diagnostic remains relevant to session generation (Layout descriptor channel 27 vs host channel 28): the prepared session must be generated from the managed descriptor/catalogue at the current host channel, not from the empty generic arrays or a stale installed host.

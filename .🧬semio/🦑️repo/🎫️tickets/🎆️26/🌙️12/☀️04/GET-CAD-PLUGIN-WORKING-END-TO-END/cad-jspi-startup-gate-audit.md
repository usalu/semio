# CAD startup gate for missing JSPI

Scope: read-only source and installed-candidate audit. No browser, build, or product edits.

## Verified path

The installed candidate at `/Users/ueli/Documents/cad.semio-tech.com/index.html` is release `3c5f0a81d422`. Its inlined pre-bundle boot script names `requirements:["webassembly","jspi","workers","decompression","secure-context"]`. The published startup therefore checks JSPI before the app normal ready marker. The generic authored probe in `🧰️framework/🔨️modules/🚥️boot-progress/🟦️.ts` requires both `WebAssembly.Suspending` and `WebAssembly.promising` to be functions; the shard client independently asserts the same capability before spawning workers and uses fault code `plugin.runtime.jspi-unavailable` (`🧰️framework/🔨️modules/🎭️actor/📮️shard-client/💓️heartbeat/🟦️.ts`).

When a requirement is absent, boot creates a full-page `role=alert` overlay and lists the missing feature in localized text. The English/German copy advises using a current Chrome or Edge. This branch has no link or button: recovery is explanatory text, not an actionable control. The separate reload button is only created on the failed-download path, not on unsupported capability.

## Existing tests and gap

`🧰️framework/🔨️modules/🚥️boot-progress/🧪️tests/🟦️.ts` has fixture cases for exact missing-feature lists, including JSPI, and checks that a JSPI boot script parses. It does not exercise the unsupported DOM branch or verify the rendered alert/recovery copy. The current installed HTML confirms the JSPI requirement is actually present in this candidate; no external-browser support claim is made here.

## Minimal future exact-candidate check

On a later exact-candidate browser pass, before navigation use an init script to remove or shadow `WebAssembly.Suspending` and `WebAssembly.promising`. Assert the startup shows a visible `role=alert` naming JSPI and leaves that unsupported alert in place (the source returns before the supported progress/ready path), preserving the full alert text in the selected offered language. Also assert the unsupported branch has no focusable recovery action, so a product decision can distinguish intentional guidance from an actionable fallback. Keep normal-capability startup in its existing smoke coverage; this is one isolated unsupported-capability case.
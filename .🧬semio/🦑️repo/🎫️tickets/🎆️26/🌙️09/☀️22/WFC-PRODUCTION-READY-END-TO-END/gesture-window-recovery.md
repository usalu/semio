# Window gesture and hover recovery

The WFC React distribution linker reported missing `gestureWindowV1` and `hoveredWindowIdV1`. Restored their exact matching function bodies from the retained repo-2 and repo-3 authored snapshots, preserving the surrounding current source. Surveyed m17 and m02 had the same current owner files without the functions; the m02 consumer matched the live consumer.

Production files:

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⌨️gesture-keys/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⌨️window-scope/🟦️.ts`

Ticket inputs: `gesture-window.test.ts` and `gesture-window.vitest.config.ts`. Before restoration both tests failed on missing exports (run `20261227T051028007Z-4612-0w4uv9`); afterward both passed (run `20261227T051224698Z-17202-lfj24h`), covering ordered active gesture selection and cleanup, and deepest hovered window selection and null. Full distribution link is being checked independently.

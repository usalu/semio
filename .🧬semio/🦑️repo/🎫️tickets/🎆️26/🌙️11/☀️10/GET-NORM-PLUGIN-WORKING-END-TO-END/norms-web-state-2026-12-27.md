# 🌳️ ~/norms-web on 27 December: the 21 shell patches plus the published shell

Nothing had to be copied. The release of 26 December was built inside `~/norms-web` itself, so the tree already holds both. Checked by reading only, no build.

## Files changed in the tree after 25 December 12:00 (37)

- `🏢️semio-tech/📕️norms`: `⚛️app.tsx`, `🪧️brand.ts`, `📜️script.ts`, `🧬️schema/🔣️.json`, `🌐️public/preview.jpg`, modules `⏳️core-download` (both files), `🔍️site-check`, `📦️assembly`, `🚨️start-failure`, `🚪️gate`, `🖼️preview` and its 15 posters.
- `🏢️semio-tech/🎡️play`: `⚛️play-card.tsx`, `🏠️play-landing.tsx`.
- `🧰️framework`: `plugin-source`, the kernel TypeScript package entry, `LayeredOverview` (pane, move, pane styles) and its geometry, the shard worker's actor loading, the transient core store.

Where a file differs from live, the live side carries later work: the channel 27 catalog projection (`⚛️app.tsx`, `🧾️site-catalog`) and the byte-count attestation of the core transfer (`📝️core-transfer-integrity.md`, written after the publication; the published assets hold no `x-semio-verified-length`). None of that is in the tree.

## The 21 patches

- All still in place. 16 reverse cleanly. `frozen`, `overview`, `shell2`, `lost-frozen` and `lost-trap-frozen` do not reverse because later patches changed the same lines; their added text is present. The two lines of `shell2` that are gone (`🪧️brand.ts`, `⚛️app.tsx`) were replaced by the release on purpose (`warmOnOverview: false`).
- The published bundle holds `whole-number-frozen` (`!Number.isInteger` in `⚛️app-CNWhjYwh.js`) and `tree-rows-frozen` (`starved`). `site-final-5` of 25 December 10:10 has tree rows but not whole numbers.

## For the next assembly

`NORM_CARGO_HOME=$HOME/norm-proof/cargo-home sh site-final.sh`. These shell changes exist only in `~/norms-web`, not in a patch: do not clone the tree again with `site-tree.sh`.

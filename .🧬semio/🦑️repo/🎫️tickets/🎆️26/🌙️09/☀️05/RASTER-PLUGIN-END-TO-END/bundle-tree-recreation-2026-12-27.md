# 🌳️ Recreating the bundle tree for the next release

The first tree (`~/.l/raster-bundle`, 14 GB with its two cache images) served the unoptimised proof only and was removed on December 27 at 17:47 CET, with `~/.l/raster-proof-failed` and `~/.l/raster-pages-proof`. Free space went from 9.4 GiB to 25 GiB. Screenshots (`🗑️generated/proof-shots/`), findings (`proof-findings-2026-12-27.md`) and every script (`site/`) are in this ticket.

Run from the live workspace root. Needs about 15 GB free at its largest.

```sh
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)

# 1. the tree: a copy-on-write clone of the frozen check copy, assets it lacks from live, no link leading back
repo tools exec --light bun -- "$T/site/bundle-tree.ts" ~/.l/raster-bundle ~/.l/raster/check

# 2. record the interface the bundle may use
cd ~/.l/raster-bundle && "$BUN" "${T#$HOME/Documents/semio/}/site/source-parity.ts" ~/.l/raster/check --record="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/site/raster-interface-digest.json"; cd -

# 3. once the release module is published: through the proof, inside the tree
RASTER_PROOF_TIME_SCALE=5 "$BUN" "$T/site/release-chain.ts" --root="$HOME/.l/raster-bundle" --inventory-source="$HOME/.l/raster/check"
```

Notes from the first run:

- `repo` refuses to run inside the tree (runtime pin), so the chain uses native bun there; Vite runs through `site/vite-direct.ts`. Start Vite, the stage and the browser under `repo capacity run` from the live root: unadmitted scripts are cancelled at 4 GB.
- The `catalog` and `session` stages mount fresh cache images over the tree's `.cache/b/{l,p}/m`; the `artifacts` stage copies the staged wasm, modules, fonts and canvas trees into them afterwards and regenerates the shard worker.
- Vite does not overwrite an earlier bundle: move `🧑‍💻dev/📤️distribution/release` aside first (the chain's `vite` stage removes it).
- The license inventory needs locks that `cargo metadata --locked` accepts. The proof skips it; a publication cannot. If the check copy's framework lock is stale, settle it before step 3.
- Before removing a tree, eject its images: `mount | grep <tree>`, then `diskutil eject <mount point>` for exactly those two; only then delete the folder.
- Not yet exercised: cloning from `~/.l/raster/check` with `bundle-tree.ts` (the first tree was cloned from a sealed snapshot by hand), and the `artifacts` stage.

## Second tree, 17:52–18:15 CET

- The check copy's root `node_modules` holds four entries only: move it aside and link the tree's `node_modules` to live's store target, then run `bundle-tree.ts <tree>` once more (it clones that store into the tree).
- Package stores live on their own volume (`.cache/b/d/m`), so `cp -c` copies them in full (9 GB, six near-identical stores). Afterwards run `"$BUN" "$T/site/clone-duplicates.ts" ~/.l/raster-bundle/.cache/b/d`: 291,706 files became APFS clones of one another, free space 13.7 → 19.7 GiB, no links.
- Checked state: `site/tree-independence.ts <tree> ~/.l/raster/check <live>`: 0 links into either, 177,884 of 177,884 source files equal to the check copy, 4 filled from live. `link` and the source audit (2,413 modules, 0 missing) pass. The 16 interface files that are newer in live are left out by decision; they come with the next build.

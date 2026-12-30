# Held Raster release procedure

The pinned c07 standalone browser component has resumed through managed incremental admission in terminal session 15954. The full-reservation attempt reached the host gate but exited 2 before compiler start. The earlier standalone attempt matched Wasm lane `p45c9f1`, target `t-ce555540` and reused all 1,136 dependencies. Confirm the resumed attempt's lane and receipts when it starts. Begin this procedure after it publishes and optimizes the c07 component. The earlier 79d7 binary and current Pages checkout remain useful for comparison.

Use the Semio checkout as the working directory. These paths apply to this machine.

```sh
ticket='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END'
generated="$ticket/🗑️generated"
source_cut='c07dbd7325ae8ec49319d06cb545f0bd071ee99922c2ac7c118de89ffd4f7147'
held='/Users/ueli/.l/raster/o/3f08/c/c07dbd7325ae'
browser_cache='/Users/ueli/Documents/semio/.cache/b/p/m/browser/release'
pages='/Users/ueli/Documents/image.semio-tech.com'
export SEMIO_LAND_CACHE='/Users/ueli/.l/raster' SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off
```

1. After its actual optimization and publication, verify the canonical component against the retained cut.

   ```sh
   repo tools exec --light python -- "./$ticket/site/verify-raster-component-cut.py" "$held" "$browser_cache" "$source_cut"
   ```

2. Start the official site route on the verified component using the explicit source option. That route independently checks its held support generations. Capture the live frontend source, executable assets and resolution files immediately before the Vite attempt. A capture from earlier in the native queue is diagnostic.

   ```sh
   frontend_record="$generated/raster-interface-c07-final.json"
   frontend_provenance="$generated/raster-provenance-c07-final.json"
   repo tools exec --light bun -- "./$ticket/site/source-parity.ts" "$held" "--record=$frontend_record" "--provenance=$frontend_provenance"
   unset S_HUB_URL UV_OFFLINE PIP_NO_INDEX
   CARGO_NET_OFFLINE=true npm_config_offline=true CARGO_BUILD_JOBS=2 repo dev browser-site raster release "--component-source=$source_cut"
   repo tools exec --light bun -- "./$ticket/site/source-parity.ts" - "--check=$frontend_record"
   ```

   If the live frontend changed while Vite was reading it, rerun the official build after capturing a fresh record. Use only a record that brackets the actual build with identical input digests. Place that paired provenance at `$generated/raster-provenance.json` for the stager.

3. Use the exact path reported by `Local site raster:` as `distribution`. Confirm that `🔌️plugin-modules/🖨️raster/🧾️receipt.json` uses the canonical c07 Wasm digest and that the transpile receipt records applied optimization. Build the locked license inventory and run the complete release gate.

   ```sh
   repo tools exec --light bun -- "./$ticket/site/raster-release-inventory.ts" "$held" "$PWD" \
     "--component-module=$distribution/🔌️plugin-modules/🖨️raster" "--distribution=$distribution" \
     "--engine-packages=$browser_cache/wasm-packages" "--component-source=$source_cut"
   unset RASTER_SCENARIOS
   RASTER_EDIT_PHASES=1 repo capacity run --memory=3072 --cpu=1 -- repo tools exec --light bun -- \
     "./$ticket/site/stage-raster-pages.ts" "$distribution" "$pages"
   ```

   The three former SVG, keyboard rename and reduced-motion flags are now implicit in full-release mode. The Pages checkout supplies its embedded previous manifest. The ordinary stage command must pass the clipboard, editor, settled-tool, device and final byte checks before it writes the new checkout. `--proof-only` only produces a runnable smoke candidate. If the full path rejects an artifact, use the retained candidate to isolate the actual failure.

4. After the stage prints its success line, verify the local manifest and every file digest independently and check the c07 provenance in the published notices. The user owns the subsequent commit and push.

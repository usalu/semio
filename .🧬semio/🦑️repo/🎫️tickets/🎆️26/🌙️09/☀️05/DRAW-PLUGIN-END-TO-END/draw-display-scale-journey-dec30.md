# Pinned display-scale-only zoom journey

The existing pinned zoom-detail journey now has an opt-in --display-scale-only mode. It starts at half the original DPR, requires a decoded 2048×64 preview and no 3072×96 request, and records a low-detail frame. Chromium CDP then changes only deviceScaleFactor with the CSS viewport fixed at 1600×1000. The test watches for any subsequent keyboard, pointer, touch or wheel input; verifies the canvas CSS bounds and four coloured reference positions stay fixed; and holds the 3072 decode to check continuity before releasing it and applying the existing independent Sharp detail oracle. The original positional Wasm, release-version and manifest-digest pins remain mandatory.

No admitted staged-browser run was started in this follow-up. The mode is authored acceptance, not proof that the current release passes: the initial half-DPR preview, CDP metrics delivery, anchor tolerance and native refinement remain to be verified together. The harness has no public read-only committed-camera accessor; unchanged CSS image geometry and absence of input are asserted, but the committed zoom value itself is not directly read. The smallest additional capability for an exact committed-zoom assertion is a read-only camera snapshot from the mounted Draw owner that does not dispatch an app action.

The Sharp/SQLite display-anchor oracle, existing image gate and quality-oracle tests passed 3/3 with 32 assertions (20261230T073637650Z-36444-rz5mcb). The pin-negative CLI checks, including the new flag, passed (20261230T073754406Z-24683-bbg7kw). The original test mode remains the default.

With an admitted served staged release and the actual hashes, use:

```sh
SEMIO_TICKET_DIR='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated' repo tools exec --light node -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/draw-zoom-detail-journey-dec30.mjs' '<staged-release-base-url>/' en '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated/display-scale' '<wasm-sha256>' '<release-version-sha256>' '<manifest-sha256>' --display-scale-only
```

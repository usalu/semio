# WGPU Visual Inventory

`wgpu-visual-inventory.mjs` inventories the canonical journey’s 18 authored edit/view screenshots and the Mushroom source, import and reload clips. Supply the exact canonical run ID, listener PID, activation receipt SHA-256 and renderer witness SHA-256. It checks journey/transfer result identity and timing, each recorded screenshot filename, size and digest, PNG decoding and a simple uniform/transparent pixel census. Each nonblank result is marked for human review; no mesh identity or visual correctness is inferred.

Example command, replacing the four values with the independently observed canonical run values:

```sh
SEMIO_LANGUAGE=en repo tools exec --light bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/wgpu-visual-inventory.mjs RUN_ID LISTENER_PID ACTIVATION_RECEIPT_SHA256 RENDERER_WITNESS_SHA256
```

The local capture receipts are not signed attestations. Old output without screenshot receipts is rejected. An obviously uniform or fully transparent image is flagged; a nonuniform image may still be blank in the relevant preview or show the wrong scene. The command does not start a browser or modify the results.

Focused neutral fixture and PNG tests used SQLite as an independent blank-census oracle and passed 3 tests with 14 assertions. No live canonical receipt was available for an end-to-end inventory in this check.

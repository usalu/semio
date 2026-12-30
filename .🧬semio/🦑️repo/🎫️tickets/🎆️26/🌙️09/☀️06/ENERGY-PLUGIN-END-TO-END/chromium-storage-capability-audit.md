# Chromium storage capability provenance

Run `20261227T144000949Z-51170-dl3elt` passed the held-upgrade archive and exact SVG preview assertions, then failed the capability assertion at line 90. Its candidate was the retained 122,049-byte `preview-worker-0vjAjc/storage-worker.js`, SHA-256 `a3d12ed031820171234b479602b0f5ae152f99f1eda8c51c050e372e4c413a1d`. The worker answers `true` through the first MessageChannel port only when the message equals `semio.plugin-module-store.capability.v1`. The current acceptance imports `semio.plugin-module-store-capability/v1` from the current schema. The later 122,210-byte scratch also embeds the old value. Its earlier embedded-browser pass predates the changed contract and does not prove that old worker answers the current probe. The failing run therefore combines a frozen worker and a later live test contract; it does not establish a defect in the current production writer.

The retained [build driver](build-storage-candidate.ts) invokes the production writer using the installed Pages `release.json` and `index.html`. Run `20261228T010535951Z-76257-rdcku1` produced a 121,854-byte worker with SHA-256 `f389670efd5b56ee19b68dd767c7b4bd92b7881da312ed850f23da6f743ed3f4`. Its schema constant is the current slash-form probe and its message handler compares against that constant before replying `true`. Node's independent `vm.Script` parser accepted the generated classic worker. Browser replay of the exact newly built bytes remains necessary to prove controlling-worker delivery, retained storage and lifecycle behavior together.

The in-app browser replay of this exact scratch worker passed the current plugin-store capability, release navigation, archive and preview retention, conflicting writers and restart. Fixture server run `20261228T010551138Z-76748-gperbc` was stopped after the visible pass. This does not substitute for the separate Chromium top-level-tab replay.

The targeted Chromium retry uses the current candidate and installed predecessor:

```sh
repo capacity run --memory=1536 --cpu=1 -- repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/acceptance/storage-ownership.ts .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/🗑️generated/storage-current /Users/ueli/Documents/bem.semio-tech.com
```

The Chromium driver now evaluates the generated worker in an isolated VM and sends the current capability to its actual message handler before starting its server or Playwright. The stale candidate was rejected with the rebuild diagnostic in `20261228T010638996Z-78374-z1k5q3`. An independent Node VM probe observed no reply from the stale worker and `true` from the fresh candidate. The browser's own message assertion remains in place.

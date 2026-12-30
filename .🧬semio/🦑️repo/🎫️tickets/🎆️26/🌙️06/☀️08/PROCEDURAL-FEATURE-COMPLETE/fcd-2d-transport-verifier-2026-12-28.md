# fcd selected-2D transport verifier

The existing ticket `verify-fcd-site-transport.mjs` now accepts an explicit third argument `--2d`. Its default remains the strict full selection of Flow, Draw, BRep, Math and Procedural with both editors available. The selected mode requires **exactly** Flow, Draw and Procedural; generation2d available, generation3d unavailable with an empty firstLoad; the declared editors; safe unique component directories and inventory paths; present descriptor, bridge and main core for each component; every selected component core and every Flow engine Wasm in the 2D firstLoad; and every firstLoad entry in inventory. The real invocation also checks each listed file's size. The same source-owned fcd bridge generation, descriptor channel 27, exact bridge hash and exact generated shard-worker hash are applied in either mode, along with the exact captured snapshot digest and single listed component factory.

On an already assembled, separately checked artifact, the explicit command is:

```sh
repo tools exec --light node -- '<ticket>/verify-fcd-site-transport.mjs' '<ticket>/🗑️generated/fcd-2d-trial' '/Users/ueli/.l/3f08/c/fcd5b40dd5ba' --2d
```

Omit `--2d` for the pre-existing five-component/two-editor contract. The verifier is an additional transport/inventory assertion: it does not replace the canonical site check, owner-held component receipt/source provenance admission, static build identity/reference verification, or a mounted browser run.

The language-neutral fixture `fcd-transport-selection.fixture.json` is independently shape-validated with Ajv by `fcd-transport-selection.test.mjs`. Its 13 Node tests passed (`20261228T094347927Z-99076-0gj99z`), covering acceptance, 3D mistakenly enabled, disabled 3D with firstLoad, an extra component, incomplete cores/engine, unlisted/duplicate inventory, channel mismatch, strict full default, bridge mismatch and foreign shard mismatch. These are simulated listings and transport bytes; they do not prove a real owner or fcd publication. The historical five-component final7 listing passed only the new default selection/inventory-shape check (`20261228T094405778Z-1901-erbsn7`); the actual command with `--2d` correctly rejected that five-component artifact before transport verification (`20261228T094418975Z-3757-oy7svf`). It is not an fcd qualification.

No 2D-selected fcd site, actual bridge/shard verification, compiler, native browser or build was run.

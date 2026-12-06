ready to land: /Users/ueli/semio-wave-sp/1204/HR1/stage (queued as `HR1`, after `FO1`; precheck `HR1 OK`)

# HR1 (12/04): policy hot reload in long-lived processes

## What I found
- The warden does **not** reload in process. On a digest change it spawns a successor (`--handover <pid>`) and ends: that is a restart with a gap-free hand-over. What it owns is the digest (`hostWardenCodeDigestV1`: SHA-256 over the bytes of the schema `Sources`, cut to 16 hex).
- The sidecars (`🛰️sidecar`) also restart on a closure change (`createSidecarRestartV1`: debounce, drain, exit 75, launcher restart). The cache role may defer up to the serve maximum while it is busy. That is why FO1's store fix does not reach pid 5449 soon.
- `📇️code-record` already records running vs disk digest per sidecar role, but only reports; nothing adopts.
- No process had in-process adoption. The broker and scheduler were not touched in this stage.

## Landed in the stage (13 files, 0 above the limit)
1. **`🧰️framework/🔨️modules/🏃️process/🏗️build/♻️generation/`** (new, schema-first, en/de): the one mechanism.
   - `generationDigestV1(files)`: the warden's digest function. The warden loop now calls it, and its `Sources` list names the new module and schema, so there is one digest definition (the Python oracle checks `hostWardenCodeDigestV1` byte for byte).
   - `readGenerationClosureV1(entry)`: closure of the declared module over relative imports, files sorted by UTF-8 path bytes. A policy module may import only its own files plus `node:`/`bun:`. Anything else is a typed rejection (`external-import`, `dynamic-import`, `too-large`, `unreadable`).
   - `createGenerationHostV1({entry,image,state,directory})`: the process starts on its image (generation 0, the module it imported). `tick()` compares the closure digest, verifies the candidate off to the side (copy into `<dir>/<digest>`, import the copy so the module cache gets a fresh path, check shape, name, wire, self-test, `create(state)`), then adopts it with one pointer swap.
   - Boundary: a decision pins its generation (`begin()`/`decide()`) and finishes on it. No decision sees two generations. Ticks never overlap (`busy`).
   - Owned state: grants, leases and queues live in the `state` the process hands to every generation, never in a generation.
   - Rejection: typed reason (10, en/de text in the schema), announced once per digest, old generation keeps serving, and the digest stays rejected until the disk digest moves.
   - Protocol: a module declares `wire`; a different wire is `wire-incompatible` with "needs a restart". No compat layer.
   - Status: `GenerationStatusV1` (current, previous, inFlight, last rejection, counters), validated by schema `Status`.
2. **Cache sidecar wiring** (`remote-cache/📜️store-policy/`): the store policy `blobExceedsBound` (FO1's `remoteCacheBlobExceedsBoundV1`) is a generation module (`🧬️generation`, self-test = the 12/04 incident table). `RemoteCacheStoreV1.store()` asks `remoteCacheStorePolicyV1()` per decision. `🗄️cache/🟦️.ts` ticks the host every 2 s (`checkMilliseconds`), logs adoptions and rejections in en/de, and clears the timer on shutdown. The server `/status` now carries `generations: [...]` and `🌐️remote-cache.json` has `GenerationStatus` (status-contract test mirrors it against the generation schema).

## Tests (direct bun, overlay `boot-HR1` at nice 15, deleted afterwards)
- Generation: 17 pass. Digest adopted at the boundary (lease held across keeps v1, new decisions v2, inFlight counted), import-closure change adopted, 10 broken variants each rejected with the right typed reason and the old generation keeps serving, a wire change refused with "restart", a grant plus lease plus queued request held across adoption keep their identity, two concurrent ticks give `busy`. Oracle: Python `hashlib` over the closure and over the warden sources (equal to `hostWardenCodeDigestV1`).
- Store policy: 3 pass. 400 seeded cases equal an independent predicate. A real copy of the closure (policy, pin budget, schema) is adopted, a semantic break is rejected `self-test-failed`, a syntax break `load-failed`, and a harmless edit adopted while a held lease keeps working. The served contract mirrors the schema.
- Regressions: pin-budget 13 pass. Store consistency and pin-ceiling: 7 pass. Server tests: 11 pass. Status contract: 3 pass (it was red until the schema gained `generations`; green on live before). Warden tests: 3 failures, identical on live (jsonschema agreement, swap depth, alarm trigger), not mine. Pressure-relief: the same 2 known pre-existing failures as FO1.
- Stage-restricted typecheck: 0 errors in the 9 stage `.ts` files. 4 errors remain in files outside the stage (fleet-fetch install tests, host-capacity tests, semio tool tests, scheduler pause test), unchanged.

## Before and after
- Before: a store-policy fix lands on disk, the running cache sidecar (pid 5449) keeps the old line until its restart debounce and serve deferral end, days in practice. After: the sidecar's next 2 s tick adopts it and `GET /status` shows the new digest and sequence. Measured in tests: adoption within one `tick()` (about 1 ms for a 3-file closure).

## Known limit, and the exact next stages
- **Restart watch still sees the closure.** The cache role's closure watch includes pin-budget (used for pin planning too, not hot). A pin-budget edit therefore still schedules the old restart later. Stage 2 (HR2): move the decision into its own leaf module (own file below `📜️store-policy`), make pin-budget import it, and pass `exclude` for the leaf in `remoteExecutionSidecarWatchV1` so a hot-adopted file never triggers the restart. This needs FO1 landed and touches pin-budget and its tests, so it stays out of this chain.
- **HR2b: scheduler admission.** Policy = `🗓️scheduler` admission and priority decisions (`🚦️queue`, `🪜️priority`). State = ticket store and queue (`💾️store`). Wire = the scheduler request protocol. The scheduler role has `work.busy` hooks: tick from its loop, decide with `host.decide`.
- **HR2c: compiler broker and capacity gate.** Policy = `🎟️admission` decision and `🌡️host-capacity/📏️decision`. State = grants table (`HostGrantV1`). The warden's own pause and decision modules can use the same host in place of the successor spawn once its loop reads policy through `decide`.
- **HR2d: surface.** `repo cache status` text (`remoteCacheStatusTextV1`) and the Rust observation redaction should print `generations` (the field is already in the served contract). Extract the import scanner of `🧮️closure` and the generation closure into one (it is duplicated now: `sidecarImportsV1` vs `readGenerationClosureV1`, about 10 lines).

## Does not reach pid 5449 today
FO1's `store()` change and this stage both need the sidecar to run the new code once. The first adoption therefore still takes one restart. Every later fix to the store policy files does not.

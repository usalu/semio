# Engine-level Pack synchronization benchmark

Real Chrome 159.0.8154.113, headless, using the retained Graph WASM from `http://127.0.0.1:58421/proof/engines/`. Four fresh `GraphSession` instances per size; the scene uses the same node, viewport, geometry and sizes as `engine-scale-check.ts`. Milliseconds are the raw browser `performance.now()` samples, in run order. This measures the JS authoring helper and WASM engine entry, not end-to-end React, paint, input responsiveness or full UI latency. The machine was concurrently running a native release build, so numbers are observations under contention, not controlled latency guarantees.

| Nodes | Pack bytes | JS sceneToSyncPack | WASM syncFromScenePack | selectAll | selectedNodeIds |
| ---: | ---: | --- | --- | --- | --- |
| 200 | 19,039 | 3.5, 2.1, 3.3, 2.2 | 9.3, 5.2, 2.1, 4.3 | 0.7, 0.7, 0.3, 0.5 | 0.3, 0.3, 0.1, 0.3 |
| 2000 | 192,839 | 30.0, 18.3, 21.7, 28.6 | 24.0, 23.1, 12.9, 16.2 | 2.7, 5.0, 2.1, 2.0 | 1.9, 1.2, 1.2, 1.3 |
| 10000 | 968,839 | 111.7, 123.5, 116.3, 118.2 | 92.6, 76.1, 67.2, 63.4 | 19.8, 13.9, 14.7, 13.8 | 21.0, 6.8, 6.3, 6.0 |

All 12 runs passed: a SQLite recursive query independently generated the exact expected `node-0` … `node-N` selection; count and order matched and were stable across trials. No browser errors or engine refusals occurred. Run `20261229T122039101Z-18009-571u20`.

The retained engine exposes `syncFromScenePack` and `selectedNodeIds`; it does not expose `selectedNodeIdsJson`. The benchmark uses its real available typed selection API. Source hashes: DAG author `20f00f310bd3c86fbd588748729ebe2324e11aad4e0ec1e95ce252e1722372b0`, Pack codec `e8006bf9429fabf55bc53070d941a59152fc2dc91f7607dc8739c93b4c7f7aa7`, served graph JS `609cb62c4b2c0de0edbe520dd313b7794a2ba461034f39770357386e1568f8cc`, served Graph WASM `a71098f4f7d40084981c46262d4f0bced95c9f099771756da6777fade7cb691b`.

## Bundling method

`engine-pack-entry.ts` imports the authored helper and codec. Direct browser bundling of the full React overlay module reached unrelated PDF worker and Node-only test imports. The Bun loader in `engine-pack-check.ts` therefore isolates the exact unchanged `sceneToSyncPack` function and its actual Pack codec region in memory; the codec binds directly to the same replication wire primitives that the normal barrel re-exports. No implementation is mocked and no source is copied into the ticket. The loader fails if the helper signature/body or codec boundaries change.

## Static trace and candidate

The authored helper does not normalize the scene: it invokes `encodePackValue(scene)` and constructs `new Uint8Array` from the returned Uint8Array. The helper now returns the already-owned encoder output directly, removing one full-array allocation and copy. A Bun check of the actual authored helper passed before and after the edit, comparing bytes against the real encoder and through SQLite for the existing scene, empty scene and a Unicode/NUL/typed-byte case. All three SHA-256 digests are unchanged: `a482043d0d24d225b9acd5747aaaea1f5aaf275b8c1be1fcfe511b38f3ca922c`, `c55778fe4942fd13fdaf9b88c9021686fa2ee892bfae74ad1ebaa643ec12613a`, and `62fc988fdbe0c5d2bd9571724834a43dc87aa771076a104041434065c530cbb6`. Repeated calls retain independent output buffers. Before/after runs: `20261229T122327879Z-25286-9iqsnk` and `20261229T122345924Z-25851-35vl7m`. The updated author source hash is `0dad65380f7ee5ee496d32322cbfa328af520b3b7df93d0085dbd9b95875ce94`. No browser speedup is claimed.

The codec gathers and counts strings recursively, sorts the symbols, recursively sorts each object's keys and emits the wire format into a number array, then materializes a typed array. Inline object keys instantiate a TextEncoder; each floating-point value calls a wire helper that allocates an ArrayBuffer and DataView. These are inspection findings, not an attribution of measured time. The codec emits an entire result synchronously; this trace found no chunked interface on this scene path.

A `--profile` mode is prepared to time direct `encodePackValue`, the isolated typed-array copy, and the unchanged authored helper separately, and checks exact byte equality along with SQLite selection ordering. It was not run: the capacity status reported negative headroom while the native build was active. Its additional full serialization per trial also means it should be interpreted as a phase comparison under extra allocation pressure, not a duplicate of the original run.

## Float scratch experiment

A separate lightweight Bun 1.4.2 / JavaScriptCore experiment (`engine-pack-f64-check.ts`, run `20261229T122519230Z-29337-47aluu`) bundled the exact current codec and a benchmark-only transformation that threads one local 8-byte buffer, DataView and Uint8Array through each encoding instead of allocating them per number. At the time of this experiment no production float writer or codec had been changed. Four alternating-order pairs were measured per size; times are milliseconds, under the same concurrent machine load and not browser measurements.

| Nodes | Original codec | One scratch per encoding |
| ---: | --- | --- |
| 2000 | 7.68, 4.09, 4.80, 3.61 | 6.40, 3.64, 3.74, 2.45 |
| 10000 | 16.91, 16.28, 15.24, 13.82 | 11.86, 10.81, 11.10, 10.01 |

Every pair matched byte-for-byte both in JS and in SQLite. An additional nested Unicode and byte-value scene covered positive and negative zero, NaN, both infinities, positive and negative subnormals, maximum finite values and one third, with exact byte equality. This is a small, uncalibrated JSC experiment; it does not demonstrate a Chrome speedup or prove the scratch allocation is the only cost. A production change would need its own targeted tests and browser measurement.

## Implemented per-encoding float scratch

The Pack encoder now creates one local 8-byte DataView and passes it through private recursion. `writeF64` accepts that view optionally, retaining its two-argument API, and reads only the view's own eight little-endian bytes. There is no shared scratch between invocations. Focused Bun tests passed (3 tests, 74 assertions, run `20261229T122901879Z-39441-3cl7wm`): independent nonzero-offset views and sentinel bytes, the original writer API, float bits against Buffer and SQLite, nested Unicode and byte blobs against pinned Pack output, signed integer examples and the existing view-context integer carrier fixture. The original new-view test failed before the change (run `20261229T122657884Z-33556-eiz0ss`). The authored helper's three pinned scene hashes also still match (run `20261229T122822898Z-37543-u1l9uo`).

`engine-pack-actual-f64.ts` compares the actual current codec with the current writer and an in-memory restoration of the previous writer body. Both use the current codec, so the baseline includes one unused scratch allocation per encode; it is not a byte-for-byte reconstruction of the former whole implementation. Four alternating-order pairs in Bun/JavaScriptCore, milliseconds (run `20261229T122805787Z-36920-y0ks5p`):

| Nodes | Previous writer behavior | Current writer |
| ---: | --- | --- |
| 2000 | 8.44, 5.37, 5.30, 6.03 | 5.51, 4.53, 4.15, 5.43 |
| 10000 | 18.38, 17.06, 17.40, 15.45 | 12.74, 11.01, 9.25, 9.30 |

Each output and a nested float-edge case matched exactly via SQLite and JS. These are measurements under concurrent load, not Chrome or end-to-end UI results; the browser baseline above remains pre-change.

## Pinned browser transport

The benchmark now captures the exact successful fixture, Graph JavaScript and WASM responses once, hashes those bytes, and serves those same captured bytes to the browser on exact URL match. The isolated authored helper is likewise pinned and served at a URL derived from the chosen origin. Redirects fail closed, each browser input must have been requested, and each response is rechecked against its digest before fulfillment. The output adds fixture and helper digests; existing graph, WASM and timing fields, fixture sizes, `--profile` and `--check-only` are preserved. Pinning occurs outside all measured encode/sync/select intervals. This binds the run to its captured transport bytes, not to an independently authorized release receipt.

The neutral `engine-pack-pins.json` fixture exercises two different loopback paths. The mocked route-port test verifies exact matching, missing reads, refused source response and byte mutation; SQLite independently compares every fulfilled byte sequence. It passed 1 test / 41 assertions (`20261229T163028278Z-26049-zyyics`). The existing real encoder `--check-only` passed all three known byte digests (`20261229T163033868Z-26356-lrljs9`). No browser was started, so actual Playwright interception and performance remain pending.

- `engine-pack-check.ts` SHA-256 `1bd48e27c9210bae38ee2d6099d67b0b05c157ed4f6084d3da068077b26c2faa`
- `engine-pack-pins.ts` SHA-256 `ac3c50f9d2c1e98674266daa0788f2987e6e3fbcc6c313351f6435f7c33208c3`
- `engine-pack-pins.json` SHA-256 `4ed36b898789a614b97940034577f23a12d23b890065a11ebeb514ddf877e3c3`
- `engine-pack-pins.test.ts` SHA-256 `a779b80215048ac60ce76c42924dc57659f9cbec8393082bb2a5886164bd52e7`

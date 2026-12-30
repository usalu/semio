# Snapshot transferable chunk experiment

This is ticket-only research against the R285 native STEP parser. No ordinary source, production transport, package or registered suite was changed. Geometry is not part of this probe; the installed full-worker result remains the baseline. This is not a proposed production protocol.

## Neutral correctness

`ifc-snapshot-chunks.schema.json`, `ifc-snapshot-chunks.json`, and `ifc-snapshot-chunks.test.ts` define the vectors. `ifc-snapshot-chunks.ts` is the fixed-record baseline and `ifc-snapshot-chunks-compact.ts` the separate depth-first candidate. Both independently passed graph alias and cycle preservation, sparse arrays, BigInt, negative zero, NaN, infinity, unpaired UTF-16, long strings split across records, cooperative cancellation, and retained Infra-Landscaping native snapshot deep equality. Compact additionally refuses a truncated stream, an invalid tag and cancellation before completion. Generic receipt `20261230T005432748Z-3184-b0gesj`; compact `20261230T005716524Z-10708-cf27as`, each 5 tests / 19 assertions. Ajv validates the neutral vectors. No cross-process identity is shared; aliases and cycles *within* the decoded graph are reconstructed.

The fixture is `official-cert/Infra-Landscaping.ifc`, SHA-256 `378f25564c4fc969225370e322e8ec0d16ce52239e68dd5572e4681879e33fca`. Its encoded snapshot and native structured clone have identical independently generated JavaScript-value JSON digest `37a0cd7f221983c7fdd9fb74c8ec88509da80c578eabe5b0814397a4349e2132` in each browser run. JSON digest does not prove aliases; the separate cycle and alias vectors cover those.

## Record composition

`ifc-snapshot-chunks-profile.ts`, receipt `20261230T005752193Z-11906-9yetfa`, counted 22,584,534 bytes for the generic records: 16,644,366 bytes in 924,687 18-byte property records, 4,749,660 bytes in 474,966 10-byte object records and only 1,190,507 string bytes. The graph contains 254,874 `{kind,value}` objects, 152,371 `{bits}` objects and 65,654 arrays. Kinds include 152,371 reals, 63,276 aggregates and 36,183 integers. The cost is dominated by generic repeated property and object records, not string contents alone.

The compact prototype replaces owner IDs on each property with an explicit bounded depth-first stack while retaining IDs for references. The format is still generic, deliberately supporting alias/cycle proof rather than assuming a tree or duplicating nodes. Its terrain encoding was 9,014,469 bytes in 551 chunks (each at most 16,384 data bytes), 60.1% fewer data bytes than the generic form. Last buffers have a 16 KiB transferable backing allocation, so transmitted capacity can slightly exceed useful data.

## Browser transport-only comparison

`ifc-snapshot-chunks-worker.ts` parses the real retained source inside a dedicated worker and either posts the native graph or transfers the compact chunks with one acknowledgement in flight. `ifc-snapshot-chunks-browser-bench.ts` uses fresh Chromium pages, alternating modes; it pauses timing before computing the equality digest. Receipt `20261230T005728125Z-11117-w8v2pn`, Chromium 156.0.8078.4:

| Mode | Transfer and decode ms | Worst per-chunk decode ms | Progress callbacks |
| --- | --- | --- | --- |
| Native | 89.3, 82.1, 82.6 | n/a | 0 |
| Compact | 362.8, 346.5, 339.7 | 0.6, 0.6, 0.5 | 551 each |

Median transfer/decode is 82.6 ms native and 346.5 ms compact. Native `event.data` getter took 48.0–52.5 ms; compact getter was at most 0.1 ms in these runs. Each observed compact chunk decode completed below 1 ms. The recorded rAF maximum was about 16.8 ms in both modes; this headless measurement did not reliably reflect the native getter, and the Long Tasks observer reported none even for a measured >50 ms getter. Consequently this is **not** proof that every full receiving task stays below 50 ms, nor an end-to-end first-frame measurement. Browser hash calculation and JSON stringify were deliberately outside the timed interval. The result shows a responsiveness/total-latency tradeoff, not a speed improvement. Encoder CPU and memory, competing application work, actual IFC geometry delivery and full UI publication are unmeasured.

## Boundary before any use

The prototype lacks a hardened schema-specific admission boundary, total counts and allocation limits, version and sequence framing, hostile-stream validation, timeout and worker termination/fencing, typed-array support, full descriptor/prototype handling, and integrated geometry/source/cancellation transactions. Iterables awaiting their next chunk require the transport to wake or close them on abort. No partial graph is returned by this decoder, but this alone is not an atomic publication protocol. It must not be wired into the production worker. Next research should use a schema-first native tagged layout and preserve required identity rather than infer it, benchmark CPU and end-to-end first-frame, and test actual worker abort, interleaving, malformed streams, source revision and receipt completeness. Bounded chunks and ACK are necessary but do not alone guarantee bounded task time.

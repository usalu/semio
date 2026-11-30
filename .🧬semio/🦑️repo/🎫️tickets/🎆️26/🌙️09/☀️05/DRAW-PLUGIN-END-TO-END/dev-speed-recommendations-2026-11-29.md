# 🚀️ Draw Status and Development Speed — 2026-11-29 12:15

Continues `dev-speed-recommendations-2026-11-28.md`.

## Status
| Area | State |
|---|---|
| Compile | 11 changed Draw crates clean at 07:08; not rechecked after later test edits |
| Native editor tests | 124 passed, 9 failed at 07:55 (step a); rerun of the changed laws building since 12:05 |
| Native write crate | 8 passed, 4 failed |
| Not run since the edits | editor-io-commands, editor lib, other Draw crates, clock laws |
| Component | s29c and s29d round 1 built, both refused as stale; nothing newer than the old bundle is served |
| Browser | journeys written for en/de; last partial runs were on the old component |

## Open defects
- Demo to Blank: native law passes; browser unknown. The `zero=` print it was to be diagnosed with was removed on 11-28 18:57, unnoticed until 11-29 11:45.
- Concurrent typed operations hang in the guest (6 of 8 observed). The TypeScript key chain serialises keys and masks this; other concurrent input is not covered.
- PNG export hangs in the browser; `drawing_compressed_png_original_funding` fails natively.
- Returned snapshot reads never drain in four export laws.
- Envelope load with an edit ends `Fault`; the decoder discards the cause.
- Malformed action payloads trap the actor; the worker-side fix was reverted as unsafe, the funnel check is an unapplied patch.
- Unapplied or unbuilt: deleteSelection as command, SVG import, DXF/DWG/TXT/JSON export, dropOnLayerTree (in source, not served). DXF has no independent reader.
- Dead diagnostics still in the tree.

## Coordination errors of this session
- Killed shared-service processes twice without checking ownership (about 18:55 and 00:13).
- Waited for a `zero=` line without checking that it was still printed.
- Repeated agent reports (runs "queued" that had failed) without reading the logs.
- Up to five agents queued multi-GB builds on 16 GB; one serial driver replaced them only at 01:20.
- An agent truncated `command-laws` and restored it from an older index copy; loss of other edits cannot be excluded.

## Recommendations, highest leverage first
1. Build from immutable source snapshots. 85-minute rounds lose against edits arriving every few minutes. Make snapshot build, stage and serve a supported command, honour one root in every tool (vite plugin, vite builder and local-hub derive it from `import.meta.url`), and fix `SEMIO_SOURCE_SNAPSHOT_MODE=on repo cargo` (`unknown command "cargo"`).
2. Keep cache entries alive. Keys are stable across runs, but the host guard evicted 1099 and 1494 units during our builds. Evict workspace units before third-party ones, give the cache a guaranteed share, reconsider the `cache-host` role on 16 GB laptops. `cache-eviction-order.patch` is unapplied and untested.
3. One build queue per machine with a visible owner, deduplication and a shared result: the same law run requested by three agents should run once. Refusals, cancellations and zero-test runs must never read as success.
4. Guest behaviour without a component: native replay of the host protocol (worker sessions, out-of-order ACKs, store replacement). The hang and the stall cannot be shown natively today.
5. Compile before sharing: a fast check of changed crates and dependents before a framework edit replicates.
6. Own processes by lease. Forbid pattern kills in the tooling: kill by lease id only. They destroyed runs at 00:43 and 01:17.
7. Faults must carry their cause by type; `Fault` without a cause cost a day on the envelope laws.
8. Size and link ceilings checked before replication; split by dependency closure, since an empty test crate already peaks at 5 GB.
9. Diagnostics as a leased feature with an owner and expiry, so a removed print is noticed by whoever depends on it.
10. Match agent count to memory: on 16 GB, one build driver plus read-only agents.

# 🌙️ Update 2026-11-29 23:10

## Status
| Area | State |
|---|---|
| Served build | component 2078a47e / core 12f5daa9 (sources of 16:20), hashes verified against the staged files |
| Tools journey | en 23/24, de 22/24; the command-panel helper and the importImage/trace row (de) were fixed afterwards, full journey not rerun |
| Layers journey | en 36/37, de 36/37; step 33 (undo of a delete restores the selection) fails |
| Exports | en: PDF, SVG, DXF, DWG, TXT, JSON, archive pass; PNG hangs. de: archive export and roundtrip pass, other formats void (script selector), rerun queued |
| Other I/O | importSvg hangs with the PNG signature; viewer zoom, read-only and example switch fail (follow the stall) |
| Native | panel laws 44/44; commands 34/35; step (a) 124/9 (07:55), changed laws 7/5 (12:43); write 8/4; not rerun since the later patches |
| Not compiled natively | Draw crates after the evening batch (wasm units compiled in s29g) |

## Open
- Worker-session stall (Demo to Blank, PNG, importSvg, viewer camera). `rej=true/true` is an in-progress state, not a refusal. Funding theory not confirmed by reading. The gate diagnostic is built but not staged.
- `restore-selection-state-machine.patch` unapplied; the first version would have resurrected selections.
- Export Work close, returned-read drain, envelope load with an edit, malformed actions (general case), editor-tests link ceiling.
- `AuthoringWallet::run_invoked` widens the grant it documents as the caller's own (since 8fdb3e10b975).

## What went wrong since 12:15
- Served and sent a URL before comparing the served hash; a matrix ran against the old module.
- A manifest profile edit broke every cargo request in the Draw workspace for 30 minutes.
- input-order.patch shipped without an import and broke the React layers canvas for about 20 minutes.
- Old probes were not checked against the new panel contract; a matrix and several journey rows measured nothing.
- Browsers and the dev server ran without a capacity grant and were cancelled by the memory guard; vite grows past its 3.3 GB cap on a 167 MB core.

## Recommendations added
1. Serve by content hash: the dev server publishes the hash it serves, journeys refuse a mismatch, and a restage invalidates a running server.
2. A browser journey is a capacity-granted repo command that records hash, navigations, reloads and guest diagnostics, and separates void from failed.
3. Stage against the captured source set and report drift, instead of refusing an hour-long build for an unrelated later edit; keep the refusal for publishing.
4. Test fixtures run under the browser's turn grant (`INTERACTIVE_COMPONENT`), so funding differences show natively.
5. Every live TypeScript edit passes a type check of its own files before it replicates.
6. Split the aggregate Draw crate: the app manifest must not pull the export closure (`manifest-carve-2026-11-29.md`).
7. Stream large modules from disk in the dev server; compress or split the 167 MB debug core.

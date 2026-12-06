# Orchestrator memory: what `repo cargo` drivers hold, and the cut

## Live profile (16 GiB Mac, 2026-12-05 04:18-04:40)

| pid | process | footprint | peak | idle for |
|---|---|---|---|---|
| 93632 | `repo cargo --store=shared -- test -p semio-plugin-window-config-original --lib` | 638 MB | 836 MB | 2 h 41 |
| 18875 | `repo cargo ... test --no-run ... en1991` | 617 MB | 847 MB | 1 h 39 |
| 20534 | `service host run` | 421 MB | 762 MB | 2 h 03 |
| 4938, 8928, 23231, 26253, 13680 | `repo cargo ...` (door script) | 170-181 MB | 581-778 MB | up to 2 h 07 |

`ps` RSS (21-57 MB) is misleading on this host: the pages are in the compressor. `footprint`/`vmmap --summary` show it. For pid 93632, 616 of 641 MB is `App-Specific Tag 1` (the JavaScriptCore heap, 603 MB of it swapped), 7 MB WebAssembly, 7 MB malloc, 6 MB JIT, 1 MB SQLite page cache. The drivers hold no buffers, logs or SQLite caches of note. The cost is the JS heap, and it stays because JSC does not return freed pages and the held structures stay reachable for the whole run (the driver waits for the child/fleet).

## What the heap holds

The source-snapshot cut. `snapshotCutV1` / `snapshotHoldCutV1().read()` (`🏗️build/📸️snapshot/🧊️frozen/🟦️.ts`) did `JSON.parse` of the whole lane manifest (`{"version":1,"open":false,"entries":{path:[print,hash]}}`, ~180k entries), then built three `Map`s (`prints`, `hashes`, `lockfiles`) from it. The cut is cached by `admittedCut()` and by the held reference until the process exits (run and run-many hold it for the exit verdict). That is one path string (UTF-16 because the repo paths contain emoji), one 2-element array, two more strings and three Map slots per file.

Second user of the same shape: `retainManifestGateV1` (`📜️manifest/🟦️.ts`) parsed the input manifest into two `Record`s, re-serialised the canonical text to recompute the key, and `Object.entries` copied every row once more. Third: `captureLaneV1` called `readManifest` (a full parse) on every capture only to learn `Object.keys(entries).length` and to compare rows natively, though the native delta never needs the objects.

Not the cause here (measured or read): cargo metadata JSON, log buffers, SQLite caches. The orchestration reservation formula (`base 300 MB + 1 MB per unit`) is separate (graph planning for ~1660 units); it is untouched.

## Reduction at the root

New module `🏗️build/📸️snapshot/🗜️packed-table/🟦️.ts` (`packedDocumentV1`, `PackedTableV1`): a single-pass byte scanner that keeps the file bytes as the only storage plus a `Uint32Array` of offsets (16-24 B/file), a one-byte flag array and an open-addressing slot table; text is created only when a caller reads a row. `column()` returns a `ReadonlyMap` view, so every consumer keeps its types. Escapes, `null`, duplicate-free canonical order, Unicode and nested members are handled (fixture + Python oracle).

Changed users:

- `📸️snapshot/🧊️frozen/🟦️.ts`: `readCutV1` is the packed table (`prints`, `hashes` are column views; lock files found on raw bytes by `keysWithBasename`); `snapshotFreezeOwnV1` fallback reads packed keys.
- `📸️snapshot/🟦️.ts`: new `snapshotRequirePackedManifestV1`; `captureLaneV1` keeps the lane manifest packed and builds the mutable `Record` only on the first mutating round or when hashes are pending (`entriesOf`), the native delta, thaw check and unmaterialised-entry check run on the packed rows; two `[...x].some` array spreads of ~180k strings became lazy `anyOf`.
- `📸️snapshot/📋️inventory/🟦️.ts`, `🧮️digest/🟦️.ts`: accept row iterables / a lazy `entries` thunk instead of forcing a `Record`.
- `📸️snapshot/📜️manifest/🟦️.ts`: `retainManifestGateV1` reads the file as bytes, accepts it only when SHA-256 of the bytes equals the admitted key (writers store the canonical text, so no re-serialisation), and evaluates over packed maps; `evaluate` works on `Map` views.

Reservation (schema-driven): `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🧬️schema/🔣️.json` gets `orchestration.floorMegabytes: 1024` (with its measured source), and `cargoOrchestrationMegabytesV1` uses `min(fixedMegabytes, floorMegabytes)` as the floor for small and unknown graphs (was the flat 1536). Hint-based growth (`base + units`) is unchanged. 1024 MB is above the highest observed peak of the old layout (847 MB) and well above what the packed layout needs. The cargo-scaling fixture was moved to the new floor (control 1024, boundary rows 1023/1024/1147, insufficient-memory host 3000 MB).

## Measurements (synthetic 200k-file manifest, pinned bun 1.4.2, fresh process each)

| Case | Before | After |
|---|---|---|
| Cut: peak footprint (`/usr/bin/time -l`) | 265 MB | 131 MB (includes ~40 MB of module graph load) |
| Cut: RSS after load (base 13 MB) | 211 MB | 95 MB; data itself ~42 MB |
| Gate over 200k files: retained after read (harness 60 MB subtracted) | +331 MB | +51 MB |
| Gate: peak footprint | 432 MB | 164 MB |
| Language-agnostic bound test (`🗜️packed-table/🧪️tests`), RSS delta of a load and one full column pass | 268 MB object form | 90 MB packed (law: < 120 MB and 2.5x smaller; measured 2.97x) |

Behaviour check: identical `size`, lock files, null hashes, escaped path and sample lookups between the old and new cut. These are reproductions of the data structures, not a full `repo cargo` run (the host cannot afford one); the live drivers should be re-sampled after the next sealed rebuild with `footprint -p <pid>`. I expect the held heap of an idle driver to fall by the former cut (~300 MB) and the capture peak by the manifest parse; whether the total reaches under 300 MB is not shown yet.

## Remaining holders (not done)

- `snapshotNativeFingerprintsV1` builds a live `Map<string,string>` of ~180k rows for the exit verdict / whole-delta fallback (~55 MB transient, built in `snapshotWatchV1.exit`); streaming it into a packed arena would remove it.
- `snapshotDigestV1` sorts a `[...hashes.keys()]` array at terminal publish (~35 MB transient); `⏩️advance/🟦️.ts` (lane refresh daemon) still uses the object manifest.
- `Bun.gc(true)` + `Bun.shrink()` (`🧠️memory/🫧️release`) is only called by the graph loader; calling it once after snapshot admission would return the transient JSC pages of a driver that then idles for hours.
- The `run-many` driver at ~4.4 GB was not running and could not be profiled; the same held cut applies, but its other structures are unmeasured.

## Verification

- `bun test` (pinned bun): `🗜️packed-table/🧪️tests` 5 pass (rows equal Python `json`, lookups equal a `Map`, rejections, basenames, 200k bound); `📜️manifest/🧪️tests` 9 pass (2 need `SEMIO_TEST_SNAPSHOT_WORKER`); `🧊️frozen/🧪️tests` 27 pass (1 waits on host memory admission); `🧪️tests/📋️copy` 4 pass; `🔬️test-file/🧰️needs/🧪️tests` 12 pass; `🦀️cargo-grant/🧪️tests/🎻️orchestration` 2 pass; `🌡️host-capacity/🧪️tests/🦀️cargo-scaling` 13 pass, 3 queued-fleet scenarios fail on the original fixture too (verified with the HEAD fixture and floor 1536).
- `tsc --noEmit --strict` over the snapshot test entry and the packed-table test: clean.
- Snapshot main test file currently fails to load because another change removed `snapshotAdmitsFirstV1` from `🚪️door/🟦️.ts`; it passed (37) before that.

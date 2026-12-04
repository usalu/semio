# Document Open and Save Failures (R35)

## Findings

- `en: open doc.pdf`, `docA-en` and `inline-en` in `a-Vjr3cb` all failed with `natural-file.archive-not-persisted`. It comes from `keepArtifactOpeningV1`: `writeLocalDocumentRef` returned `false` because the folder lane did not read the written archive back within `LOCAL_CATALOG_WRITE_DEADLINE_MS_V1` (30 s).
- Not a path-length problem. The data dir was `.cache/b/p/m/pdf-a-Vjr3cb-0/data` (about 60 units); the admission guard adds `/os/local-documents/<64 hex>/.semio/.genesis-...stage`, about 200 units. The basename is a fixed-length hash and the English and German branches build the identical path. The earlier `official-save-path-refusal.md` cause (295 units) does not apply and is not locale-dependent. No stale-document collision either: nothing earlier in the run opened `doc.pdf`.
- Not locale-dependent. The same step passed in German later and passed in earlier runs (`a-beGCAO`, `a-hTVNhn`, `a-sVhmZy`). English ran first in a one-hour-old host, German much later. Each failed English attempt cost about 30 s (`docA-en` 2m40s for four attempts), the deadline, with no `folder write failed` or `folder poll failed` in the page console: the worker answered, but too late.
- Root cause (product): the dev folder backbone (`backbone-storage/event-log`) did `O(total log size)` synchronous work on the Vite main thread for every request. `readLatestArchive` and `appendArchive` each ran `scan()`, which re-read and FNV-1a-hashed every byte of every record (about 60 MB/s). The shared `os/.semio/events.semio` catalog log appends the whole catalog on every admission, so it grows quadratically with kept documents (the long-lived `stdio-pdf-data` has 1058 documents and a 122 MB log: 2.0 s per read when idle). Each open/save does several catalog PUT/GET round trips, each blocking the single server thread, so every document write and read queued behind multi-second scans; with the machine swapping (`suite-document.log.err`: "swap is crowded", load 6 to 9) those scans stretched to tens of seconds. The same cause explains `deti-de` in the views suite: the 5-hour-old host's catalog GET (`os.config.local-catalog`) exceeded the 15 s `fetchWithTimeout`.
- Honest limit: with an idle machine and a synthetic 125 MB decoy log the old code still passed `docA-en` (about 2.5 s per catalog GET), so the exact stall size at 04:19 could not be reproduced; the evidence is the 30 s per attempt, the silent worker, the catalog-poll timeout at the end of the run, and the measured linear-in-log cost.

## Fix

`🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🗄️backbone-storage/📜️event-log/🟦️.ts`: a per-path in-memory index of the newest archive per document, extended only over the bytes appended since the last call (the log is append-only). It is dropped and rebuilt from the start when the inode changes, the file shrinks, or the last indexed record header changed (in-place rewrite). `appendArchive` reuses the index (no full scan) and updates it after its own fsynced append; a size mismatch afterwards drops it. Interrupted-tail truncation semantics are unchanged. Reads of unchanged logs are now O(1) plus the record read; one full scan remains per server process.

## Files changed

- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🗄️backbone-storage/📜️event-log/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/📜️event-log-stream/event-log.test.ts` (new test: appends, in-place truncate and rewrite, removal and recreation)

## Verification

- `bun test event-log.test.ts`: 2 pass (original large-archive law test unchanged, plus the new index test).
- Catalog read of the 122 MB `stdio-pdf-data` log: 2000 ms before, 2948 ms first call then 2 ms after.
- Own host (`S_DATA_DIR=.cache/b/p/m/pdf-r35fix-1/data`, 125 MB decoy log in `os/.semio`), `curl` of the catalog GET: old code 2.2 to 3.5 s every time; new code 2.6 s once, then 1 to 7 ms.
- `sweep-document.ts docA-en` with `ONLY=set-info` (fixtures from `a-Vjr3cb/f`) under `repo capacity run --memory=2048`: all 7 verdicts pass on the old code (fresh host) and on the new code with the 125 MB log. No browser wasm was rebuilt; the concurrent `a-s5nNZW` run was not touched (its host will pick up the TS change when it starts).

## Open follow-ups

- The catalog actor appends the entire catalog archive per admission (quadratic log growth, 269 KB catalog at 1058 documents vs the actor grant of 65536 bytes). A compacting or delta catalog log would remove the growth; not done here.
- The first scan after a server start still hashes the whole log (about 3 s per 125 MB).
- The 30 s deadline and 15 s fetch timeout were not changed.

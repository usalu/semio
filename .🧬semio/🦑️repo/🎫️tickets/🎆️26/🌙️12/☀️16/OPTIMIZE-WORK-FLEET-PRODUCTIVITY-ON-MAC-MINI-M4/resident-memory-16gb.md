# Resident services starve the workspace stage on 16 GB workers

## Evidence (measured on g1-server, same agent build as the workers)
- `SemioWorkerStatus.app` (Swift menu bar client, child of `bun ./📜️script.ts serve --client ...`): RSS 62 MB but physical footprint 3525 MB after 7 h (`footprint`, `vmmap`). `heap`: 12.28 M `NSDictionary` + 12.28 M `CFString` alive, 6120 `_NSJSONReader` = the parsed rows of every watch snapshot (2000 rows each) were never freed.
- The serve tree is not booked by the gate: the warden claims it as `unadmitted-run` (priority `lent`, floor `unadmittedNeedMinimumMegabytes` 1024). Its grant on this host: reserved 1409, observed 3566 (growth claim followed the leak; m11 booked 2482 MB the same way).
- graph-service (`interactive-service`, serving declared): real 901 MB observed (RSS 1433), booked 1536, charged 1352 once serving. Not oversized enough to change: the serving headroom (150 %) stays, the service really holds ~0.9-1.4 GB.
- cargo 1472 MB grants are real compile units (`compile-health`), not residents.
- 16 GB scaling: floor 20 % = 3276 MB (min 1536, max 4096), cap 13108 MB; with correct resident charges (graph 1352 + status ~208 + cargo 1472) a worker with 8.4 GB available admits the run-many upgrade (vector below).

## Root causes
1. Leak in `ServiceConnection.run` (`🍎️macos/WorkerStatus.swift`): the watch connection lives for the life of the app on a detached thread whose autorelease pool never drains, so every parsed snapshot stayed alive (about 500 MB/h). The warden followed the footprint with growth claims, so the booking grew from 1024 to 2482 MB and real memory shrank the available room.
2. A warden-booked resident tree (`unadmitted-run`) was charged the 512 MB idle floor of a build parent even when idle at ~100 MB; resident services (`interactive-service`) already use `idle.serviceKeepMegabytes` 64.

## Fix
- `WorkerStatus.swift`: each answer line is parsed and handled inside `autoreleasepool` (typechecked with `swiftc -typecheck`). The app is rebuilt by the next worker-status install.
- `📏️decision/🟦️.ts` (`idleHostMegabytesV1`), `📏️decision/💳️charge/🦀️.rs`, `🧪️tests/💤️idle-grant/🐍️oracle/🐍️.py`, schema description of `serviceKeepMegabytes`: `unadmitted-run` uses the service keep floor like `interactive-service`; an idle status agent holding 104 MB is charged 208 MB instead of 512 MB.

## Tests
- `🧪️tests/💤️idle-grant`: two TS/Python vectors (104 MB -> 208, 20 MB -> 64) and a Rust-checked report case (`🔣️report.json`).
- `🧪️tests/🛟️capacity-starvation`: 16 GB vectors, run-many upgrade admitted at 8400 MB available beside graph-service 901/1536, worker-status 104/1024, cargo 1472; and still waiting at 4733 MB with the leaking app (3525 MB).
- bun: idle-grant 9 pass, capacity-starvation 15 pass, worker-status lifecycle+status 17 pass. Rust: `semio-framework-host-capacity-tests` 16 pass; `semio-framework-capacity-decision` all pass except `lane-scale` (light-lane edited concurrently by someone else, not related).

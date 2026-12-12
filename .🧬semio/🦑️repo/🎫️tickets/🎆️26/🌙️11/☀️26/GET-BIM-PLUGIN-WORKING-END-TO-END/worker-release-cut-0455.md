# Replacement worker release source

The current managed installer remains owned by readiness wrapper 84417. Its new Cargo artifact stream names the frozen source root `/Users/ueli/.lv/o/3f08/c/33cdd0210f1a`. Both this root and the previous attempt's different cut recur in their respective compiler logs. The new cut receipt identifies full digest `33cdd0210f1a4fcccd1bc3ad3caceff76adc72934609aa632783a222afe2b5e5`, 178,231 files, 314 links, and 1,828,690,214 logical source bytes. See `20261210T045515885Z-47240-40wpq1` and `20261210T045522252Z-47883-2mm6wn`.

The independent streamed receipt verifier checks the full row digest and extent, workspace origin, recorded pin rows, and actual file bytes. All four expected worker and reinstall source pins passed in `20261210T045529903Z-48500-in693r`. Pins in [the exact manifest](bim-worker-release-pins-0454.json) identify the worker's Rust source, its manifest-selection schema, the native re-exec Rust module, and the repaired policy. The manifest SHA-256 is `ee0f3064b00613bddf9aad271e525bc901ffc24e7adbd55d1a31ec993f8d02aa`. The current cut therefore contains these repairs, independently of preliminary graph snapshot identifiers.

A two-hour read hold acquired the existing source cut under PID 48524, run `20261210T045529913Z-48501-ckrl30`, with no new source copy. Both previous release cut directories were absent from this snapshot store at 04:55. Keep the new cut through installed-receipt comparison and release the owned hold once verification is recorded, given disk pressure.

At 04:56 the new Cargo stream reported a fresh compile result for the CLI library. The installed pointer still named the previous generation. Next verify actual installed binary digest and size against both receipts, exact archive/source continuity, the normal lightweight tool challenge, and both registered test-file routes. Archive same-producer compiler evidence if available under current custody. The held cut and library event do not prove that the installed pointer has changed or that either test-file replay has succeeded.


## Independent compiler input evidence at 04:57 UTC

The exact new installer compiler log reports freshly emitted Cargo artifacts for `semio_framework_repo_test_runner` and `semio_framework_repo_cli` in release lane `q7f99ec`, with manifests inside the held cut. The artifact-derived dep-info names and file SHA-256 digests are `semio_framework_repo_test_runner-d57da070015693e1.d` / `2728f611efd794276bf11f7a098df246b24de424dc810d112f193c5a0de6e78e` and `semio_framework_repo_cli-640077fb29993fdb.d` / `b04b8afbc35402e0294030ac5cc9792443d99f98b7701c6d5e14c72bce84c6ea`. Inspection run `20261210T045644313Z-54820-8blxhi` identified the actual compiler's BLAKE3 rows and lengths. Independent run `20261210T045701555Z-56304-vamaoy` verified both dep-info digests, then recomputed the four input sizes, BLAKE3 with the installed third-party `@noble/hashes` implementation, and SHA-256 against the retained source and receipt pins. All four passed. This supplies independent local, same-producer compiler input evidence for the fixes. It does not substitute for the final executable receipt or the retained complete Cargo packet.


## Registered replay queued at 05:02 UTC

The installed-worker check uses the exact frozen source and registry, matches binary size and SHA-256 against the active release and pair receipts, and runs an independent real tool-dispatch challenge. It verifies the pointer again after both checks. On the still-active older release, the expected previous generation yielded a pending result (`20261210T050041757Z-75587-abzrkm`); treating that release as a candidate correctly rejected its different source (`20261210T050041749Z-75588-836ib5`). A direct control against the previously installed binary returned the exact challenge, exit zero and no stderr (`20261210T050107732Z-77679-7m9vrt`).

A single managed watcher `20261210T050218581Z-83403-api2gx` will wait up to 30 minutes for the active pointer to change. The short deadline control stopped before dispatch (`20261210T050217479Z-83294-6ok1le`). The live watcher must authenticate the candidate's exact cut and tool response before it calls the two ordinary `test-file` routes sequentially. The wrapper reports command exits, and acceptance requires seeing the four registration and two IFC tests actually execute and pass in the route output. No replays have passed at this checkpoint.


## Fresh release executable passed dispatch at 05:04 UTC

Run `20261210T050401972Z-91990-pvvoxn` read the current compiler's fresh `repo` binary artifact at `.cache/b/r/m/u/l/q7f99ec/t/67f7980c89effebc63c0352bad329a01/release/repo`, compiled against `33cdd0210f1a`. Independently computed SHA-256 `06416b1f5d402373304ef551900c9d395da19d91871ce69425580060f371f74a`. After rechecking this digest, the ordinary lightweight tool-dispatch challenge returned exit zero, exact stdout and zero stderr on this fresh executable in `20261210T050414120Z-92935-zejy6l`. This is the same execution boundary that panicked on the previous candidate. The normal installer and active pointer still have their separate receipt checks. Latest status at this observation showed its release-source activity and the older active pointer.


## Verified installation and first registered replay

The normal installed release is `76833ffcba2bf2d3ff6d53952481b4595c576cb0191259f6dca5b38236ded21f`. The fleet publication and installed dispatcher succeeded. Its bin is 69,079,200 bytes and matches the fresh compiler artifact and staged and installed release digests `06416b1f5d402373304ef551900c9d395da19d91871ce69425580060f371f74a`. The installation receipt from run `20261210T050652904Z-6099-83mmtv` records a clean terminal exit, 1,446 seconds, peak 2,097 MiB, 522 local unit restores, and 88 compiled units. The installed release observation commitment is `5e4279b73417de18ae294502b9fa8c389c7e17614374b31a8c18b57436697895`. The queued watcher independently verified the installed binary and exact registry, matched the installed release source and challenge, and started the first registered replay. The actual command reports capturing its own consistent source snapshot. It has not yet run the tests at this checkpoint.

The task-owned source hold was released normally after installed verification and the registered runner's transition to its own capture (`20261210T050711731Z-7748-mrexod`, hold run `20261210T045529913Z-48501-ckrl30` terminal exit zero). No source files were deleted.


## Current registered replay outcome at 05:25 UTC

The installed runner returned an actual `NOT RUN` capacity status for the registered-surfaces route after exhausting its 900-second local capacity bound. That command exited 3; no test ran, passed or failed. The enclosing replay then continued to the IFC round-trip test file, pinned its own snapshot and tool, and selected its declared Cargo route. Both captures reported the same source snapshot `be6844a937a0` and tool pin `92a295488358`. No second-route verdict was available at this observation.

The current enclosing run remains `20261210T050218581Z-83403-api2gx`, with authoritative partial outcome in `20261210T052534634Z-53908-zarvby`. Allow its second route to finish and retry the first route once there is adequate managed headroom. There are separately six verified direct Stdio tests; those do not count as installed registered replay results. No floor was reduced.


## Capacity-aware registration retry queued

Run `20261210T052734549Z-68325-hdgcgj` is the single deferred retry for the first registered file. It waits for the current two-file wrapper to finish, requires its exact registration route to have recorded one incomplete outcome, confirms the verified CLI generation, and observes its normal capacity status. After the ledger shows normal pressure and at least 1,403 MiB headroom, it checks the exact binary hash and calls the ordinary registered command. The registered command remains responsible for actual admission. The watcher holds no build grant while waiting and observes for at most 90 minutes.

The one-second control observed the real previous run still active and exited without running a test (`20261210T052733425Z-68135-v1o4ry`). A completed but unrelated run was refused (`20261210T052733425Z-68134-y5dgoc`). The live watcher reported `awaiting-previous-replay`. No new registration result exists yet.


## Both installed routes deferred after terminal capacity results

The IFC route also exhausted its 900-second admission bound and returned exit 3 with no tests run. The two-route replay then ended as managed state `failed` and wrapper exit 1. This represents two incomplete capacity outcomes. The earlier registration-only watcher stopped with exit 1 on this ordinary managed state without launching any tests. Exact managed outcomes are recorded in `20261210T054207913Z-90101-vzj9am` and `20261210T054227784Z-91773-zyupgo`.

Corrected the ticket-local retry to accept authenticated terminal wrapper state and require an explicit recognized result for each requested route. It waits for the real 1,403 MiB headroom and then runs both incomplete registered routes in order, preserving the active generation and binary hash checks. It submits each test via the ordinary installed `test-file --json` entry point, so the actual runner can report structured inner Cargo test counts. The current watcher owns no build grant while pending.

The exact terminal two-route record selected both pending files and released no command during its one-second observation test (`20261210T054314272Z-95495-sjjv6a`). An unrelated terminated run was rejected (`20261210T054314263Z-95494-vtur4j`). The one active replacement `20261210T054316062Z-95602-ummi8c` verified both incomplete routes and is waiting for memory; the previous retry has ended. Current retry script SHA-256 `64447237f49733191c2a1ce5e9d596967068cc9ffb7e930d22fd67427bc965ea`.

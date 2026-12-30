# Active compiler image and fleet Rust partition

## 13:54 UTC exact-lane recovery

The admitted five-component C28 run on held source `4a1353d02aa9` reached real WASI compilation and then exited on `NativeBuildReserveShortfallV1`. Its compiler image had 2,142,031,872 bytes available against a 2,147,483,648-byte reserve. The host volume still had about 31 GiB free. The compiler deliberately held the warm WASI lane `p99b071` for restart. Its recorded footprint was 3,831,895,905 bytes.

The ordinary unit-cache collection plan found no lanes to remove (`20261227T135046077Z-29280-5uteba`). Exact lane planning found the finished descriptor emitter's `qc3c36b` lane eligible and confirmed separately staged publication and consumer artifacts (`20261227T135236794Z-30352-5tl2db`). The lease-aware exact collector removed that one lane and recognized the warm WASI lane remained (`20261227T135253906Z-30862-8it6io`). Available image space increased from 2,344,360 to 3,855,768 KiB, about 1.44 GiB of physical blocks. The same source cut was submitted for retry.

## 14:10 UTC replacing the undersized compiler image

The same-cut warm retry selected smaller compiler batches. It still stopped on the admitted reserve, with 2,147,352,576 bytes free against the unchanged 2,147,483,648 bytes. The live storage authority quoted 17,072,914,432 filesystem bytes for a newly funded child (`20261227T140331432Z-40566-4sm9ao`), compared with the current 12,348,030,976. The sanctioned replacement is opt-in via `SEMIO_COMPILER_CHILD_REBIRTH=waiting repo tools setup all`. It waits for the image owner, checks the host floor and all lane restart promises, then retires the old image and provisions a newly funded one under the authoritative receipts.

The repaired restart-promise API requires an idle lane, original caller session and agent, exact source snapshot and origin, matching workspace and crate set, and unchanged hold timestamp, all rechecked under the lane claim. The negative pre-implementation run is `20261227T140622265Z-42292-94kq0d`. The real tests passed 44 assertions against existing neutral guard cases and an independent SQLite verdict (`20261227T140720166Z-43367-9sbeht`). This session surrendered only its own failed `p99b071` build promise (`20261227T140808552Z-44199-2r6olq`). Normal unit-cache maintenance then collected that idle lane and left the old image at 7,495 MiB free. The official provision invocation was submitted with the larger supported quote; the physical Pages checkout is independent of these compiler caches.

## Initial partition observation

The active model log identifies warm compiler root `/Users/ueli/.l/3f08/x/p-16c1dec9/m`, with target `t/r`, build lane `u/l/pb57444`, and Cargo home `cargo/home`. The mount was `/dev/disk17s1`; at 07:03 UTC `statvfs` reported 12,348,030,976 bytes total and 5,782,126,592 bytes available. This is a separate mounted image from the fleet status Rust partition reported as 8,588,886,016/8,588,886,016 bytes. Physical host free space is a separate constraint; the two reported capacities cannot be added.

The native compiler store issues `SEMIO_UNIT_CACHE_ROOT=unitCacheRootV1(opened.root)`, and that helper appends `u`; therefore this run uses `/Users/ueli/.l/3f08/x/p-16c1dec9/m/u`, not the fleet reader default of `<rust partition>/u`. Its warm generation also keeps reports and stage cache under its selected compiler store. The fleet Rust partition can still affect other consumers; this observation does not characterize them or guarantee remaining space for the active build.

Managed compiler admission holds the persistent image and storage reservation. Its headroom recovery calls `relieveUnitCacheHeadroomV1` under that original reservation, collecting idle units and eligible lanes, and the component driver has bounded out-of-space retry. Physical allocation regrowth is restricted to the canonical whole-image writer and authenticated storage custody; no safe independent live resize or explicit CLI command was established in this audit. Normal `repo cache gc` is an existing managed cleanup route, but it is a separate admitted maintenance job with its own scope and should not be assumed to grow or reclaim the currently held compiler image. Do not manually detach, resize, remove lanes, or delete cache entries under the running build. No mount, resize, cleanup, service change or build action was performed.


## XLSX generated-source admission message

The `process.source.generated-needs-compiler` line for `semio-s-artifact-stdio-xlsx-worksheet-functions` is the compiler memory estimate fallback, not a fatal source admission: `native-build/🎟️admission/🟦️.ts:640–652` catches the closure-reader refusal and `sourceKlocV1:665–685` counts the unit source directory. The same message occurred for serde and serde_core. In held cut 3b2779, the package manifest points to `../../build.rs`; that actual file exists and generates `OUT_DIR/worksheet_functions.rs` from adjacent `🔣️.json`, which the library includes. The diagnostic does not establish that the real build script or include completed; this attempt was cancelled separately.


## Channel 28 emitter lane refusal

Run 20261227T075906792Z-23771-0p71ny failed before descriptor emitter lane qf5f8e7 started: `ELANEGROWTH`, shortfall 275,599,637 bytes after managed idle-lane/incremental/target reclaim. The message reported 7.1 GiB free, 1 GiB floor, 4.6 GiB reserved by running lanes, and 1.7 GiB estimated growth including safety margin. At 08:04 UTC the image had 7,602,958,336 bytes available of 12,348,030,976, and host had 29,180,948,480 bytes available; these raw figures do not subtract reservations. The clean supported action is wait for competing lane reservations to retire and retry the same held-cut command, allowing `withLaneRetentionV1` and `admitLaneGrowthV1` to remeasure and reclaim with custody. `--minimum-lane-free` adds a floor; raising it does not relax the growth estimate. The error also mentions a budget-policy increase, but no independently verified safe live resize command was established. No image, lane or ledger was changed.


At 08:06 UTC a bounded raw read of the default `~/Library/Caches/semio/host-capacity/growth-reservations` found no JSON rows. This later observation cannot establish whether the earlier 4.6 GiB was live or stale, or whether the failed worker used an environment override. Each row has an image, lane, bytes, timestamp and owner PID/start identity; the admission reader discounts dead/abandoned rows and decays outstanding growth. That reader also deletes stale or invalid files, so it was not invoked for this read-only audit. A raw bounded directory read plus OS PID/start identity comparison is the appropriate observation; exact effective directory and timing are required for an authoritative attribution.


## Verified compiler image replacement

The existing compiler holder released the shared image lease 293 seconds after the replacement request started waiting. `SEMIO_COMPILER_CHILD_REBIRTH=waiting repo tools setup all` (run `20261227T140945769Z-46001-bm67dl`) then took an exclusive lease, retired the old 11,776 MiB compiler child, and reported a new 16,282 MiB child at the same registered path. A separate filesystem observation returned 15.900 GiB total and 15.859 GiB available before the fresh compilation. The retained source cut and Pages checkout live outside this child. The setup command subsequently exited with a separate closed-plan validation error for the `norms-web` role, after the successful image birth.

The Norms model build restarted from immutable source cut `4a1353d02aa9ec2243cde3f5ed6c5808cb4281d8552df7bf37711184d1bcc719` with three Cargo jobs. This recovery uses normal storage custody and the existing host capacity floor. It does not lower the compiler free-space reserve. The first status observation during the retry showed a normal host memory sample with the Warden in calm enforce mode.


## Cold-storage prediction after replacement

The held five-model cut passed all 2,078 source units in the new image. Storage admission then refused the first batch before any unit compiled. It predicted 21,488 MiB plus the 2,048 MiB write reserve against 14,942 MiB available. The fresh image contained no unit-output observations; the predictor used its declared per-kind cold values. Independent receipt inspection confirmed the parent is pinned to 16 GiB, so increasing the machine cache budget or replacing the child again cannot fund a larger child under this parent.

The immutable cut's smallest Norms dependency set by an unfiltered lockfile walk is the Energy model. Its exact managed compilation likewise stopped before any units ran: 18,960 MiB predicted plus reserve against 14,944 MiB available. Marginal estimates for later batches in the five-model run subtract units charged to earlier batches and cannot substitute for a component's standalone estimate. A smaller existing production model is being exercised through the same scoped compiler to obtain genuine output observations; the write reserve stays at 2,048 MiB.

At 14:28 UTC, host capacity reported normal pressure, a 2,457 MB admission floor, a calm enforcing Warden, and about 42.3 GiB of host disk headroom before the separate image limits. Doctor's lease, capacity and process probes returned zero findings. Fleet worker g1-m07 appeared ready in the summary, but its exact readiness gate refused work pending a successful promotion. Its live mesh also showed load 13.53 and 23,983,886,336 bytes free.


The `stdio-media` release model was also refused cold before compiling, at 15,344 MiB predicted plus reserve. Its supported prototype profile had no previously published descriptor emitter. The normal prerequisite opened the managed artifact compiler and admitted its real 619-unit native build. At the first positive measurement check, the component telemetry journal contained 118 complete records, including 107 built library observations and two proc macro observations; the 16 MiB cold library fallback was much larger than the sampled median. This is observed output on this host from the compiler's own writer. No old history was imported and no estimate or reserve was overridden. The existing release emitter remained published separately.


The prototype artifact compiler left 1,073 complete positive output measurements in the current child. Its own command was interrupted during provenance reads once enough observations were secured (`20261227T144134315Z-97732-x5e2s3`, command exit 130). It produced no prototype publication. The release descriptor emitter already exists in the separately managed products store. The five-model retry queued for 78 seconds under host capacity before admission and then reopened the same retained source cut. Its next storage decision uses the ordinary history reader and planner. The replacement child still enforces the same reserve.


The repository marked the exact idle prototype lane `q40aed5` eligible (`20261227T144308399Z-1359-ftpbv6`). Managed collection removed that lane and reported 12,934,496 KiB available in the compiler image (`20261227T144319710Z-2040-zlpe8k`). The command verified its telemetry journal was nonempty before and after the operation. The release retry verified the existing release descriptor emitter, admitted all 2,078 sources, and calculated two batches using measured compiler history. It predicted 7,379 MiB and 4,550 MiB respectively, against 8,993 MiB available above the unchanged write reserve when it sized the batches. The first cold forecast had predicted 21,488 MiB for one component. These are storage forecasts. Actual compilation and publication remain observed separately.

## Reclaim before the next channel-28 model pass

During the corrected native emitter build the shared image had 8,362 MiB free, below the earlier 7,379 MiB model batch forecast plus its 2,048 MiB write reserve. Observation found prototype MCP lane `qf3ff80` at about 6.95 GB logical. The repository assessed that exact lane as eligible in run `20261227T155512471Z-20018-40u6hv` and removed it under the managed collector in run `20261227T155545421Z-27738-frntxh`. The current release emitter lane `qf175a9` remained present and continued to 539 compiler artifacts. The independent filesystem check reported 12,201 MiB free after collection. Allocated-space return differs from the lane's logical byte count.

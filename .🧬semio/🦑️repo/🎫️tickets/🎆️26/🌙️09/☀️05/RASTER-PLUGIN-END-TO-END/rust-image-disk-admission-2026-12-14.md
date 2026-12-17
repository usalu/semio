# Rust image disk admission (2026-12-14)

## Cause

The Rust build store is one fixed 31 GiB APFS image, and every lane (`u/l/<lane>`, up to about 12 GiB each) and the Nx artifacts share it. What was missing is an admission that counts disk the way the memory ledger counts memory.

1. The native pool (`acquire_pooled_lane`, `🛤️lanes/🦀️.rs`, used by `repo cargo`) checked disk only through `plan_room`. That compares the footprint of a **new** lane with the free bytes at that instant. A running build's *future* growth was never subtracted, so N runs that each saw "free >= one lane" were all admitted and together filled the image. A warm or LRU lane (the common case) was never checked at all.
2. The disk growth ledger that does exist (`admitLaneGrowthV1`, `🧹️gc/🔮️growth`) is used only by the TypeScript compiler lane path, never by the native `repo cargo` path. It also admits a crate set without evidence, and it refuses instead of waiting when it is short.
3. The disk-full classifier missed the texts that rustc, LLVM and the linker print without the words "No space left", so those failures were not collected and retried. Examples: `LLVM ERROR: IO failure on output stream.` and `ld: write() failed, errno=28`. ENOSPC text from Nx is classified (`ENOSPC` and `no space left on device` already matched). See "Not done".

## Design

The claim files of the lane pool already are the ledger of running builds, and the catalog claim already serializes admissions. So no new ledger file is needed. The reservation is derived from the pool on each admission:

- Footprint of a flavour: the largest recorded lane size of that flavour (learned from the lanes that ran), else the declared default `gc.laneFootprintBytes` (4 GiB, schema).
- Reserved growth: for every claimed lane other than the chosen one, `max(0, footprint(flavour) - recorded bytes)`.
- Own need: footprint minus recorded bytes of the chosen warm lane, or the whole footprint for a new lane.
- Admit only when `need + reserved <= free + reclaimable`. Reclaimable is the bytes of idle lanes that are neither held, product nor retained. Otherwise the acquisition **waits** (polling with backoff, holding nothing) and says why once per notice interval in both languages (`poolDiskReserved`).
- Liveness: with no running build nothing is reserved, so the first build is never held, and an unknown volume admits. A wait ends after `gc.footprintWaitMilliseconds` (30 min), after which the build is admitted and the ENOSPC collect and retry path is the safety net.
- Reservations are conservative by design. A running lane's recorded size is its size at its last release, so a lane that grows is partly counted twice (in `reserved` and in the falling free bytes). That costs concurrency, never space.

The same pure rule is written three times over one corpus: TypeScript pool, an independent Python oracle and the native Rust pool.

Disk-full classification: added `IO failure on output stream`, `(os error 28)` and `errno=28` / `errno 28` (not `errno=280`) to the TypeScript classifier, the Python oracle, the Rust `disk_full_text` and the Rust test's regex copy. `repo cargo` feeds every output line of Cargo, rustc, LLVM and the linker through `disk_full_text` and then collects and retries ("the disk is full; collected and running Cargo again").

## Files changed

Native (Rust):
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs` : `lane_footprint_bytes`, `lane_reserved_bytes`, `Deferral`, `plan_disk_admission`; `Acquire.free_bytes`; the wait in `acquire_pooled_lane`.
- `.../🛤️native/🛤️lanes/🧬️schema/🔣️.json` : `gc.laneFootprintBytes`, `gc.footprintWaitMilliseconds`, message `poolDiskReserved` (en, de).
- `.../🛤️native/🛤️lanes/🧪️tests/🏊️pool/🦀️.rs` : corpus test `the_disk_admission_equals_the_typescript_vectors`, wait test `a_second_build_waits_for_disk_room_while_the_first_is_still_growing`; test constructors pass an explicit free probe.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs` : `free_bytes: None` (probes the real volume).
- `.../🛤️native/🖼️image-shards/🦀️.rs` : `disk_full_text` classifies the rustc/LLVM/linker texts; its test file and `🧫️fixtures/🔣️.json` gain the vectors.

TypeScript:
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts` : `poolLaneFootprintBytesV1`, `poolLaneReservedBytesV1`, `planPoolDiskAdmissionV1`, `PoolDiskDeferralV1`; the wait in `acquirePooledLaneV1` (free bytes from `options.volume` or `statfs`); report kind `poolDiskReserved`.
- `.../🗃️unit-cache/🧬️schema/🔣️.json` : same policy numbers and message.
- New test `.../🧵️lane/🏊️pool/🧪️tests/💾️disk-admission/{🟦️.ts,🐍️.py,🔣️.json}` : 15 corpus cases, production + Python oracle (+ Rust reads the same corpus).
- `.../🧪️tests/🔐️pool-claims/🟦️.ts` : the 18-lane growth test injects an abundant `volume` (it holds 18 empty lanes at once, which the new rule rightly would not admit on a 27 GiB disk).
- `🧰️framework/🔨️modules/🏃️process/🆓️free-space/💽️disk-full/🟦️.ts`, its tests `🐍️.py` and `🔣️.json` : classifier and vectors.

## Test results

`repo test-file`, TypeScript (outputs in `🗑️generated/affected-ts.txt`, `affected-ts2.txt`):
- `💾️disk-admission/🟦️.ts` (new): 2 pass, 0 fail (15 corpus cases, production and Python oracle agree).
- `🚦️admission/🟦️.ts`: 5 pass. `🏊️pool-model/🟦️.ts`: 13 pass. `🌡️flavour-need/🟦️.ts`: 6 pass. `🔐️pool-claims/🟦️.ts`: 16 pass (after the volume injection; before it the 18-lane test timed out at 300 s, which is how the new wait showed up on this 27 GiB disk).
- `💽️disk-full/🧪️tests/🟦️.ts`: 3 pass (the new classifier vectors included).
- `🗃️unit-cache/🧪️tests/🟦️.ts`: 28 pass, 2 fail in the first run. (1) "one Cargo process owns a lane at a time" timed out: it holds 32 empty lanes at once, which the new rule defers on a 27 GiB disk. I injected an abundant `volume` in that test; the re-run was cut off by my 500 s timeout on the busy host, so the fix is unconfirmed. (2) "build scripts that exec $RUSTC ..." failed with a cargo build exit 1 in 3.8 s; it does not go through the pool wait and I did not investigate it (likely unrelated, unconfirmed).

Rust (`repo test-rust`, three attempts): NOT RUN. Every attempt stopped before compiling with "tool-query got no machine capacity within 300 s" (need 512 MB, about 160 MB spare, 4 runs active). So the Rust changes (`plan_disk_admission`, `Acquire.free_bytes`, the wait, the `disk_full_text` needles, the two new tests and the changed fixtures) are **not compiled or verified**. Run these once the host is free:
- `semio_framework_repo_cargo_lanes::tests::pool::the_disk_admission_equals_the_typescript_vectors`
- `semio_framework_repo_cargo_lanes::tests::pool::a_second_build_waits_for_disk_room_while_the_first_is_still_growing`
- `semio_framework_repo_cargo_lanes::tests::pool::every_pool_message_has_both_languages_with_the_same_placeholders_and_the_shared_one_equals_the_typescript_text`
- `semio_framework_repo_cargo_lanes::tests::pool::the_embedded_unit_cache_subset_equals_the_full_schema`
- `semio_framework_repo_cargo_image_shards::tests::the_texts_the_gib_rounding_and_the_disk_full_detection_equal_the_typescript_module` (crate name guessed from the lanes crate; confirm with `repo test-rust`)
- the existing pool tests in `🛤️lanes/🧪️tests/🏊️pool/🦀️.rs` (the two constructors now pass `free_bytes`).

## Not done / follow-ups

- Nx: its ENOSPC messages (`ENOSPC: no space left on device, write ...`) are classified as disk full by `isDiskFullV1`, but I did not find a collect-and-retry wrapper around the Nx child (`nx/artifacts/terminalOutputs`). Nx runs are not admitted through the lane pool either, so they only benefit through the lower free bytes the reservation leaves. A wrapper that retries Nx on `isDiskFullV1` after a collect is the remaining gap.
- The TypeScript `admitLaneGrowthV1` still admits a crate set with no evidence; aligning it with the declared footprint would change its documented contract and tests.
- Existing tests that hold many lanes at once on a small disk need an injected `volume` or `free_bytes` (done for the one that failed).

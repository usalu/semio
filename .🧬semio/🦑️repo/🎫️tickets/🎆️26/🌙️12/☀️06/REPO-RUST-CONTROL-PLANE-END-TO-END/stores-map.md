# Stores orchestration map (2026-12-09)

What `cpp`, `setup deps` and `release` need from the TypeScript storage stack, and how much of it already exists in Rust. Sizes are TS lines outside tests; Rust lines in parentheses.

## Layers, top to bottom

| Layer | Where | Size | Rust today |
| --- | --- | --- | --- |
| Tooling store (`withRepositoryToolingStoreV1`) | `⚡️caching/💾️storage/🔒️enforcement/🛠️tools` | 70 | none; it is a view of the cache store |
| Cache store and partitions (open, reservation, publication, reset, refresh, headroom, carry) | `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening` | about 4,600 together with budget | identity check only (`semio-framework-repo-cache-store`, `cache-custody`, `cache-elastic`, `cache-budget`) |
| Native storage platform (`🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage`) | image, platform backends, publication, cleanup, fixed images, funding, journal | about 8,000 | about 950: `🍎️image` growth (612), `📁️directory` growth (318), schema |
| Issued resource control, leases, capabilities | `🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing`, `🔒️leases` | small | lease and capacity crates exist and are reused |
| Pinned native tools | `⚡️caching/🚀️bootstrap/🛠️tools/🧰️native` | 340 | done: `semio-framework-repo-native-tools` |

Largest storage-platform parts still in TS: `🍎️image` 1,926 (612 Rust), `🌐️platform` 1,304, `📤️publication` 1,245, `📁️directory` 903 (318 Rust), `🧹️cleanup` 465, `🧱️fixed` 316, `🔌️backends` 267, `💰️funding` 187, `📜️journal` 174.

## Consequence

The tooling store cannot be ported alone: it is the cache store opened for the `tools` partition, and that store holds a funded reservation, the physical image identity, a kernel-exclusive writer custody and carried resource control. Dropping any of these for `cpp` would weaken a custody guarantee, so the port keeps the layering and goes bottom-up.

## Slices

1. Contract and schema of the storage platform (`📋️contract`, `🧬️schema`, `🔒️mapping`, `🧾️metadata`, `📏️measurement`, `🔌️port`, `🎟️owner`): types become schema-first Rust crates; the TS keeps reading the same schema.
2. Backends and images: `🔌️backends`, `🍎️image` (remaining 1,300), `📁️directory`, `🧱️fixed`, `🌐️platform` per host.
3. Funding, journal, publication and cleanup (`💰️funding`, `📜️journal`, `📤️publication`, `🧹️cleanup`).
4. Cache store opening, reservation and partitions; then the tooling store view.
5. `cpp` and `setup deps` on top, then deletion of each TS layer once its last caller moves.

Each slice is tested against the existing TS tests' language-agnostic fixtures with the third-party oracles they already use.

## Status

Slice 0 (pinned native tools) is done. Slices 1 to 5 are open; together they are roughly 12,000 TS lines of custody code, so `cpp` and `setup deps` cannot land before slice 4.

## Slice 1 progress (2026-12-09)

Design basis: the sibling layout of `rust-image-wedge.md` (a funded child is `<parent directory>-<hash>`, never inside its parent; `requireNativeStorageChildPathV1` and `📍️sibling`). The old nested layout is not ported.

| Crate | From | Tests |
| --- | --- | --- |
| `semio-framework-native-storage-sibling` (`💾️storage/📍️sibling`) | `📍️sibling/🟦️.ts` | 3: schema constants, the shared corpus placement, inverse, refusals and bad hashes against the Python oracle `🧪️tests/🐍️.py`, and the mounted-root rule |
| `semio-framework-native-storage-measurement` (`💾️storage/📏️measurement`) | `📏️measurement/🟦️.ts` | 3: the fixture totals (logical bytes, files, directories, reservation 524288), progress once per 256 entries with cancellation at every entry, and refusals for overflow, symlinks, hard links and invalid options |

Differences: the Rust measurement is synchronous with a `progress` callback and a `cancelled` closure instead of the async lease control; off Unix it rounds allocation to 4096 bytes because `blocks` does not exist there.

Not a line-for-line port: `🔒️mapping`, `🧹️cleanup/📋️state` and the journals rely on module-private `WeakMap` tokens and `AsyncLocalStorage` frames for unforgeable custody. Rust expresses the same guarantee with RAII guards that borrow their parent guard, so those layers are redesigned per type, with the TS tests' fixtures as the oracle.

## Live runs owed (mount-dependent code)

Attach, mount, detach, remount, stranded-volume recovery and the shard mount paths cannot run while diskarbitrationd is wedged. They will be built behind a scripted `Port` (the same pattern as the TS fake ports) and these live runs stay owed until the host recovers: attach and mount of a fresh sibling image, detach with a holder census, stranded remount, shard mount.

| `semio-framework-native-storage-backend-selection` (`💾️storage/🔌️backends/🧭️selection`) | `🧭️selection/🟦️.ts` | 2: every row of the shared fixture against the authored expectation and the Python oracle `🐍️.py`, and the schema declarations |

Next in slice 1: `🧾️metadata`, `🔌️port`, `🎟️owner`, `🌐️platform/📋️contract`.

## Measured volume of the remaining storage TS (2026-12-09)

`💾️storage` holds about 1.6 MB of non-test TypeScript. The largest owners: `🧹️cleanup/🎛️command` 150 KB, `🧱️fixed` 142 KB, `📤️publication/🌐️platform` 132 KB, the storage index 82 KB, `📤️publication/🎟️owner` 69 KB, `🍎️image/🧩️shard` 53 KB, `📤️publication/🎟️owner/📨️envelope` 53 KB, `🧹️whole` 45 KB, `🌐️platform/📋️contract` 40 KB, `📁️directory/📨️envelope` 34 KB, `📜️journal` 15 KB. The journal types (`NativeStorageAllocationV1` and the state/backing records) are the dependency of `🎟️owner`, `🔌️port`, `🧾️metadata`, `🌐️platform/📋️contract`, so the next crate is `📜️journal` (schema-first records plus the append/descendant/revision rules), then `🔌️port` and `🎟️owner` on top of it.

## Slice 1, crates 4 to 6 (2026-12-09)

| Crate | From | Tests |
| --- | --- | --- |
| `semio-framework-native-storage-journal` (`💾️storage/📜️journal`) | `📜️journal/🟦️.ts` state machine and `💰️funding/🔁️replacement/📋️model` | 6: shared `🧪️tests/🧫️fixtures/🔣️.json` cases against the SQLite oracle `📜️journal/🧪️tests/🐍️.py`, checkpoint replay, persistent-state rule, rebudget/regrow, replacement funding (reserve, abort, atomic settle), forged funding and child refusals |
| `semio-framework-native-storage-owner` (`💾️storage/🎟️owner`) | `🎟️owner/🟦️.ts` | 2: quote bounds of `🔣️schema.json`, single/ambiguous/disagreeing owner allocation |
| `semio-framework-native-storage-port` (`💾️storage/🔌️port`) | `🔌️port/🟦️.ts` | 2: scripted port covering the whole contract, cancellation before effects |

Not yet ported from the journal: the journal projection cache (`createNativeStorageJournalProjectionV1`, text line parsing with the bounded cache) and the `readNativeStorageDataV1` schema admission; the Rust types are closed by `deny_unknown_fields` and explicit checks instead.

Typecheck cause found: `repo run @semio-tech/framework-actor-rs:typegen` failed with "Native storage journal .cache/b/n/m/storage-events.jsonl line 4 refused" because the cache store journal on disk was written by the pre-sibling generation (`namespace-created` events, child records without `version`, `allocation`, `parentIdentity`). That failure made the earlier typecheck exit with the loan-deadline error. The stale journal was moved aside and its copy was deleted once the self-heal was recorded in `rust-image-wedge.md`; the store opens fresh. The typecheck was rerun afterwards.

## Slice 1 completed, `🧱️fixed` dependency finding (2026-12-09)

| Crate | From | Tests |
| --- | --- | --- |
| `semio-framework-native-storage-metadata` (`💾️storage/🧾️metadata`) | `🧾️metadata/🟦️.ts` | 4: flush of a physical directory, escape and relative paths, symlinked ancestor, cancellation at every check |
| `semio-framework-native-storage-platform-contract` (`💾️storage/🌐️platform/📋️contract`) | image root, service entries, envelope, bounded inventory, `requireNativeStoragePathV1`, `requireNativeStorageChildPathV1` | 5: ImageProtocol constants, envelope table, bounded inventory, boundary admission, sibling child admission. The path admissions have hand-checked rows only; the Python oracle covers the sibling part through the sibling crate. The many `read...V1` schema admissions of the contract file (protected parent, maintenance, payload, input batch) are not ported yet; they move with their consumers. |

`🧱️fixed/🟦️.ts` (142 KB, 301 dense lines) imports `🔒️mapping`, `🌱️birth`, `🧹️cleanup/*`, `🧹️whole`, `📥️borrower`, `🛂️root-capability`, `🔌️retirement-backend`, `📄️retirement-file`, `⏱️verification`, `🌐️platform/{⏳️wait,🔒️state-child,🥾️boot}`, `📁️directory`, `📜️script` and the process leases and routing. None of those exist in Rust, so `🧱️fixed` cannot be ported first without stubbing its whole dependency cone. Revised order inside slices 2 and 3 (bottom-up): `🔒️mapping` (grant queue, owner slots), `🛂️root-capability`, `🌱️birth`, `📥️borrower`, `⏱️verification`, `📄️retirement-file`, `🧹️cleanup/📋️state`, then `🧱️fixed` and `🧹️whole`.

## Slice 2, bottom-up start (2026-12-09)

| Crate | From | Tests |
| --- | --- | --- |
| `semio-framework-native-storage-mapping` (`💾️storage/🔒️mapping`) | `🔒️mapping/🟦️.ts` | 6 green: schema bounds (32 owners, 32 pending, 64 descendants), 100 concurrent reads inside the owner table, 32 readers inside together with the 33rd waiting for a slot and not the lease, exclusive writer excludes readers and cancels, closed or over-full transaction refused, binding admission. The grant is a `Leases` port (`Local` is the in-process implementation); the kernel-lease implementation over the existing Rust lease crates is owed. The TS `AsyncLocalStorage` frames are replaced by the guard value. |
| `semio-framework-native-storage-root-capability` (`💾️storage/🛂️root-capability`) | `🛂️root-capability/🟦️.ts` | 4 green, mirroring the TS tests with an explicit `Host` value |
| `semio-framework-native-storage-birth` (`💾️storage/🌱️birth`) | `🌱️birth/🟦️.ts` (protocol, cleanup decisions, charge, unborn reservations); `🧾️claim` and `🧾️claim-records` not yet | 4 written, SQLite oracle `🧪️tests/🐍️.py` for the unborn cases; not yet run (the repo install single flight held every cargo call) |

Typecheck: three runs ended without a verdict. Run 3 (`557d4d71`) died with "Original Script process terminated" and run 4 with "Original resource loan deadline exhausted" after its SIGTERM; `~/Library/Caches/semio/host-capacity/warden/cancelled/` holds no entry for either (only two cargo runs, a fleet `repo` release build and one graph owner-pool child at 03:40), so no warden kill of an in-grant typecheck is recorded.

## Slice 2, crates 4 to 6 written, tests pending the repo install (2026-12-09)

| Crate | From | Tests written |
| --- | --- | --- |
| `semio-framework-native-storage-retirement-file` (`💾️storage/📄️retirement-file`) | `📄️retirement-file/🟦️.ts` | 4: the 7-case fixture `🔣️.json` replayed through a file system port, each case also checked against a Python SQLite byte-length oracle; pauses `[10,40,160]` from the descriptor schema and concurrent-edit refusal; rescan adopts only identical bytes; real file system refuses links, hard links and oversize |
| `semio-framework-native-storage-verification` (`💾️storage/⏱️verification`) | `⏱️verification/🟦️.ts` | 4: `🧪️tests/🔣️.json` pending/settled/gate vectors, double end, closed vocabulary, a failing observer cannot change a result or replace a primary error. The ambient `AsyncLocalStorage` observer is an explicit `Observation` value that `close()` retires. |
| `semio-framework-native-storage-cleanup-state` (`💾️storage/🧹️cleanup/📋️state`) | `🧹️cleanup/📋️state/🟦️.ts` | 7: the 16 continuation schedules (TS validates the same expectations with an independent SQLite relational trace), 6 operation admission cases, 18 command cases, 28 receiver cases, funding and terminal deadline, preparation, successful retirement, terminal close |

`📥️borrower` is not ported: it is the process-lease custody layer (accepted terminal and cleanup loans, issued controls, `AsyncLocalStorage` frames) and needs the Rust lease custody types; the `Leases` implementation on the shared registry now exists (`Registry`). `🌱️birth` first run exit 1 (cause not captured, the run was queued behind an install) is in the pending batch `b3`.

## Slice 2, crates 7 to 10 written, untested (2026-12-09)

| Crate | From | Tests written |
| --- | --- | --- |
| `Registry` in `semio-framework-native-storage-mapping` (replaces the rejected `Kernel`) | shared lease registry grant | 2 (untested): acquire, renew, release on the SAME on-disk protocol as the TS owner: `<lease dir>/<sha256 resource>.sqlite` rollback-mode SQLite files under SQLite's own byte-range locks, with the shared directory-admission resource. New `Lease` (`🔒️leases/🗃️transaction/🔑️lease`) extends the existing read/write transactions: `try_acquire(dir, resource, exclusive, cancelled)` (creates the admission and resource image when absent), `renew` (identity re-check plus idle-clock touch), `release`/drop (touch through the held descriptor, 60 s resolution as the TS idle policy). Dead holders free the kernel lock, so stale takeover is the kernel's, identical in both languages. Interop tests (real SQLite peers via rusqlite, the system SQLite the TS layer uses): Rust exclusive/shared vs SQLite shared/exclusive in both directions, a killed SQLite holder and a killed Rust holder are taken over, created files pass `integrity_check`; plus the earlier node:sqlite script `lease-ts-interop-check.mjs`. Fairness queue tickets are not taken by this acquire (try-loop, 20 ms), as the TS non-queued path. |
| `semio-framework-native-storage-borrower` (`💾️storage/📥️borrower`) | `📥️borrower/🟦️.ts` | 5: 100 queued outermost operations, refusal of a queued one on close with drain of the accepted 32, 100 nested operations in a frame, failures reported after confirmed release, operation identity. Cleanup loans, accepted terminal custody and issued controls are not ported (they need the owned-execution layer). |
| `semio-framework-native-storage-retirement-contract` (`💾️storage/🧹️cleanup/♻️retirement/📋️contract`) | journal derivations and disposable run | 4: exact retirement bytes for an empty or bound allocation, refusals, successful-child journal, run sequencing with first-failure reporting. The `lsof` descriptor censuses (`requireNativeSuccessfulChildReadersV1`, inactive capsule readers) need owned command capture and are owed. |
| `semio-framework-native-storage-mount-directory` (`💾️storage/🌐️platform/📋️contract/📂️mount`) | `📂️mount/🟦️.ts` | 6: mode table, 9 binding cases, closed receipt shape, guard after detach, preflight and ancestry, bare mount point |
| second oracle for `cleanup-state` | `🧹️cleanup/📋️state/🧪️tests/🐍️.py` | the TS relational SQLite trace as a Python script; it matches all 16 authored expectations, and the Rust test compares its own trace to it |

`🧹️whole` (45 KB) is not started: it sits on `📂️mount`, `🪶️extent` (one line), `🥾️boot` ancestry, `📁️directory` anchors and `🍎️image/🧩️shard`; it follows those.

All new crates are queued in one cargo batch, which has failed twice because the machine-wide `repo` install was SIGKILLed once and cancelled by host capacity once (exit 130, "Waiting for host capacity was cancelled by SIGTERM").

## Slice 2, crates 11 to 13 and the lease write side (written, untested: the repo install was SIGKILLed again, exit 137, third time)

| Crate | Ports | State |
|---|---|---|
| `semio-framework-native-storage-extent` (`🪶️extent`) | `nativeImageBackingAllocatedBytesV1` | 2 tests: declared extent; sparse file keeps its pinned allocation while content changes. |
| `semio-framework-native-storage-retirement-backend` (`🔌️retirement-backend`) | persistent/fixed retirement strategy and its binding | 1 test: unbound refusal text, kind selection by mounted volume, rebinding. Trait takes `&dyn Any` where TS passes `unknown`. |
| `semio-framework-native-storage-whole-decisions` (`🧹️whole/⚖️decisions`) | the pure decisions of `🧹️whole`: journal verdict, remaining-subset, identity rebinding, evidence, payload roots and bound, projected path, crossing text, detached mount | 4 tests on the shared `🧹️whole/🧪️tests/🔣️.json` and `🔢️mount-inodes.json`, compared with a Python sqlite3 oracle `⚖️decisions/🧪️tests/🐍️.py` (the TS side uses Ajv, SQLite and Python the same way). Not ported yet from `🧹️whole`: capture, resume, disposal, intent publication (need `📁️directory` anchors, `🥾️boot` ancestry, `🍎️image/🧩️shard`, owned execution). |
| `Lease` in `semio-framework-process-lease-transaction` (`🔒️leases/🗃️transaction/🔑️lease`) | acquire/renew/release on the TS on-disk protocol | see the `Registry` row above; `Kernel` and its `.lock` files are deleted. |

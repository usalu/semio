# 🧺️ Slice 4: native writer of the products partition

`P` = `…/📚️library`, `St` = `P/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store`, `N` = `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage`. Patch: `4-products-writer.patch`. Not compiled, Rust tests not run; the oracle passes (15 cases, 4 messages).

## a. Leases

- A TypeScript run holds `native-fixed-image:<image>` **shared** for the lease image (in `.cache/b/c`) and the products image (in the lease namespace) as long as the store is open (`N/🧹️cleanup/🎛️command/🟦️.ts:552`, `St/🟦️.ts:335`). Mapping is taken shared per physical check only (`…/🟦️.ts:540`), the journal per read or append (`N/🟦️.ts:99,123`).
- Maintenance, raising a cap, reset and image retirement need the image **exclusive** (`St/🟦️.ts:389,405`, `N/🍎️image/🟦️.ts:43`); growth takes the same lease once without waiting (`N/🍎️image/🪜️growth/🦀️.rs:104`). The engine's collector only takes it shared (`P/🏗️build/🔧️tools/🐙️semio/🔌️backend/🟦️.ts:61`).
- `read_repository_charge` holds **more**: image and mapping for the whole body, with `Held` also the journal (`St/🔒️custody/request.rs:211`). `Held` for hours is wrong: a journal append (exclusive) would wait for the whole run and later readers would queue behind it. It also fails a long body afterwards: every partition receipt, the boot ledger and the 5-minute sweep stamp are rechecked (`budget.rs:156`, `boot.rs:133`), and all of them move legitimately. So the writer does not use it. It holds the two images only, takes mapping per `recheck()`, and reads the journal as a snapshot.

## b. Charges

Nothing per run. The products charge is one standing `artifact-publication` allocation plus `products.json`; reopening recovers it read-only (`St/🎟️reservation/🟦️.ts:86`, `N/🟦️.ts:181`). Only the first opening writes (`…/🎟️reservation/🟦️.ts:94`); an uncharged store is refused here (`record-absent`). Admission stays honest: the allowance is already booked and the volume bounds the bytes. The engine's share of it stays the engine's rule (`backend/🟦️.ts:42`).

## c. Cases

| State | Result |
| --- | --- |
| lease or products image not born | `not-born`, nothing created |
| born, not mounted (this Mac) | `not-mounted`, nothing created, nothing attached |
| plain directory backend | admitted (never "not mounted") |
| Linux | as directory backend; boot id from `/proc` |
| Windows | `platform-unsupported` |
| image sweep stamp absent or stale | admitted |
| boot ledger absent, not committed or of another boot | `store-refused` (`boot-ledger-absent`, `boot-not-committed`) |
| anything else (busy, charge, identity) | `store-refused` with the store's reason code |

`Err(NoBuildCache)` means the body did not run. Once it ran, its value is returned; a custody that fails afterwards is only reported to `progress`.

## Step 3: attach is not written

`N/🍎️image/🔗️attach/🦀️.rs:57` only runs the attach command and writes markers. Before it, TypeScript (`N/🧹️cleanup/🎛️command/🟦️.ts:415`) settles boot and publication, recovers torn receivers, binds receipt, backing and mount folder, checks mount owners and reads the kernel inventory. Rust's inventory reader requires exactly one row for the backing (`St/🍎️mounted/🦀️.rs:50`), so it cannot prove "not attached". Attaching natively needs that absence proof, the pre-attach admissions and the exclusive image and mapping custody around them: new kernel and `hdiutil` logic, a slice of its own.

## Decided: no image sweep stamp

The writer demands the committed boot ledger (`boot::committed_ledger`), not the 5-minute sweep stamp; `BootAuthority` builds on the same proof and still demands both for the graph route (`boot.rs:127`). Reason: the stamp only throttles housekeeping that detaches abandoned images (scratch, or backing absent) and never one whose lease is held (`N/🌐️platform/🥾️boot/🩹️recovery/🩺️heal/🟦️.ts`, `…/📋️plan/🟦️.ts`, schema `leakedImages`). Both images are observed after their leases are taken: the lease image in `request.rs` `read_controlled`, the products image in `products_writer.rs`; both image leases stay held for the body.

## Open for slice 5

- `ProductsWriter` is not `Sync`: recheck and publish from the scheduler thread. `deadline` bounds the whole run.
- A products journal with `persistent-state` rows is refused (TypeScript subtracts them from the charge; Rust expects the full ceiling).
- Overlap: `custody/📦️packages/🦀️rust/Cargo.toml` (cache-gc removal door) is not touched.

## Slice 9: Windows

1. Boot identity for `boot.rs` (`host_boot` answers nothing there).
2. Drop the platform gate in `products_writer.rs`; directory observation and lease files already have Windows paths.
3. Verify queued readers and `materialize` on NTFS; port the fixture (Unix metadata) of the tests.
4. Attach: none, Windows uses the directory partition.
5. Run the shared case file there.

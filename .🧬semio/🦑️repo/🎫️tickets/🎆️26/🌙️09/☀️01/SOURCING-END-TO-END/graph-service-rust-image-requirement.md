# Graph service startup demands the rust cache image: findings

Read-only investigation. No source file, git state, or process was touched.

Paths below are relative to `/Users/ueli/Documents/semio/🧰️framework/` unless stated otherwise. `B` is `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget`.

## Failure in the log

`🗑️generated/cutz-4.log` (near line 71709 to 71899) shows the graph service exiting with `startup-refused (code 1)`. The inner message is:

`The "rust" cache image needs 16384 MiB but the host volume has only 12526 MiB free ... nothing was created.`

The service was in `build:implementation-source` ("Reading the sources of the build implementation") when it failed.

The same log shows a second problem. Lines 29 to 107 show the shared holder `pid 74826` keeping `native-fixed-image:/Users/ueli/Documents/semio/.cache/b/r` for more than 500 s. The graph service waited in queue position 4 the whole time.

## Where the message comes from

- `B/📐️elastic/🟦️.ts:54` builds the text. The class is `ImageDoesNotFitHostErrorV1` (line 51).
- `B/📐️elastic/🟦️.ts:75-76` is `requireImageFitsHostV1`. It throws only when `receipt==="missing"` and `hostFree < requiredBytes`.
- `B/🟦️.ts:48-52` is `requireRepositoryPartitionFitsHostV1`. It passes `required = repositoryPartitionNeedBytesV1(partition)` and the directory receipt from `readImageReceiptBytesV1`.
- `B/📐️elastic/🟦️.ts:79-86` is `readImageReceiptBytesV1`. It reads `<dir>/image.json`. It returns `"missing"` only on `ENOENT`. It does not look at `fixed.dmg`.
- `B/🔣️policy.json` (`elastic.rust`): `floorBytes` = 17179869184 (16 GiB), `needBytes` = 25769803776, `hostFreeReservePercent` = 66. The `partitions.rust.directory` is `.cache/b/r`.

## Question 1: why graph startup touches rust, and why it tries to create

**Creation is reached only when the receipt is absent.** The real image at `/Users/ueli/Documents/semio/.cache/b/r` is present and healthy. Its `image.json` has `maximumPhysicalBytes` 71940702208, and its `fixed.dmg` is 71939694592 bytes. `readImageReceiptBytesV1` would return that number, so no create check would fire for that root.

The failing root is the owned snapshot workspace `/Users/ueli/.l/3f08/o-2d7e2a2b6282/w`, which is the root named in the log stack. Its `.cache/b/` contains only `c`, `l` and `t`. There is no `r`, so the receipt reads as `"missing"` and the create-size gate fires. That matches the log's 16 GiB demand against 12 GiB free. This is the wrong-path hypothesis.

Caveat: I could not find a literal call that passes `"rust"` to `requireRepositoryPartitionFitsHostV1`. The only literal call is `B/📥️opening/🏪️store/🟦️.ts:164`, which passes `"graph"`. Either the running code differs from the current tree, or the caller is reached through a path I did not trace. Confirm the exact call site before patching.

**Why a rust partition is in scope at all.** Two places resolve tools from the rust partition, but both only build paths:

- `🔨️modules/🏃️process/🧰️tools/🔎️resolve/🟦️.ts:80-90`: a `provisioned` locator joins `machinePathV1(host.root, partitions.rust)` with `cargo/home/bin/<exe>` and checks `exists`. No image is opened.
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-setup/⌨️command/🟦️.ts` (around line 76): the `cargo` family returns `repositoryCachePartitionRootV1(root,"rust")/cargo/home/bin/...`. It is again a path only.
- The tool registry declares `wasm-pack` and `wasm-bindgen` with `partition: "rust"` (`🔨️modules/🏃️process/🧰️tools/🔣️.json:2326` and `:2977`).

Neither path opens or creates an image. So the link from `build:implementation-source` (`🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🟦️.ts`, which only reads and hashes sources) to the rust image is not established by the code I read. The rust dependency enters through the graph service's open path or through a cargo/tool step that the service triggers.

**Why "per candidate" is not the cause.** I found no per-candidate image birth. `repositoryCacheBudgetV1` (`B/🟦️.ts:124-135`) computes capacity per partition once.

## Question 2: is the 16384 MiB free-space gate applied to an existing image?

Not when the receipt exists. `requireImageFitsHostV1` is skipped for any `image.json` that parses. The gate is keyed on the receipt file, not on the backing file.

It is applied when `image.json` is absent, even if `fixed.dmg` is present. A detached or receipt-less image is therefore treated as "not born", and the host-space check runs as if creating a new one.

The graph and nx code in the same tree treats a partition as born only when both `fixed.dmg` (or `fixed.dir`) and `image.json` exist: `🔌️nx/📦️graph/🟦️.ts:92`. The rust path does not do that check, so it and the nx path disagree.

## Question 3: recommended clean fix

1. **Graph startup must not depend on rust.** Scope the graph open to the graph partition only. Move any rust or tool-path access to the cargo or tool step that actually needs it, and make it lazy. `B/📥️opening/🏪️store/🟦️.ts:164` already gates the graph partition. Keep rust out of that path.
2. **Resolve partitions from the canonical root, never from an owned snapshot root.** A snapshot workspace (`.l/<id>/o-*/w`) should share the canonical `.cache/b/{r,g,t,...}` through the lease store, not create its own `.cache/b` tree. The lookup should use the root that owns the image.
3. **Attach-existing must be decided before any sizing.** The order in `requireImageFitsHostV1` should be: if `fixed.dmg` or `fixed.dir` exists, do not run the create-size check. Either attach it or refuse with a repair message ("image backing present without receipt; run `repo cache gc` or repair"). Never size a second 16 GiB image over an existing backing file. Use the same "born = backing + receipt" rule that `🔌️nx/📦️graph/🟦️.ts:92` uses.
4. **Keep the 16 GiB floor check for true creation only.** It is a sound check for a genuinely absent image, and its reserve logic (`elasticMinimumV1`, line 32) should be the one that decides, not the raw floor.
5. **Fix the queue starvation seen in the log** (`pid 74826` holding the shared rust lease for more than 500 s). The graph service should time out and report the holder instead of waiting silently.

Tests to add: a case where `fixed.dmg` exists and `image.json` is missing (expect attach or repair refusal, not create); a case where the root is a snapshot workspace with no `.cache/b/r` (expect the canonical root to be used); and a case that proves graph startup never opens the rust partition.

## Files read

- `B/📐️elastic/🟦️.ts` lines 27, 32, 51-55, 75-86, 114-122
- `B/🟦️.ts` lines 44, 48-52, 58-59, 124-135
- `B/🔣️policy.json` (`elastic.rust`, `partitions.rust`)
- `B/📥️opening/🏪️store/🟦️.ts` lines 145-170
- `B/🔌️nx/📦️graph/🟦️.ts` line 92
- `🔨️modules/🏃️process/🧰️tools/🔎️resolve/🟦️.ts` lines 60-100
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-setup/⌨️command/🟦️.ts` lines 67-82
- `🗑️generated/cutz-4.log` (lines 29-107, 71709-71899)
- `/Users/ueli/Documents/semio/.cache/b/r/image.json`, `fixed.dmg` (both present, `fixed.dmg` mtime Dec 9 23:45)
- `/Users/ueli/.l/3f08/o-2d7e2a2b6282/w/` (snapshot workspace; `.cache/b/` has no `r`)

## Outcome: fix and tests

Paths relative to `🧰️framework/`.

### Confirmed call path

The overlay of a source cut (`~/.l/<base>/o-<id>/w`) is made by `withShortLandSourceOverlayV1` (`🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🪟️overlay/📏️short/🟦️.ts`). `withOwnedPlaygroundOverlayChildV1` (`…/📸️cut/🟦️.ts`) starts the child `repo` there with `playgroundChildEnvironmentV1`, which named only `SEMIO_WORKSPACE_ROOT` and `REPO_ROOT` as the overlay. No live root was declared. `machinePathV1` (`🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts`) therefore resolved every `.cache/b/<x>` below the overlay. The overlay holds its own `.cache/b/l` image (a 63 MiB `fixed.dmg` plus `image.json`), which confirms the mechanism.

The graph service started for that root runs `withRepositoryNxStorageV1` (`⚡️caching/💾️storage/🔒️enforcement/🔌️nx/🟦️.ts:87`). That call opens the `rust` partition, because the Nx cache lives in `rust/m/nx`. It reaches `openRepositoryCachePartitionV1` (`📦️budget/📥️opening/♻️reset/🟦️.ts`) and then `requireRepositoryPartitionFitsHostV1`. The overlay has no `.cache/b/r`, so the receipt read as `missing` and the 16 GiB create gate refused with 12 GiB free.

I did not reproduce the failure by starting a graph service, because that would have created images. The new tests cover the two mechanisms separately.

Correction to the open question in the earlier findings: the graph service does use the rust image, as the Nx cache. Dropping it from startup would change the Nx cache design. The fix makes sure it resolves to the real image.

### Fix

1. **Canonical cache root.** `🔨️modules/🏃️process/🏗️build/🏠️machine-state/🧬️schema/🔣️.json` `shared.prefixes` now also lists `.cache/b/r`, `.cache/b/t`, `.cache/b/d` and `.cache/b/p`, next to `.cache/b/l` and `.cache/b/c`. TypeScript and Rust (`🦀️.rs`) both read this list, so they stay in sync. The graph, diagnostics and Nx partitions stay per lane, as the existing vectors require.
2. **Cut children declare the live root.** `playgroundChildEnvironmentV1(environment, root, original)` also sets `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT` to the original checkout. Both call sites pass the original workspace. A cut child therefore shares the real `l`, `r`, `t`, `d` and `p` images and never creates one beside the cut.
3. **Existing backing before size gate.** `requireRepositoryPartitionFitsHostV1` (`⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts`) returns early when any declared backing file (`fixed.dmg`, `fixed.dir`) exists in the partition directory. A backing without `image.json` is no longer treated as unborn, and no second 16 GiB image is sized over it. The opener then adopts or repairs it.

### Tests

- `…/🎛️commands/🛠️dev/📸️cut/🧪️tests/child-environment.test.ts`: the child names the original as live root. Every `l`, `r`, `t`, `d`, `p` path of the overlay resolves into the original, and `g` stays in the overlay.
- `…/📦️budget/📥️opening/🧪️tests/🛣️lane-root/🟦️.ts`: the Python oracle now checks all schema prefixes. A lane resolves the `r`, `t`, `d` and `p` images to the live root.
- `🔨️modules/🏃️process/🏗️build/🏠️machine-state/🧪️tests/🧫️fixtures/shared.json`: 7 new language-agnostic vectors, also read by the Rust test.
- `…/📦️budget/🧪️tests/🟦️.ts`: a `rust` partition with only a backing file and no receipt is not refused at 12 GiB free, for every declared backing filename.

Results with `repo test-file`: `child-environment.test.ts` 2 pass, `lane-root` 19 pass, `machine-state` 14 pass, `budget/🧪️tests/🟦️.ts` 26 pass. The Rust vector test (`shared_store_root_vectors`) was not run.

Not changed: the queue starvation of the shared rust lease (point 5 of the earlier findings). A debug `__tr` trace in `♻️reset/🟦️.ts` belongs to another ticket and was left alone.

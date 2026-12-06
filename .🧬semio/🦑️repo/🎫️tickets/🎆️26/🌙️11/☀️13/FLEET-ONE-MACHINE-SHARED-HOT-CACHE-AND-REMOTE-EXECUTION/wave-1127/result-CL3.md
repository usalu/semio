ready to land: /Users/ueli/semio-wave-sp/1204/CL3/stage

# CL3 (12/05): native image attach race and host-wide attach admission

Queued as `CL3 /Users/ueli/semio-wave-sp/1204/CL3/stage` (precheck `CL3 OK`). 15 files, no `after`: none of them is a CL2 tree file. CL2 is only needed to demonstrate the closures test at cpus 4.

## 1. Root cause of `Exact created Native physical identity required`
It is not the roster read itself but the missing check behind it.
- Call site: `captureNativeImageBodyCommandV1(..., "inspect")` in `💾️storage/🧹️cleanup/🎛️command/🟦️.ts` runs right after the activation attach. It read `hdiutil info -plist` through `observeNativeImageInventoryV1` with the acceptor `(_, text) => text`, which accepts every snapshot, so the 8-attempt bounded retry never had anything to retry on.
- `observe()` then saw no row for the image and concluded "inactive": it called `exact(scope.root, original, true)`. The root is already the mounted volume (other device), so `exact` threw the identity error. The roster lags a returned attach under concurrent attach/detach; the kernel mount table does not.
- Fix (existing policy, no sleep of its own): new `observeNativeImageAttachedV1` + pure `requireNativeImageAttachListedV1` in `🍎️image/🔗️attach/🟦️.ts`. The acceptor requires: when the host shows the root mounted (device differs from the created root), the inventory lists the image exactly once with a system entity whose mount-point is the root. Otherwise the snapshot is torn and the existing `informationAttempts` (8, backoff 75 ms) read again. A lasting omission is the bilingual refusal `nativeBuild.image-attach-unlisted` (en/de, `nativeBuild.image-attach-unlisted` in `📖️texts`) naming image, root, listed count and attempts. A failed attach mounts nothing and settles on the first read.
- I did not take the identity from the attach plist: `diskutil image attach --plist` prints `disk25s1` (no `/dev/`), the roster prints `/dev/disk25s1`, and every later step (observe, deactivate) reads the roster anyway; the settle makes that read agree with the kernel first.
- The persistent receiver path (`inspectPersistentReceiver`) already had this guard (`Torn kernel inventory omits the mounted image`); only the created-image inspect lacked it.

## 2. Host-wide attach admission
- Wedge cause: concurrent `diskutil image attach` (diskimagesd) from several processes. The capacity gate only bounded the count of attached images (`attaches.maximum`), never the in-flight attach calls.
- New `🍎️image/🚪️attach-admission/` (schema `🧬️schema/🔣️.json`: resource `semio.native-image.attach/v1`, owners 1, wait 120000 ms). `withNativeImageAttachAdmissionV1` takes one exclusive queued lease (`acquireQueuedResourceLease`, FIFO) in `hostCapacityDirectoryV1()`, the machine-wide admission domain of the host capacity that already holds grants and attached-image counts. It counts as admission wait (`beginAdmissionWaitV1`, the capacity lease's pattern) so the caller's deadline starts when the attach is admitted, honours the caller's signal and control, releases in `finally` (value, failure or cancellation) and ends a wait past its bound in the existing typed `ResourceLeaseTimeoutErrorV1` that names the holder (pid, command, age) in en/de. No parallel lock.
- Lock order: new class `native-image-attach` (machine, rank 8, below the Bazel picker 9) in `🔒️leases/🧭️order/🔣️policy.json`, declared `ground` with en/de reason: its holder runs one attach and takes no other lease, so waiting for it under any held lease is never a hold-and-wait; the cycle detector still applies.
- Wired at all three real attach call sites: `admitNativeImageAttachRunnerV1` around the runner of the created-image activation (cleanup command, each attach call incl. the sibling-volume recovery attach; `info`/`detach` are not queued), `withNativeImageAttachAdmissionV1` around the publication body attach and the publication cleanup attach (cleanup signal), and around the reclaim port's `attach`.
- Cancellation: a cancelled wait never runs its body and does not disturb the holder; a holder that fails or is cancelled mid-attach frees the slot at once, and the existing cleanup path then inspects the image: with the settle it now sees the mounted image listed instead of tripping on a lagging roster, so a cancelled attach is detached by the cleanup, not leaked.
- Measured: one attach of a 64 MB APFS sparse image takes 0.60, 0.60, 0.85 s at load 45-60 (serial, plist on, listed in `hdiutil info` at once), so four children wait about 3 s at worst; the bound 120 s is 40x that. One owner is enough, no slot pool.

## Tests (direct bun in one overlay at nice 15, transpiler cache off)
- `🧷️settle` (7): corpus of 8 inventories decided by the TS code equals the independent Python `plistlib` oracle; a lagging roster is read again until listed (3 reads); lasting omission is the bilingual refusal (never the identity error); former accept-all observer returned the torn snapshot after 1 read (the RED); a real attach on a real sparse image settles on the real inventory, confirmed by the plist reader.
- `🚪️attach-admission` tests (9): command truth table; ground class en/de; 4 concurrent in-process attaches peak 1; 3 real processes share one slot, measured by an independent Python sweep over their log (`peak 1, ran 3`); cancelled wait never runs; cancelled holder frees the slot; typed timeout with holder text; bound validation/clamp; runner queues only attach calls.
- Existing: attach tests, reclaim tests, image tests, cleanup command tests, texts, lease order tests (`order`, `ground`): green, except three tests of `🧭️sites` that were red before and are untouched (the census fixture says 188 sites, live has 195, three unranked names `base:`, `checkout-snapshot:`, `lane:` and moved dynamic files belong to other lanes). The one assertion my class changes (ground names) is updated in the sites test.
- Stage-restricted `tsc` over the 9 staged `.ts` files: 0 errors in them (only the pre-existing `census.mjs` implicit-any errors of the sites test).

## Closures test at cpus 4 (CL2's declaration raised to 4 in the overlay only; same preload and name filter as CL1/CL2, direct bun, nice 15)
| run | load | wall | result |
|---|---|---|---|
| CL2 cpus 4 (before this stage) | 50-65 | 553 s | 22 pass, 3 fail (`Exact created Native physical identity required`) |
| CL3 cpus 4 | 46-54 | 824 s | 25 pass, 0 fail |
| CL3 serial (no cpus declared, same code) | 45-67 | 660 s | 25 pass, 0 fail |
| CL1 serial | 50-60 | 649 s | 25 pass, 0 fail |
The failure is gone (0 of 12 children). Wall time is not better: at load 45-67 the host is CPU-starved, so four boots in parallel did not beat the serial run (824 s vs 660 s, one run each, no fair repeat). So the stage keeps CL2's declared `cpus 2` and does not raise it; a gain needs a quiet host.

## Notes
- One line `[test] isolated-child-root-retire-failed ... Foreign native image mounted inside the parent ... owner unknown` appeared once at the end of the cpus 4 run (a run-ahead child killed at `afterAll` while its image was mounted). No image was left (`hdiutil info` lists none of the overlay) and the test passed. It was not seen in CL2's logs; a killed (SIGKILL) child cannot detach itself, so the parent's sweep owns that case.
- Hygiene: every image attached by my tests was detached; no process of mine is left; overlay `~/.l/3f08/boot-CL3` deleted; logs of the ticket generated folder deleted.
- Follow-up: pool width above 2 needs a quiet host to show a gain; run-ahead children could be cancelled before they attach instead of killed after.

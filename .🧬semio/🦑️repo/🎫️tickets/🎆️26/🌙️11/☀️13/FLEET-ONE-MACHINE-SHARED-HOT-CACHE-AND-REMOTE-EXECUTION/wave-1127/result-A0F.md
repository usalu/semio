ready to land: H445A0f (/Users/ueli/semio-wave-sp/1201/H471/H445A0); the gate-queue and wait-prose reds are fixed. Condition: it needs the in-flight batch B115344 (RG1, LS1, FR1, H481c) to land first, and RG1 and TR now conflict with live (see Risks).

# A0F (12/04 15:15): H445A0e -> H445A0f

Overlay `~/.l/3f08/boot-A0F` (nice 15, one process at a time, deleted at the end). It held live, then the in-flight batch B115344 stages (LS1, RG1, FR1, TR, H481b, H388f4), then H444d, then A0e. Each stage tree was rebased over the overlay with its own bases. Scratch: `/Users/ueli/semio-wave-sp/1204/A0F/`.

## Root causes, all in A0e (the stage was wrong, not the tests)
1. **gate-queue (3 tests).** A0e's `landTapWaitsV1` no longer reads prose wait lines. It reads typed wait records of the kinds in `grantWait.waitKinds`. The test still wrote `[capacity] waiting ...` prose. Fix: `🚉️land/🧪️tests/⏳️gate-queue/🟦️.ts` now writes real `grant-queue` lines (`waitLineV1(waitV1(...))`). All 4 tests pass.
2. **Wait-prose law.** The scheduler schema red was a chain artifact. The base is LS1's tree, which already says "queued". With LS1 layered it is green. The land image text `waiting up to {seconds} s` was real. It is now `allows up to {seconds} s`, the same wording H445Bc uses, so the two merge clean. The file is added with the live sha as its base. The law passes (2/2).
3. **More A0e breakage found by tsc over importers (578 files).** Fixes:
   - `🪧️first-wait-line` test: it passed the old `waiting` rule. It now uses typed lines.
   - `⏳️grant-wait` test: it read `rule.waiting`. It now checks `waitKinds` and a typed record in en and de.
   - `job-slots/🧍️alone-queue` test: it called `describeLocalComponentJobsV1("waiting")`, a name A0e removed. It now uses `"alone"` with the same reason.
   - `process-tree` schema: A0e had dropped live's `capacityWaitMaximumMilliseconds`, which FR1b's ready code reads (TS2551). Restored.
   - `readyWardenWaitLiveV1`: it now bounds by `waitDeadlineV1(sinceMs, policy.capacityWaitMaximumMilliseconds)`. That keeps the live `warden-hold` test and its SQLite oracle (green). Before, it failed with "maximum hold reached".
4. `stage.json`: id `H445A0f`, 4 new bases (live sha), 3 changed test files, title 197 characters. Queue: the line and every `after` column that named H445A0e are rewritten (10 places: H445A1c, H445Bc, L5b, A1b, J1b, N2c, L9d, A2d, W3e). Zero H445A0e remain.

## Proof (overlay)
- A0e's 53 touched test files: 46 red, versus 41 on live. The extras are timing flakes (ramp law and the attest replica test fail intermittently on live too), the ancestry test that fails under nohup, and a few `-t` skips. None is A0e-related.
- All 27 land test files: 200 pass; 1 fail is `landLinkRustRootV1` from TR's overlay conflict (not A0e).
- tsc over 97 A0e files plus 578 importers: every error in an A0e file or an A0e importer is now gone or is on live. The ones that stay are on live (ready `drainGate`, queue-progress `sliceProgressTextKeyV1`, attest 1022-1039, wiring), or come from live moving during the run (headroom, acquisition, cli, invocation, preflight).

## Risks for the coordinator (not A0e's fault)
- **Live moved at 14:54 (landings C1c, H488b).** RG1 `rust-change/🟦️.ts` (the `rustSelectionsV1` that A0e's gates import) and TR `land/🪟️overlay/🟦️.ts` now conflict with live. B115344 will probably refuse RG1 and TR as stale. If RG1 is refused, A0e's gates import a missing export: restage RG1 first. The conflict in RG1 is one hunk next to live's new `rustMountedRootsByCrateV1`; keep both.
- H440f was refused stale at 14:57 (B110101). H444d and W3e depend on it. H444d is A0e's `after`, so it may need H440f restaged.
- A0e's chain bases are FR1b, LS1b, RG1 and H444d, which are not live yet. They are right only if the train runs in order.

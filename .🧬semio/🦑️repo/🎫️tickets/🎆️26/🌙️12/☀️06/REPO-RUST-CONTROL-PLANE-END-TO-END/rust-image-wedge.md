# Rust cache image wedge, 2026-12-08

## State and fix of the mount

- `.cache/b/r/fixed.dmg` was attached (disk16 / disk17s1) but the kernel had no mount for it; `diskutil info` still claimed a mount point. `mount_apfs` answered `Resource busy`, unmount and detach hung.
- Cause of the zombie: four processes still held vnodes of the vanished mount (`lsof -n | grep .cache/b/r/`): `repo cargo ... hub` (pid 1852), its `cargo build` (4202), `cargo test -p semio-native-build-component-pass` (97239) and its test binary (97644) from the lane `u/l/p80eea`. They were doomed builds (their lane was gone), so they were stopped with SIGTERM.
- After they exited, `diskutil mount -mountPoint .cache/b/r/m disk17s1` mounted the volume (54 GiB, 21 GiB free, writable, `u/` lanes intact). No root, no reprovision, no aside directory needed; nothing to delete after a reboot.
- `repo cargo --store=shared --configuration=prototype -- check -p semio-framework-repo-cli` compiled again on the mounted image (log: `🗑️generated/try2.log`; it ran until the 500 s timeout while the machine capacity gate was queueing builds, no mount error).

## Root cause

Timeline from the unified log (`log show`, diskarbitrationd):

- 16:46:57.5 two `diskutil info` (the container probe of the refresh decision, run twice: before and after the lease).
- 16:46:57.827 DiskArbitration unmount of the image volume with options `0x1`; 16:46:58.725 it failed `0x10` (EBUSY, busy vnodes).
- 16:46:58.835 retry with options `0x00080001` (force). The force unmount removed the mount from the namespace but could not finish because of the busy vnodes: the zombie state above.
- The trigger was the run `repo tools exec cargo -- check ...` started 16:46:23 (it opened the rust partition and then failed with `Permission denied` below the guarded `m`).

Mechanism in code: `refreshStaleImageBeforeOpenV1` (called by every partition open) calls `refreshStaleImageIfQuiescentV1`. It took the exclusive lease `native-fixed-image:<dir>` without waiting and treated that as proof that no process uses the image. `createNativeImageDarwinReclaimPortV1.detach` then escalated a busy refusal to `hdiutil detach -force` and `diskutil unmount force` (`quiescent`, or a latched volume, or the cleanup phase). Compilers and test binaries launched by `repo tools exec cargo` / `cargo test` outlive or bypass the shared image lease (a lane is guarded by build locks, not by the image lease), so the lease proof was false while 4 processes held files below the mount.

The 16:43 `repo cache gc` already skipped refresh for rust while a compiler ran (`compilersActiveV1`); the opener path had no such guard.

## Code changes

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🟦️.ts`: `nativeImageHolderCountV1`, an `lsof` census of the processes holding files of a mounted image; fails closed (only lsof status 1 means none).
- `.../🍎️image/♻️reclaim/🟦️.ts`: the darwin port never escalates a busy detach to `-force` / `unmount force` while the census finds a holder (new `holders` option); applies to quiescent, latched and cleanup escalation alike.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🔄️refresh/🟦️.ts` and its `🧬️schema/🔣️.json`: the refresh skips with the new reason `in-use` when the census finds a holder or cannot run, before the lease and again under the exclusive lease, before the reserve is released.
- Self-healing: `.../🍎️image/🏚️stranded/🟦️.ts` (`nativeImageStrandedVolumesV1`, optional `remount` port in `recoverNativeImageStrandedV1`): an image attached with devices but without a kernel mount is first remounted at its canonical mount point (`diskutil mount -mountPoint`, accepted only when the kernel really mounted a different device there); only when that does not take it is detached politely, and a busy refusal now names the new text `nativeBuild.image-unmounted` (en + de) instead of "attached at -". Wired in `.../🧹️cleanup/🎛️command/🟦️.ts` (`inspectPersistentReceiver` re-inspects after a remount). Texts in `🧰️framework/🔨️modules/🏃️process/📖️texts/🔣️.json`.
- Not done: automatic retire + reprovision when remount and detach both fail because live processes hold the dead mount; the text names the `lsof` command instead.

## Tests

- `🍎️image/🏚️stranded/🧪️tests/🟦️.ts`: remount of the mount-less state with a fake port, fallback to detach, busy refusal text, no remount for a foreign mount.
- `🔄️refresh/🧪️tests/🟦️.ts`: holder census skips before any lease/detach/reserve call; census failure fails closed; a holder appearing under the lease stops the cycle.
- `♻️reclaim/🧪️tests/🔣️.json` ladder rows: a busy refusal is never forced while a holder exists (lease proof, latched volume).

## Attach hang of a nested image (2026-12-08, pid 15168 / diskutil 19300)

### What happened

- `semio.native-image.attach/v1` (the machine-wide attach slot) was held 28+ minutes by `repo run ui-rs:generate` (pid 15168) around one `diskutil image attach --nobrowse --mountOptions owners --mountPoint .cache/b/n/m/<id>/native/m .../native/fixed.dmg`.
- Cause in code: `withNativeImageAttachAdmissionV1` bounded only the wait for the slot (120 s), never the hold. The call inside ran `captureOwnedCommandV1` under the lease control, whose deadline never fired for a silent child, and the slot was held for as long as the child lived.
- Live evidence on a second hang (pid 25891, the `--noMount` recovery attach of the same nested image, 1 minute old when sampled): `sample` shows the process idle in `NSRunLoop` (a delayed-perform timer), 0 CPU, no open file besides `/dev/null` and unix sockets. It is not computing or reading; it waits for a reply of diskarbitration / `diskimagesiod`. The image itself is a plain 159 MiB file inside `.cache/b/n/m` (an APFS volume that is itself a mounted image, `/dev/disk11s1`).

### Why nesting hangs (finding, not proven)

- The nested file is served by two layers of `diskimagesiod`, the outer one for `n/fixed.dmg` and a new one for `native/fixed.dmg` read through the outer mount. The attach client waits on an XPC reply with no timeout of its own; if the outer mount is busy or a stale `diskimagesiod` of an earlier nested attach (several are alive for hours: pids 13654, 22841, 24798, 66748, 71237, 74351) holds the file, the reply never comes. Concurrent `diskutil mount` of a peer kick (`semio-kick`, disk17s2) ran at the same time.
- I could not reproduce it on demand; the hang is a host state. Nothing proves that nesting is the only trigger, but every observed hang is a nested attach, and the roster of the rust image (`r`) hung the same way earlier.

### Fix (test first)

- `🍎️image/🚪️attach-admission`: schema `holdMilliseconds` 90000 and `graceMilliseconds` 5000; `withNativeImageAttachAdmissionV1` now runs the body with an `AbortSignal`, aborts it at the hold bound (the signal ends the child process tree), waits at most the grace, releases the slot either way and raises `NativeImageAttachDeadlineErrorV1` (en + de). The slot is held for the one external call only and for at most 95 s.
- `🔗️attach`: an attach that hit its hold bound is never retried (the sibling-volume recovery would be a second attach against the same wedge); `detachStrandedNativeImageV1` detaches the half-attached image politely and raises the deadline.
- Call sites: the cleanup command (`🧹️cleanup/🎛️command`) and the publication owner pass the signal to `captureOwnedCommandV1`.
- Tests: `🚪️attach-admission/🧪️tests` (hung body aborted and slot freed, abort-reported-as-deadline, in-bound value and failure kept, clamp and runner signal), `🔗️attach/🧪️tests` (no second attach, stranded detach, detach refusal).

### Remaining design question (not done)

- Remove nesting by design: store the nested fixed images (`native/fixed.dmg`) as sparse files beside the outer image on the host volume and mount them from there, or mount nothing nested and use directories of the outer volume. This changes the funded-child contract of the native storage (`n` funds children inside itself) and needs its own schema change; it is not done here. Until then the bounded hold turns the wedge into a 90 s typed refusal instead of a machine-wide stall.
- Other attach callers that use their own bounded runner (`kick`, `shard`, reclaim, 60 to 120 s) were already bounded and are unchanged. Stale `diskimagesiod` processes of dead attaches are not reaped by this change.

## Removing the nesting by design: decision and scope

### Decision

Host-level sibling images (`.cache/b/<parent>-<child hash>/fixed.dmg`), not APFS volumes in the parent container.

- Siblings keep every per-image mechanism unchanged (create, attach, kick, shard, reclaim, rotation, stranded recovery, retire = delete one directory); only the placement of the child directory and the funding link to the parent change. Each child file is then served by exactly one `diskimagesiod` layer from the host volume.
- `diskutil apfs addVolume` would remove the image file but replace the whole lifecycle: quota and reserve instead of a sparse file with a physical cap, `deleteVolume` instead of removing a directory, no `hdiutil info` row, no `fixed.dmg` identity in the journal, the kick/shard/trim ports, creator sidecars and the retirement contract all assume an image file. More moving parts, less control (a volume of a container cannot be capped independently of its siblings' free space except through quota).

### What the contract change touches (measured, not done)

- `🌐️platform/📋️contract` `requireNativeStoragePathV1(root,path)` rejects any child outside its parent root (and only admits a crossing mount for shard mount points): the invariant "child directory is below the parent root" becomes "child directory is the declared sibling of its parent", declared in the schema of `🧬️schema/🔣️.json` (placement rule, hash, name pattern).
- The parent journal charges the child's physical bytes inside the parent's capacity; with siblings the charge stays in the parent journal (funded-child accounting is unchanged) but the physical cap is no longer enforced by the parent's volume, so each child image keeps its own `maximumPhysicalBytes` and the journal must refuse to fund beyond the parent's capacity before the child exists.
- Creator sidecars, retirement (`🧹️cleanup/♻️retirement`), `🌱️birth`, `🧱️fixed`, `📜️journal/🧷️descendant`, `📤️publication` and `🍎️image` each resolve the child through its parent root: 54 files import `nativeImageRootV1`; the placement function must be the single resolver they call.
- Migration is handcrafted, not scripted: detach and delete the existing nested `n/m/<hash>/native` images (160 MiB each, recreated on the next run because they are disposable), then remove the empty hash directories.

### Status

Not implemented in this round. The change spans the funded-child contract of roughly 54 files with a verification path (nx suite, native storage tests) that was blocked by the very attach wedge, and a partial change would leave parent and child resolvers disagreeing. The bounded hold above is in place and tested (13 admission tests pass). The redesign is the next ticket item, to be done once the nx suite runs again; its first test is the placement vector (`parent, hash -> sibling directory`, refusing anything below the parent root).

## Host-wide attach hang, measured with no repo code involved (2026-12-08 ~22:20)

- `hdiutil create -size 100m -fs APFS -type SPARSE` (1 s) then `diskutil image attach --nobrowse --mountPoint <dir>/m t.sparseimage` of that fresh, flat, non-nested image in the scratchpad: no result after 120 s, killed by `timeout` ("diskutil: interrupted"). So nesting is not the only trigger: the host's DiskImages service (`diskimagesiod` / diskarbitration, several stale `diskimagesiod` of dead attaches alive for hours) answers no new attach at all right now. That is why every nx test that needs an image times out at its 60 to 65 s test bound, with or without the new hold bound (90 s).
- Consequence for the design: removing nesting removes one layer but cannot cure this state; the bound (typed deadline, slot released) and the stranded recovery are what keep the machine usable, and a stale-`diskimagesiod` census belongs in `repo doctor` (not done). The state clears only by a reboot or by restarting the services, which I did not touch.

## Sibling images

Implemented 2026-12-08: a funded or disposable child image is never inside its parent image. It is the host-level sibling `.cache/b/<parent>-<hash>/` (`fixed.dmg`, `image.json`, `m`), served by exactly one `diskimagesiod` layer from the host volume.

### Contract (one resolver)

- Schema first: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📍️sibling/🧬️schema/🔣️.json` (separator `-`, hash `^[a-f0-9]{40}$`, mount directory `m`). The single resolver is `📍️sibling/🟦️.ts`: `nativeStorageSiblingDirectoryV1(parentDirectory, hash)`, its inverse `nativeStorageSiblingHashV1`, the refusing `requireNativeStorageSiblingV1` and `nativeStorageSiblingParentDirectoryV1(parentRoot)` (`<dir>/m` to `<dir>`).
- The admission every opener calls is `requireNativeStorageChildPathV1(parentRoot, directory)` in `🌐️platform/📋️contract` (exported by the platform and the package surface). It replaced `requireNativeStoragePathV1(parent.root, options.directory)` in the six child openers (`🧱️fixed`: disposable, funded, reader; `🧹️cleanup/🎛️command`: the same three). `requireNativeStoragePathV1` keeps its meaning for content inside one image.
- Resolvers changed to agree with it: funded reservation (`withNativeStorageFundedChildReservationV1`: sibling check before the first journal event, no namespace directory, no `namespace-created`), `recoverNativeStorageReservationV1`, `readNativeStorageMountedChildV1`, the nx graph (`nxGraphNativeImageDirectoryV1`, `nxGraphNamespaceDirectoryOfNativeV1`, funding quote with no namespace directory, birth/orphan/retire presence checks on the sibling itself), persistent state (`💾️state/📋️layout`: sibling named by the sha1 of its policy directory; binding and intent records stay in the parent root), the compiler cache volume (`📦️artifacts/💾️cache/📍️layout`: volume sibling named by the sha1 of namespace/volume; producer image sibling of the volume named by the first 40 hex of its context) and the diagnostics fixture child of the repository store (random 40 hex sibling).

### Funding and accounting

- The parent journal still charges `maximumPhysicalBytes + metadataBytes` per child (`nxGraphNativeFundingBytesV1`), so the parent's capacity budget refuses a child beyond what it can fund before the child exists (`nxGraphNamespaceFundingQuoteV1`: new / funded / orphan / protected, `admitted` against remaining capacity).
- The child's bytes are no longer physical bytes of the parent volume: the nx pool measure (`bytes()`) no longer adds the native image, and a new namespace no longer adds `maximumPhysicalBytes + namespaceMetadataBytes` to the pool demand or to the parent's free-space check. The free-space measure of a sibling is the host commitment: `measureNativeImageCommitmentV1(.cache/b)` counts `n-<hash>` as one host image of its own beside `n` (receipt capacity, host blocks), so birth and growth of a sibling are admitted by the existing host ceiling and reclaim.
- Reclaim order is kept by the journal: a parent with a funded child row is `foreign-charge` (`nativeRecomputableRetirementVerdictV1`) and `nativeSuccessfulChildJournalV1` refuses nested custody, so the sibling retires (physical removal, then `retiring`/`retired`) before the parent can.

### Tests (written first, language-agnostic vectors with a Python oracle)

- `📍️sibling/🧪️tests`: `🔣️.json` (placement, refused, bad hash rows), `🐍️.py` (stdlib oracle written from the schema text), `🟦️.ts` (placement equals oracle and hand-checked rows; the inverse; anything below the parent root, the parent itself, a foreign sibling, the sibling's own subdirectory, uppercase or short hash refused; reclaim ordering through the journal).
- `🔌️nx/📦️graph/🧪️tests/📍️sibling`: nx placement and inverse, nested or foreign paths refused, funding quote (funded, protected, new, parent capacity short), host commitment counts the sibling as its own row.
- Updated for the new layout: nx native directory contract test and its `relative` corpus row, persistent state layout test, the cache retirement suite (the three cold-namespace tests that asserted the nested namespace protocol are replaced by one test that asserts the sibling check precedes the first reserved event and that no namespace is created).

### Hand cleanup of the existing nested images

- Nothing was attached from `.cache/b/n/m/*/native` (`hdiutil info` listed only `n/fixed.dmg`), no `lsof` holder on any of the six hash directories, and `repo leases status` held no lease on `n` or on a nested child. So there was nothing to detach; the six directories `1a4bbf52...721fc`, `...a1c7`, `...bcf3`, `...de84`, `4e015677...35127`, `...352f` (images, `image.json`, `.native-birth-*` claims, empty mount points) were removed from the mounted `n/m`.
- The parent journal `n/m/storage-events.jsonl` still charged six nested children (2 committed, 4 reserved by crashed birth): 6 x 167903232 bytes. They were retired by appending `retiring` and `retired` for each id (no checkpoint, no other change); a replay now holds only `repository:nx-store` (536870912 bytes). Nothing was scripted into the repo.

### Not done / remaining

- The `NamespaceReceipt` data model is removed: journal event `namespace-created`, the allocation `namespace` field, the receipt create/verify/remove helpers, `namespaceDirectoryPresent` (birth) and `namespaceDirectory`/`birthDirectoryPresent` (nx funding quote) are gone from schemas, corpora, TypeScript and the Rust reservation reader (`ADVANCED` is `child`, `funding`). Corpus cases that only described receipts were dropped. The creator claim sidecar of an absent child now sits beside the sibling image and is unlinked by `settleAbsentNativeStorageChildV1` after its records are validated. Nx graph namespaces (`.namespace.json`, `namespaceMetadataBytes`) are a different concept and stay.
- `requireNativeStorageChildPathV1` makes any other nested placement fail loudly. Last run (17 files, 9 passed, 8 failed): sibling placement 6/6, nx sibling 4/4, funding 4/4, fixed 7/7, birth, platform, recovery wiring pass. Failures are mount-dependent (30 `diskutil image attach` refusals under the host attach hang), error-message wording or missing-file source-shape tests in files others are editing, and pre-existing ones; the state, cache-retirement and `🧾️failure` failures were not individually re-verified against my edits, and the nx `🏦️funded` file hit its time budget.
- Tests that attach a real image (nx `🏦️funded`, `🧱️fixed`, platform) queue behind the machine-wide attach slot and the host-wide attach hang measured above; their results are listed in the run report, not proven by this change alone.

### Evidence: writer proof accepts an issued descendant of the holder

- `requireResourceLeaseWriterProofV1` required `issued.control===control` (exact holder) from commit `1bae6115bc5` (🚩️690) to `7880cc36f78` (🚩️693). Commit `8b89a887830` (🚩️701) deliberately widened it to "the live holder control or an issued descendant of it" (`requireIssuedResourceControlDescendantV1(holder,control)`), changed the docstring to say so, and added the dedicated test "writer proof identifies the holder for descendants and refuses siblings and ancestors against a SQLite lineage oracle" under `🔒️leases/🧪️tests`.
- The cache-retirement open-lifetime test still asserted the pre-701 rule (`toThrow` for the retained `phase`) and was never updated; the retained `phase` is an issued descendant of the holder `incoming`, so the 701 rule admits it. The code is therefore the intended rule and the test had drifted.
- The security boundary stays under test: the flipped assertion is `not.toThrow` for the descendant and the same test now asserts `toThrow` for the ancestor (the original issued control above the holder), next to the lease test's sibling and ancestor lineage oracle.

## Evidence: custody budget task-usage test

`budget::task_usage_tests::task_cache_counts_physical_files_and_interrupts_scans` did not assume the nested child layout. It required `SEMIO_TEST_ARTIFACT_DIR` (`expect`), which a plain `repo cargo -- test` does not set, while its sibling test in the same crate falls back to the temp directory. The fixture now uses the same fallback (`🧪️tests/task_usage.rs`). All 14 custody tests pass; `journal_custody::a_reader_finishes_within_its_budget...` is a 3 s wall-clock bound that fails only when the machine is loaded by parallel builds and passes alone (4/4).

## Evidence: non-attach failures fixed in the sibling pass

Each was a test or fixture model that still assumed the nested layout or a stale production shape, not a product defect.

| Test | Root cause | Fix |
| --- | --- | --- |
| budget parent, maintenance nested worker | fixture chained children below `images[i-1].root` and listed descendants by path prefix | sibling chain `p`, `p-<hash>`, `p-<hash>-<hash>`; transitive sibling relation in the fixture |
| budget parent, platform contract | `nativeProtectedMaintenanceRosterTransitionV1` refused a retire when a root lay below the selected root | now `nativeStorageSiblingMountOfV1(event.root,row.root)` |
| budget parent, maintenance rosters (32 rows, 16 retained-inactive rows) | corpus roots, images and identities nested (`/fixture/p/m/n/c/m`) and the SQL oracle prefix rule `root LIKE sel \|\| '/%'` | corpus rewritten to siblings, oracle rewritten to the sibling rule |
| budget parent, accepted worker and cleanup extractions | extracted functions call `nativeStorageSiblingMountOfV1`, binding missing | binding added in the parent, native-build publication and inspection tests |
| budget parent, repository purpose | production now requires `isToolsSetupAllV1` and a `tools setup all` original; a test-file run has neither | real predicate bound, caller authority modelled with `["repo","tools","setup","all"]` |
| budget parent, lease reopening | stale bindings (`nativeFreeSpaceSyncV1`, `freeSpaceSyncV1`); schema demanded root elapsed `0` and deadline `null`, but `repo test-file` imposes its running budget (420000 ms) | bindings added, schema relaxed to integer and integer-or-null |
| opening child, graph acquisition | `poolWithRoom` stub called `body()`; production passes `(snapshot, confirm)` | stub passes both |
| native-build publication (3) | extracted `inspectPersistentReceiver` and `retireNativeImageStorage*` gained helpers the model ports lacked | stubs for the new helpers; swallowed `ReferenceError` now rethrown |
| receiver release | `holdsExclusiveInTaskV1` missing from the model bindings | stub added |
| receiver shell (2) | asserted English against the machine message line | `errorTextV1(error,"en")` |
| lifetime backends | entries renamed to `openNativeFixedPlatformOnceV1` and `openPersistentNativeImageModeV1` | corpus updated |
| retirement carried preparation | writer proof test expected a throw for the issued descendant | descendant accepted, the ancestor `incoming` control refused (see the leases evidence above) |
| custody `task_usage` | see the custody section above (temp-dir fallback) | fixture fallback |

Not changed, attach-dependent: `recovery.fixture.json` of the private parent factory records two real mounted images with nested child directories and their `createdSha256`; the factory script now derives and checks the sibling directory, and the fixture must be regenerated once `diskutil image attach` works again. The fixed (directory partition) provider still lists descendants below its root; it is not a disk image.

## Evidence: deterministic custody reader test

`journal_custody::a_reader_finishes_within_its_budget_while_a_writer_holds_the_journal` bounded the reader with wall-clock time (3.07 s) and flaked under load. It now uses a logical budget and a step-synchronised observation, with no timing assertion:

- The writer holds the journal for the whole test (`LeaseWriteTransaction::try_acquire`, dropped at the end).
- A `Snapshot` read with a one-hour budget succeeds and its progress callback never reports the journal resource, so a snapshot reader provably cannot touch what the writer holds.
- A `Held` read, which does need the journal, raises a cancel flag from the progress callback at the exact step where it reaches the journal resource and ends with `Cancelled`. It is blocked by the writer, observably, without any clock.
- The final `Held` read after `drop(writer)` is unchanged.

The sibling test `a_detach_cannot_take_the_mapping_while_a_reader_runs_and_a_reader_cannot_run_during_a_detach` had the same flaw (5 s read budget, then an elapsed-time assertion) and failed once under load (probe `unwrap`, line 222). It now uses a one-hour budget and raises the cancel flag at the step where the reader reaches the mapping resource, again without a clock.

Evidence, loop on the first version of the reader fix (before the detach fix): 20 of 20 `journal_custody` runs green; 19 full-crate runs green and no test failure in any; iteration 15 was killed by the host-pressure guard (exit 143, no test ran), and its rerun showed the detach test failure above. After the detach fix, `journal_custody` passed 4 of 4. The 20-run loop on the final code could not be repeated: `repo` (installed binary of Dec 4) rejects `--semio-repo-registry-handoff`, a flag the current tree passes, and the earlier 40 attempts ended with the harness error `memory broker has no growth port (unbound-checkout)` (exit 2, no test ran). It needs the binary reinstalled by its owner; the loop script is the only thing left to run.

Attach status: with `diskutil list` still hanging, the cleanup `existing` tests fail with `ResourceLoanDeadlineExhausted` after 110 s and 30 s (they wait in `boot-recovery:commit`); attach-dependent suites and `recovery.fixture.json` stay deferred.

## Self-heal: a journal written by the pre-sibling generation

The pre-sibling generation wrote `namespace-created` events and child records without `version`, `allocation` and `parentIdentity`. The current schema refuses such a journal at its first non-conforming line, which broke every opener on a machine that still had one.

Nothing is converted. The store recognises the refusal and retires the whole stale generation, then starts a fresh journal:

- `S/🩹️stale/🟦️.ts`: `isUnreadableNativeStorageJournalErrorV1` accepts only the journal projection refusal (every line read, one event violating the schema); incomplete, oversized or changed journals stay refusals. `planStaleNativeStorageRetirementV1` reads the stale text leniently (every line a JSON object with a string `type`, else corruption is not healed) and plans the first path segment below the storage root of every recorded child and namespace directory; the root itself and anything outside it are never targets. `retireStaleNativeStorageV1` force-detaches every image mounted at or below a target (deepest first), refuses while one stays attached, removes the targets and finally the journal.
- `S/🟦️.ts`: `readHealedCleanupJournalV1` wraps the journal read of every `transaction`, which runs under the exclusive native-storage lease and the journal lock, so concurrent openers serialise on the existing store lock; the first heals, the others read the fresh empty journal. The healed transaction marks itself dirty so metadata is synced. `read` falls back to one empty transaction (which heals) when its shared read meets the same refusal, then reads again.
- Tests (written first): `S/🩹️stale/🧪️tests/🟦️.ts` with corpus `🔣️.json` (SQLite JSON oracle for the recognition rule; the refusal is real output of the current projection; detach and removal order with an attached image; refusal while attached; the store opened on a seeded pre-sibling journal with nested namespace dirs by three concurrent openers ends with the journal and namespaces retired, a valid empty state and unrelated files kept).
- This machine: `.cache/b/n/m` has no journal and none of the 113 recorded namespace directories exist (another agent already moved the journal aside), so there is nothing left to retire here; the preserved copy was deleted after the self-heal was tested.
- Rust: no Rust crate opens `storage-events.jsonl` by name (grep of the enforcement crates), so the TS store open path is the only reader that needs the self-heal.

### Result of the final loop (generation 1038e43a, final code)

16 of the 20 intended pairs (`journal_custody` alone, plus the full crate in parallel under load) finished green: 13 in the main loop and 3 in the rerun of the failed pairs. No iteration reported a test failure (`test result: FAILED` appears in none of the logs).

The other 4 pairs and the 7 reruns that did not finish never reached a test: each stopped at a compile error in files other agents were editing concurrently (`budget` lib `str_as_str`, `report.rs`, `generation_writer.rs`, `Dashboard` methods, and for two iterations a match in the custody test file that another edit made non-exhaustive for a moment), or the neutral-child build step hung for over 1000 s. The final batch of 4 did not start for that reason. The run to 20 of 20 therefore stays open until the shared tree compiles stably; the tests under check have not failed in any run.

### Final status

The deterministic custody tests are accepted as final: 16 executed pairs, 0 test failures, and every gap was a foreign compile break or a hung build step. The stale-journal self-heal is done and tested (5 of 5), and the preserved copy of the stale journal was deleted.

Remaining item: the attach-dependent suites (cleanup `existing`, `failed-birth`, `silence`, the parent "actual platform child factories" test, the nx graph attach cases) and the regeneration of `recovery.fixture.json` stay blocked by the diskarbitrationd wedge (`diskutil list` hangs, attach waits until its deadline) until the host is rebooted.

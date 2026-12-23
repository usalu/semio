# 🏎️ Claims that do not take hours (blocker g1-m11-651)

`Z` = `/private/tmp/claude-501/s/738254330466/scratchpad`.

## Measured (read only)

- Store: 4797 records, about 4380 past the 24 h retention. One uncached stat+read: 145–180 ms, so one old full read is 12 min or more.
- The old landing does `2N+3` full reads for `N` paths (more with a recheck).
- New reader on the real store: first look 10.0 s for 527 current records, second look 0.3 s.

## Change (stage `Z/fast-claims`)

- `🏷️file-claims/🟦️.ts`: asynchronous reads with a bound of 32, records older than the retention are not opened (by name), a memo so each record is read once, abort also while a call hangs, store calls behind `ClaimStoreIoV1`.
- A record holds `path` (as before) or `paths` (batch, at most 10000 paths / 4 MiB). The fold treats a record atomically. `claimFilesV1` is all or nothing with one record and keeps the second look; an abort after the write releases.
- `releaseClaimsV1` writes one record, dated after the claim it ends (a release in the same millisecond could sort before it).
- `pruneClaimEventsV1`: own origin folder only, oldest first, at most 256 per run; the landing calls it.
- Landing: prints a line before the first call to the store, then counts; one memo per landing; claims its paths in one record, without those another agent holds; cancellation ends refused and releases.
- `repo claim add` keeps one verdict and record per path (same as the native command), now with one read and delta looks.
- Laws: `🧫️fixtures/📦️batch.json` (checked by the Python oracle), batch/expired/foreign/slow store (counted reads)/prune/abort in the library, two landing laws.

No overlap with `stage-full`.

## Tests (scratch mirror `Z/fc-mirror`)

file-claims 12, landing claims 5, claim command 11, replica claims 8, store-gate 10, drift 9, first-wait-line 1: all pass. A full `tsc` over the changed files ran out of memory; types are left to the landing's typecheck gate.

## Landing

`Z/fast-claims-land.sh` (Terminal tab `c4`, log `Z/fast-claims-land.log`), started 22:35:

1. `Z/fast-claims-1` (1 file, live readers skip expired names): old code, 5 full reads, about 1–2 h. 8+11+3+10+9 existing tests passed with it.
2. `Z/fast-claims` (the rest), only if step 1 lands: about 40–60 min. Its base for the library file is the step 1 output.

## Open

- **Native readers** (`repo claim` binary, dashboard) skip `paths` records, so they do not see a landing's batch hold until `Z/fast-claims-native` is landed and binaries are rebuilt. That stage (5 `.rs` files) is **not compiled and not tested**; its test includes `📦️batch.json`, so land it after step 2 together with a Cargo build.
- Processes started before step 2 (daemons) skip batch records too.
- Other origins' expired records stay until their owners land; readers no longer open them.
- `repo claim add|list|who` print no read progress in the TypeScript command.

## Expected time for 450 paths after step 2

Under 1 minute for the claims: one look of about 10 s, then listings only (before: not feasible, about 900 full reads).

## Landing run of 2026-12-22 22:35, stopped at 00:14 (second worker)

`Z/fast-claims-1` is **not landed**; `Z/fast-claims` was never started. The landing was stopped with Ctrl-C (exit 130) because it could only be refused. Its claim is released (`repo claim who` names nobody).

### Why it could not succeed (verified)

1. **lock-sync FAILED.** The scratch overlay holds only the top-level manifests of folders outside its roots, so the scope locks of `♻️mit-bestand`, `🎓️teaching` and `🏢️semio-tech` list members whose `package.json` is missing. Live is clean, the overlay is not (checked with `javascriptStaleLockTextsV1` on both). This fails every landing. Known as blocker `g1-server-1322` (confirmed); `fleet-cache-hits` on g1-server is preparing the fix (copy `javascriptLockInputFilesV1(root)` into the overlay). Not in live at 00:50. I did not duplicate it. A fix stage cannot pass lock-sync by itself, because gates run the live code; it needs a staged file in those folders or `overlay.inputs` in a staged policy.
2. **typecheck NOT VERIFIED.** The fleet did not answer within 8 s; the local `tsc` grew to 8.5 GiB and the memory guard suspended it; the 645 s budget expired. Blocker `g1-m11-666`.

### The silence at the tool check

`📦️dependencies/💾️storage/🧪️tests/👓️reading` sat in `checking managed tools uv, python`: its child `repo tools verify uv` waits in capacity admission (`tool-query`, 512 MB) while the host is at the 3276 MB floor (sampled stack: `capacity_run_admission::wait_with_ownership`). Memory queue; no lock, no network, no missing workspace. It ends when memory is free.

### The 29 failures

- The landing judges a red file lazily: it runs the same file on the live tree. Live fails with the same test names: warning (`live-red`). Passes on live, or fails with further names: refusal. A live run that does not complete: `unverified`, also no landing.
- `repo land baseline --list` is empty: nothing was measured yet, which says nothing about live.
- A live run of `🔌️nx/📦️graph/🧪️tests` did not get past the memory queue within 15 min, so **live-red is not verified**. Inference: the guard `store.fenced` protects the store of whatever checkout the test runs in, so it should fail on live too.

## Native readers: mirrored records (in `Z/fast-claims`)

- While `mirrorsPathRecords` (schema policy) is true, a claim or release of 2+ paths writes the batch record and then one record per path, dated like it, before the second look. Readers that skip `paths` records (the native `repo claim`, the dashboard, older daemons) name the same holders. A lost batch is withdrawn in both forms. A failed mirror write releases and rejects.
- Mirror ids are the batch id + index, so names never collide within a batch.
- The landing reports the writing (`claims.mirroring`, en/de). `mirrorClaimV1` has no separate cancel on release.
- Law: `while readers skip batch records …` plus two `mirrored:` vectors in `📦️batch.json` (Python oracle). Existing one-record laws run with `mirror:false`.
- Scratch mirror of `🧰️framework`: file-claims 13, landing claims 5, claim command 11 pass. Not typechecked; `Z/fast-claims-native` (reads `📦️batch.json`) still not compiled.
- Turn the flag off only after the native readers are landed, binaries rebuilt and old daemons gone.
- Cost: 450 paths add 450 records per claim and per release, 32 writes at a time.

## To restart

After the overlay fix is live and the fleet answers or about 9 GiB are free:
`sh Z/fast-claims-land.sh > Z/fast-claims-land.log 2>&1` (Terminal tab `c4`).

## Later on 2026-12-23: the batch and the type check

### Added to `Z/fast-claims` (not landed, not typechecked)

- **Batch claims (`g1-m11-667`).** `repo land batch` holds the files of every candidate from judging to apply, in one batch record plus the per-path mirrors, released as `fixed` or `released`.
- **Renewal.** A hold (single or batch) refreshes itself every quarter of the 2 h time to live; release waits for a refresh in flight. 
- **Dry run.** `repo land batch --dry-run` **applies the stages** on live code (`g1-m11-669`): `landBatchV1` never read `dryRun`. It now returns `checked` before the apply and claims nothing. **Until this lands never run a batch with `--dry-run`.**
- **`together`** (stage field): stages that name each other are judged as one unit, land all or none; a single landing and a batch without the partner refuse them. The live tool rejects a `stage.json` with this field as invalid, so such stages cannot land before `Z/fast-claims`.
- Laws in `🛎️claims/🧪️tests`: claims, dry run and together fail against the live `batch.ts`; renewal is new behaviour.
- Scratch mirror: landing claims 9, file-claims 13, claim command 11 pass; land suite 79 pass, 2 fail (`…exact JSON files…`, `…deleted reached JSON file…`), the same 2 fail on live.
- Stage now also holds `🚉️land/🟦️.ts`, `🧺️batch/🟦️.ts`, `🧬️schema/🔣️.json`. Bases match live, except the claims library, which expects `Z/fast-claims-1`.

### Why the type check needs over 8.5 GiB

- The gate writes one `tsc` program per affected project: `files` = touched files and their direct importers; `tsc` then loads their whole import closure.
- Static closure (relative and workspace imports, so a lower bound):

| change set | project | roots | files in program | source |
|---|---|---|---|---|
| `fast-claims-1` | library | 6 | 2628 | 29 MB |
| `fast-claims` (before the batch files were added) | library | 68 | 2859 | 32 MB |
| integration-8 shared | workspace | 34 | 1405 | 14 MB |
| integration-8 XLSX | workspace | 2 | 9 | 0 MB |

- **Parts do not help.** One root alone already loads 2625 of 2628 (claims) or 1376 of 1405 (shared). Only affected projects are loaded already. Splitting would also lose augmentations from files outside a part.
- **The kill is tooling.** A check of at most 40 root files is admitted as `small` (about 1 GiB; this run 941 MB), whatever its closure. The heap limit here is 9830 MB, `tsc` reached 8567 MB resident and the guard stopped it. The fleet request for a type check also names no `needMegabytes` (only tests do), so no worker is chosen for memory.
- **Fix (proposed, not built, `g1-m11-670`):** (1) size the local grant from the closure file count or a learned peak per project, so it waits instead of being killed; (2) send that as `needMegabytes` to the fleet; (3) later, keep one incremental build info per project primed from live, so a landing rechecks only what changed, with a law that its diagnostics equal a cold run. None of these removes a file from the check.
- **Needed now:** claims stages: a worker or this machine with well over 8.5 GiB free (the run did not finish, so the true peak is unknown), that is, no main build running. XLSX shared: half the program, peak not measured. Fleet at 00:2x: 4 ready, 0 idle, the ready ones shown mostly `degraded (withholds: tools, cargo, run)`; whether that blocks a type check is not verified.
- Side finding: importers are searched only under `📚️library` and `🏃️process` (`scanRoots`), so importers of the shared stage's renderer and manifest files are not checked.

ready to land: SR2c /Users/ueli/semio-wave-sp/1203/SR2/stage, H440f /Users/ueli/semio-wave-sp/1201/R6/H440, H488b /Users/ueli/semio-wave-sp/1201/H488/stage, H481c /Users/ueli/semio-wave-sp/1201/R1/H481b (all queued after LP1b; gate by the train; H440f's native watcher test never ran here)

# FX2: restage of the four refusals of batch B013550

Method: one overlay (`~/.l/3f08/boot-FX2`, live + SR2 stage, the three other stages copied in; no overlaps between the four), nice 10, BUN_RUNTIME_TRANSPILER_CACHE_PATH=0, real `repo test-file` where the file needs the Original envelope. Overlay deleted at the end.

## SR2c (was SR2b): red, STAGE-caused (plus peer/live reds that are not its fault)
- Stage-caused 1: new test `build/tests/loaded-guards` spawns python but fell into suite `build-workspace-laws` (budget 15000) -> build suite-law "starts processes" failure. Live passes that test, overlay did not. Fix: tree `tests/loaded-guards` added to `build-workspace-phase-laws` in `build/suites/json` (staged, base re-recorded). Result: build suites test 12/12 on overlay and on live; loaded-guards 1/1 via repo test-file in suite build-workspace-phase-laws.
- Stage-caused 2: cargo selection configuration test (13 of 18 red, one first failure closed the Original owner and cascaded). Guard rows still expected a stale-source refusal after the pin removed the re-hash. Rewritten: rows carry `accepted` (schema `boolean`, only policy/bootstrap still refuses, message is the real bounded revision refusal), the other five rows prove the loaded source/policy is kept. repo test-file: 17 pass 0 fail.
- Stage-caused 3: descriptor read batch test mocked the revision module with a self-recursing wrapper (stack overflow in the child). Replaced by the live fs-swap program with the new expectation (loaded source kept, no refusal, 0 reads of the swapped file); unused `revisionModule` const removed. repo test-file: 6 pass.
- Rebased 3-way (clean): compiler ingress configuration ts (stale against live). Seal phase, build authority, config batch, publication tests pass (repo test-file).
- NOT stage-caused (same on live): caching suites (artifacts frozen-origin 15000 budget), process suites unrouted `providers/tests/port-declaration.test.ts` (a peer's file), platforms law (graph-publication, artifacts), store/closures/retention/nx-recovery/shared-writer/admission/lifetime/genuine-birth files (live reds, timeouts under load 35-40; plain bun cannot run them). Retention physical test hangs under plain bun (my pid killed).
- Typecheck: repo typecheck --local --no-importers on the touched .ts files: passed (9 files).

## H440f (was H440e): red = stale + stage-caused + one environment fault
- Stale: 5 files. Live meanwhile landed its own git fsmonitor policy (macOS/Windows true, daemon footprint bounded at 256 MB, with its own tests). That conflicts with the stage's "fsmonitor false everywhere", so stage item 1 is DROPPED (git ts, git tests/schema/oracle/fixture, shared-worktree README). Kept: daemon memory release (supervisor, clean 3-way), scratch tree, foreign baseline (warden loop merged by hand: live import line + the four baseline names; gate clean), narrow watches + lint. Title changed accordingly.
- Stage-caused: scratch-tree test unrouted in process testing suites, and its spawn needs cause `posix-program`. Fixed in the staged suites table (tree `build/scratch-tree` in module-basics, cause added). Process suites test now only shows the peer `providers/port-declaration` row; platforms law only the two caching rows that are red on live.
- Overlay proof (repo test-file): scratch-tree 4/4, warden 80/80, limits probes 6/6, replica boot 26/26; typecheck of the warden loop passed.
- Environment, not the stage: the resident watch test failed in the gate because the real watcher itself failed in the land overlay (even the frame-schema test that never touches the supervisor) and later because `setup-sdk` could not lstat `.cache/nx/installation`. In my overlay `setup-sdk` refuses (`.cache/b/t/image.json` is a link) and plain bun skips the native block (6 pass 0 fail, same on live). Never ran: native watcher tests with the stage's supervisor.

## H488b (was H488) and H481c (was H481b): stale only
- H488b: uploader ts re-merged clean (both `markOfferedV1` calls on the expired and root-key-conflict branches present); the tests file already equals live's base. Uploader test: 15 pass (plain bun on overlay).
- H481c: profile and component-pass ts re-merged clean (registry predicate `cargoProfileOwnerRegisteredV1` re-exported, isolated kind for unregistered owners); typecheck passed. profile-precedence test could not run in the overlay ("test reached the live repository store of the checkout": overlay artefact).

## Queue
Old ids replaced in `after` columns: H444c -> H440f, H445A0c -> H481c, RT1 -> SR2c. Appended `SR2c`, `H440f`, `H488b`, `H481c`, each `after LP1b`. stage.json ids/titles (<=200 chars) updated.

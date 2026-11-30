ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H345/stage (READY, typecheck by the train's gate; any time, no order dependency; rebase note below). Gate check pending (train).

# H345 (rev 2 below the rev 1 text): why g1-m05 (the only Windows worker) never becomes ready

## Evidence read (store origins/g1-m05, g1-m04, all ready-timings.json)
- ready.json: stage tools, running, last write 01:43 (pid 7800), tail "[repository:command] still running after 3069 s". ready-wedge.json 02:36: pid 38132, silent 3167 s, 105 missed beats, text = the plain childRestart text (no "heartbeat thread / event loop" words), so the launcher's verdict was `unproven` (no beat of that pid), not `hung`.
- ready-log-tools.txt: "Funding the dependency store ... installed into it now", then only 4 lines "javascript-preserving-source:103..324 (exclusive, 39 s)", then nothing for 50 min. No "Scope X: installed/restored" line was ever printed in any m05 log.
- ready-log-tools-stalled.txt: stage process 28500 "left no exit file", a new supervisor (26052) had just sent a stop to its tree (adopted at 23:49:30, gone 23:49:56): killed tree, wrapper never wrote its end.
- ready-log-tools-failed.txt (11/27) says "The dependency store is verified current without exclusive access": funding was not needed then. On 11/30 it is not current, so tools funds every scope again.
- ready-timings.json (ok runs, median s): dependencies m12 4 (fleet restore), m16 404, m05 1218; tools m15 34, m11 450, m16 661, m06 523, m05 1710, m04 (linux) 2320. m05 tools: 6 runs ended stage-timeout (soft-cap-idle at the 3600 s stage limit, e.g. 16945 s elapsed incl. restarts), 1 stalled, 1 failed; m04 (linux) tools: 22 stage-failed in a row (nx:source-verification), so funding is not a Windows-only cost, it is a cost of every machine without a pack.
- memory.json: 65 GB, 32 GB available, level calm; not memory. partitions: d: has only nx graphs, no install tree activity; C: has 188 GB free.

## Findings
(a) Supervisor goes silent while its stage runs.
 1. The beat thread (ready/💓️beat) starts in runReady AFTER createReadyPortsV1, the metrics, the code mirror, the host-warden ensure (sync process spawns), mirror.tick() and the dynamic import of the whole ready closure. On Windows under Defender that startup can exceed the 180 s child grace; the launcher then sees a silent record (old child's) and NO beat of the new pid => `unproven` => restart. This matches the wedge note exactly. FIX staged: the beat is the first act of the child process (startSidecarBeatV1 in the sidecar entry, before the role module loads); runReady no longer starts it.
 2. ready.json is written through createReadyStoreWriterV1: one write in flight per file, no deadline. One SMB/NFS call or a Windows rename held by a scanner that never settles keeps the slot in the map forever, every later write only overwrites slot.text, ready.json stays silent for good while beat file (local) keeps saying busy (the launcher then leaves the record alone, only a notice every 10 min). FIX staged: a write that does not settle in storeWriteDeadlineMilliseconds (20 s, schema Policy) is abandoned and the newest text is written next. Residual: an abandoned call that completes late may land an older text; the next heartbeat (30 s) replaces it.
 3. Not fixed (open): heartbeat()/write() silently drop a record that fails READY_STATUS_SCHEMA validation (return without a word); a stage tail line that breaks the schema would silence ready.json with the beat still alive. Needs the refusal to be written as a valid minimal record; not enough evidence to prove it happened on m05.
(b) Funding > 50 min. Per-scope progress lines never appear because the first scope's `bun install` is one child process that prints nothing the stage watcher counts; the watcher only sees the frozen lease counter (javascript-preserving-source:324) and CPU, so the 3600 s stage soft cap ends it as soft-cap-idle, the stage is killed (no exit file) and the next try starts the install from zero (install is not resumable, a partly written generation is discarded). First install on m05 measured 1218 s on a quiet run (dependencies stage), tools stage re-funds after every key change and under load/AV exceeds 3600 s. Scopes are serial by design (for-loop over pending scopes under one exclusive lease lane), so no parallelism either. I could not measure per-file AV cost: nothing can run on m05 and no Defender data is in the store (the pending exclusion remains the user's action).
(c) Fleet restore already exists and is content keyed (javascriptDependencyFleetRequestV1 + fleetInstallScopeV1: key = lock projection + Bun version + recipe + platform + arch(+libc); units are sha256 blobs; restore hardlinks/extracts; local install only on miss). m12 restored in 4 s. It cannot help m05 because (1) the host class is part of the key and m05 is the only win32 machine, so the first pack must come from m05 itself and it never finishes an install within the soft cap; (2) every edit of any package.json/bun.lock in the fleet churns the projection and therefore the key, so even a published win32 pack goes stale within hours.
 Proposed (not staged, needs a Windows run to prove): nearest-state seed. On a miss, restore the newest published manifest of the SAME runtime class (any projection) into the generation directory skipping the lock/fingerprint/shape binding (units stay sha256 verified), then run the normal install (bun reconciles the delta) and qualify as today. Insertion: fleetInstallScopeV1 between acquisition-miss and steps.install; restore mode parameter in fleetInstallRestoreV1. Also a progress sample while the installer child runs (published as dependencies:install:<scope>:<entries seen in the generation>) so the watcher sees movement and the soft cap judges real idleness.

## Stage (5 files, bases = live hashes)
- sidecar/🟦️.ts: startSidecarBeatV1 + call at child entry (root computed first).
- sidecar/🚦️ready/🟦️.ts: store writer deadline; beat start removed from runReady. Rebase note: H335 and H336 also stage this file (different hunks: writer ~l.947, runReady ~l.1661, import l.33); re-apply with --rebase after them.
- sidecar/🚦️ready/🧬️schema/🔣️.json: storeWriteDeadlineMilliseconds 20000.
- tests: store-writer (new: a never-settling rename is abandoned, flush returns, newest text lands; fails on live (flush never settles), passes on stage); supervised (new: startSidecarBeatV1 writes a beat of this very pid for role ready, none for others).

## Proof
- Ran on the coordinator (load 27-36, nice 10, one bun test file at a time, proof overlay with the staged files, later removed): store-writer 6/6 pass on stage, new test fails on live; supervised new test passes on stage. The two OLD supervised tests flake under this load on live code too (2 of 4 live runs red, same assertions), unrelated to the stage.
- Never ran: tsc/land typecheck (train gate), Windows, an actual m05 readiness run. m05 verifies on its next readiness run: expected signs, ready-beat.json with the child's pid within 5 s of start and ready.json updatedMs advancing every 30 s while a stage runs; no ready-wedge.json newer than the stage start.

## Open items
1. Nearest-state seed + install progress sampler (above), plus ticket for an m05 Defender exclusion on C:\semio and %LOCALAPPDATA%\semio (user action).
2. Silent schema-refused status writes (finding a.3).
3. Linux m04 tools fails 22x on nx:source-verification: separate cause, not analysed here.

## Rev 2 (coordinator request: (b) growth liveness, resume, concurrency; (d) refused status writes)

### (d) staged and tested
- createReadyStatusV1: a record the schema refuses is no longer dropped. ready.json gets the LAST VALID record with refusal code `status-invalid` (new enum value in the ready schema and ReadyCodeV1; bilingual text names the first schema problems), and the line is said once per distinct fault through the new `report` port (wired to the service log). If even the fallback is invalid nothing is written (unchanged), but the log line still says why.
- Test: ready/🧪️tests/🚨️status-invalid (valid write, then a refused one: refusal present, tail of the last valid record kept, updatedMs advanced, one bilingual log line, same fault not repeated). Fails on live (file keeps the old record, no line).

### (b) liveness by growth: staged and unit-tested
- New module dependencies/📈️install-growth (schema-first policy: 15 s beat, 400k entries, depth 12): `sampleInstallGrowthV1` counts entries, file bytes and the newest mtime of the install directory and the Bun cache directory (no file reads, no link following); `startInstallGrowthV1` samples per beat and publishes `dependencies:install:<scope>:<entries>:<bytes>:<mtime s>` as lease activity ONLY when the sample changed (a truly idle install shows nothing, a progressing one never looks idle). Wired into the funding producer around the installer child (publication/🟦️.ts, one hunk). The stage watcher's progress key is built from those activity lines, so growth now counts as progress.
- Tests: sample equals a Python os.walk oracle (entries, bytes), bounds by entries/depth, missing dir; publish only on change, stop ends the beat.
- Never exercised end to end: the wiring itself (publication/🟦️.ts is only covered by the train's typecheck and gate; no behavioural test reaches the producer without a real Bun install).

### (b) resume and concurrency: NOT staged, with the reason
- Cache: the Bun cache dir is only purged on the cache-link-refusal path of the synchronisation installer, never on a soft-cap or stage kill, so it already survives retries (verified by reading all purge call sites).
- Partial store: the funding producer retains the unready generation roots (prepareRepositoryDependencyUnreadyRebuildV1 / retainRepositoryDependencyUnreadyRootsV1) and then REQUIRES fresh canonical absence immediately before staging ("Actual fresh canonical absence required"), so a retry installs into a fresh generation by design; resuming inside the partly populated one would reverse a protocol invariant guarded by the native ownership receipt and fences. With growth liveness the kill that causes the restart should no longer happen on a progressing install; a true resume needs its own design (adopt the retained root as the install target when its staged inputs equal the plan, fence it, let Bun reconcile) and a Windows run.
- Concurrent scopes: the pending-scope loop shares one input receipt, one exclusive lease lane and a sequential fence per scope, plus one memory grant sized per installer; running scopes in parallel needs per-scope grants and a fence that tolerates interleaving. Not safe to stage blind.
- Both are therefore open items, together with the nearest-state seed of rev 1 (which attacks the same cost from the other side).

### Incident (mine, repaired)
While building the proof overlay a copy through a symlink wrote my staged publication/🟦️.ts into the LIVE file for about 1 minute (02:50 to 02:52). I restored it byte for byte from the recorded base (hash 33182427b20b) and fixed the overlay builder (it now unlinks symlinks before copying and never writes through them). Anyone who synced that file in that window has the 700-byte hunk of this stage in it; the base restore overwrote it again.

### Rev 2 proof status
- Ran (coordinator, nice 10, load ~30): install-growth tests 2/2; rev 1 tests unchanged.
- (d) test ran after the peer repaired live (02:54): status-invalid + store-writer 7/7 pass on the stage; the (d) test fails on live ready code (0 pass 1 fail). All 6 bases still equal live at 02:55. Typecheck by the train's gate; wiring of the growth sampler into the producer is not behaviourally tested.
- Land order: after H335 and H336 (ready/🟦️.ts), publication/🟦️.ts has no other stage in my list.

# A small kernel for a waiting `capacity run` (30 December): step 1, prototype

**Result: the kernel falls from 133 MB to 53 to 56 MB, so a waiting call falls by about 80 MB, below the 100 MB asked. No stage built.**

Prototype and scripts: `/private/tmp/claude-501/s/988165148325/scratchpad/small-kernel/` (`build.py` cuts the needed declarations out of the live files into virtual leaf modules and seals them into a snapshot, `run.sh` starts it with the live loader, `measure.sh` measures and ends the chain).

## Measured

Hub, `--memory=100000`, child `/bin/sleep 600`, `footprint`, both waiting at "Queued in the scheduler at position 1".

| Process | today (150 s) | with the small kernel |
|---|---|---|
| native `repo` | 10 MB | unchanged |
| bun, live door | 66 MB (peak 182) | unchanged |
| bun, sealed door | 20 MB | unchanged |
| bun, door-kernel | 133 MB (peak 160) | 53 to 56 MB (peak 64 to 72), four runs |
| together | 229 MB | about 150 MB (sum, not run as one chain) |

The new figure is the kernel process alone, started directly with the loader the way the sealed door starts it.

| Small kernel variant | footprint |
|---|---|
| loader and entry check only (47 files) | 14 MB |
| all modules loaded, nothing run | 30 to 33 MB |
| waiting | 53 to 56 MB |
| waiting, `Bun.gc(true)` every 10 s, also with `MIMALLOC_PURGE_DELAY=0` | 53 MB |

- Closure: today's runtime kernel 5,444 files, 54 MB of source; prototype 365 files, 4.9 MB.
- `--memory=100 -- /bin/echo hi` through the prototype: admitted, printed `hi`, exit 0.
- `🧭️selection/🧬️schema/🔣️.json` (the kernel table) is a native input: the scan `readyNativeEmbeddedV1` reports it for the build script of `⌨️cli`.

## Read

- Every one of the nine kernels has 4,933 to 5,532 files. Edges that tie the knot: `⌨️command/📥️entry/🪪️original` (to `🏃️process/🔌️providers` and `📥️source/🔏️closure/🚪️command`), `🧭️invocation/🟦️.ts` (to `🕸️graph/🚪️admission`), `🌡️host-capacity/🟦️.ts`, `🌡️host-capacity/💽️disk` (to the disk recovery writers), and `🚪️door/🟦️.ts` (literal loaders of every light command). The capacity command and the scheduling module reach them.
- The loader reads every file of a snapshot into memory before the entry runs, so only a smaller closure helps; a lazy `import()` does not.
- The kernel is chosen in TypeScript: `🧭️selection/🟦️.ts` names the kind, the trampoline pins the group and names the kernel in `SEMIO_SEALED_DOOR_KERNEL`, the sealed door enters it. `🏛️sealed/🔣️.json` holds no list of kernels; the list is the `kernels` table of the selection schema.

## What a new entry would need (inferred)

- **Not** an entry in the `kernels` table (native input). A second, TypeScript-side table in a file no build script names, read by the selection, the trampoline (`everyKernelEntryV1`) and `📍️establish` (`partitionEntryKeysV1`). The existing `hostEntry` of a partition plan already says "another kernel serves the door role".
- A kernel entry that answers the check argument and the door role.
- Real splits (the prototype only copies) of seven modules: capacity command, scheduling, host capacity, disk wait, disk watermark ports, door planning, captured command proof. Plus a test that bounds the closure.
- Chosen only for `capacity run` with a child other than `repo` (the cargo grant floor needs the large module).

## Could go wrong (inferred)

- A `capacity run` nested under a parent pinned before the landing finds no such kernel in its group and is refused (`partitionKernelMissing`); the door would need a fallback to the runtime kernel.
- One import added later ties the 4,600 files back in.
- One more kernel in every promotion (limit 16, now 9). Cost not measured.
- The prototype ran only the granted and the waiting case. Cancel, signals, guard kill, nesting and the 07:19 hang were not compared (step 2).

## Whether the plan holds

- Fall of the kernel: 133 - 55 = 78 MB. Against the 130 to 159 MB of the earlier table: 74 to 106 MB; only the upper end passes.
- To fall 100 MB from 133 the kernel would have to wait at 33 MB, which is what it takes to merely load the modules. Running them costs another 23 MB (inferred: working-directory fingerprint over the repository, scheduler store, gate state); a collector call does not give it back.
- The largest other holder is the live door (66 MB, peak 182), now larger than the small kernel would be. Not examined here. A waiting call can only fall by well over 100 MB if that process shrinks too.

## Traces left

The prototype ran against the real gate and scheduler (waits of 40 to 150 s, ended by me; grants of 100 and 512 MB for the fingerprint and the echo) and, in the first runs, against a scratch capacity directory. No live file changed; no stage.

# The wrapper that never returned (g1-server-3804): cause before repair

## Measured

- Live `runSealedDoorV1` (`🏛️sealed/🚦️trampoline/🚀️launch/🟦️.ts`), a child that leaves a detached process holding its error stream for 20 s and ends at once: the call answers after 20.2 s, with exit code 0. A SIGTERM to the wrapper alone at 3 s changes nothing. Without the left-over process: 0.5 s. A left-over process that holds only the start report (descriptor 4): 1.1 s. With the error stream inherited instead of piped: 0.1 s.
- Stage `finished-run-returns-stage` (test only, no repair): `🧪️tests/finished-child.test.ts` with `finished-child.json`; on live text 3 pass, 2 fail ("late" instead of 0 and of 7 after 5 s). Checks: applies; 0 files into the native repo; stage reach clean; sync digest: the launch file **is** one of its 4,177 files, so a repair there changes the sync service's code digest.
- `run.json` of the run: state finished, exit code 0, 1,570,206 ms.

## Read

- Line 46: the answer is given only on `child.once("close", …)`, which also waits for the error stream to close. Nothing bounds that wait. The inner relay of `capacity run` (`🌊️relay`, `awaitBlockingStdioExitV1`) has a bound for exactly this; this launch has none.
- Lines 34 to 38: while it waits, SIGINT, SIGTERM and SIGHUP are only passed to the child, which is already gone.
- Only the live door launches with a piped error stream (`onNotStarted`); the sealed door to kernel launch inherits it.
- "lost pause evidence" is a line printed by whichever process writes a `lost` event for some ticket, after its journal write (`🗓️scheduler/💾️store`, line 212). Nothing waits on it. The blocker says the same line appeared in a run that went on. The journal no longer holds ticket 3d953d4c, so whose it was is unknown.

## Inferred, and how sure

- **That line 46 can hold a finished wrapper for as long as something holds the stream: certain (measured).**
- **That it is what happened at 10:29: likely but not proven, about one in two.** It fits: no child, grant gone from `capacity status`, waiting in the event loop, exit code 0 afterwards.
- **Does not fit without a further assumption:** in the reproduction SIGTERM to the wrapper alone ends nothing. The recorded end at 10:46 needs the SIGTERM to have reached the holder too (a signal to the group or to all processes of the run), or the holder to have ended at that moment. A left-over process is not a child, so "no child left" does not exclude it. Which process that was is not determined; the test run's own processes write into the relay's pipes, not into this one.
- **Other possibility, not tested:** Bun lost the exit of a child. The repair below would not cover it.
- **For the next occurrence, before anything is ended:** `ps -axo pid,ppid,pgid,stat,command` and `lsof -p <wrapper>` with the holders of its pipes.

## The kernel, after lean-builds named the process (79986 got the SIGTERM alone)

### Measured

- Through the real `capacity run`, a child that exits 0 and leaves a detached process holding stdout, stderr or both: returns 0.7 s after the child, says that a background process holds the output; with 3 MB written at the end all of it arrives. The relay is not the place.
- Bun 1.4.2: after SIGTERM listeners were added and removed, the signal kills again (143), also when a listener raises it again itself. A top-level await that never settles keeps the process alive for ever, with nothing open; a listener then swallows SIGTERM.
- The test `repo capacity run leaves with the command's status when a leftover handle keeps it alive` (`🌊️blocking-stdio`) is **red on live**. It hands a `settle` guard to `runCapacityCommandV1`; the module `⌨️command/🏁️settle` exists (60 s, then leave with the command's status and say so), the command never takes it. `git show HEAD:` of the command has no `settle` either.

### Inferred

- Exit 0 after one SIGTERM means a listener other than the run record's was still registered, so the kernel had not finished `capacity run` (most likely `runShared`, which listens from start to end), and that the signal, its abort or the wake-up let the rest run.
- **The place is not found.** No child pipe, lock or database was open, so it waited on a timer or a promise. `capacity run` passes no `learn`, so the gate's wait after the heartbeat stops is not on this path.
- Wiring the existing guard would end such a kernel 60 s after its command, whatever the cause. It is a backstop, not the cause; not built, waiting for a decision.

## Built: `finished-run-returns-stage` (not landed)

- The launch now waits as the relay does: after `exit`, at most 5 s for the streams, 500 ms without data, then the child's status and one line. The rule moved to `🏗️build/🏁️drained-exit`, used by both (the closure law of the door forbids any module of `🌡️host-capacity`).
- `🧪️tests/finished-child.test.ts` + `.json`: 12 of 12 pass on the stage; on live 7 pass and exactly the 5 cases with a left-over process fail. Cases: ends well, error, SIGTERM, SIGKILL, stop and continue, cancelled from outside, 16 MB at the end with and without a left-over, left-over silent and writing, a launch inside a launch, German line. The guard and a nested booking themselves were not involved; signals stand in for the guard.
- Neighbours on the stage: failed-door 1/1, custody 3/3, host-closure 8/8, blocking-stdio 9 pass 2 fail, the same two as on live (the guard above; an orphan line expected on an injected stream while it goes to the process's error stream).
- Not run: the door closure law on the stage (the mirror ends with "No-follow authorizer DATA directory required"; on live it is 5 pass 1 fail). By the sealed manifests the door grows by exactly the one new file. No type check, no Windows, `lingering-run` not run.
- Checks: applies; 0 files into the native repo; stage reach clean; sync digest: both changed files are in it.

# g1-m03-622, "Interrupted system call"

## Read

- "(os error 4)" is how Rust prints EINTR. The native repo, gate, scheduler and cli sources searched call no `poll`, `kevent`, `flock`, `waitpid` or signal registration themselves, so no call to name was found there. `repo run …:dev` also runs other native programs (the build tool) that could print the same text.
- The memory guard pauses processes with SIGSTOP and SIGCONT; some macOS waits return EINTR after that. Not shown to be the case here.

## Specification (not built)

- The run record of one of the two runs on g1-m03 is needed to say which program printed the line; nothing was asked of a worker.
- Whichever it is: a wait that ends with `ErrorKind::Interrupted` without a cancel request is repeated and keeps its place in the queue, and an error that leaves names the operation, not only the system text.

# Three reports of the queue (read through `blocker_list`; report texts only, nothing examined)

- g1-m18-1322: other cause; a carrier holds 512 MB while its nested request queues for its own 768 MB.
- g1-m03-621: other cause; a shared lease queues behind a waiting exclusive request while a capacity grant is held.
- g1-m03-622: other cause; `repo run …:dev` ends with EINTR (os error 4) in the queue, so it ends and does not hang.

# Why the native disk wait says "not supported" here

## Measured

- The installed `repo` binary (`g/f13dd8e5…/repo`) does not contain the bytes of the live `🗄️cas/🧬️schema/🔣️.json` (34,955 bytes). It does contain the live volume schema and directory schema.

## Read

- `💽️disk/physical.rs:108-111`: `Scope::from_source` returns nothing when a law file of the tree differs from the copy compiled into the binary (`disk_admission_laws`: the CAS schema and the volume schema). Then `prepare_child` is an error and `supports_child` is false (`🦀️.rs:141-155`).

## Inferred

- So `Scope::supports` (line 166) is never reached: the CAS schema changed after the binary was built, and that alone switches the native wait off. It should come back with the next native build, and go away again with the next change of that file. A lasting answer would compare only the fields the native side reads, or a version number, not every byte.
- Not checked: that the binary was built from an older text of this file and not another spelling of it, and that no other condition declines after this one.

# Hand-over: the two stages for a finished run that does not leave

`finished-command-leaves-stage` (53a5bf9b7b9f6acb) is live. `lost-exit-is-noticed-stage` (f7e4fa9401b4302a) applies to live's text with the guard live; no rebase.

## Measured, lost-exit alone on live's text

- `lingering-run` 15/15, `blocking-stdio` 11/11, `finished-command` 12/12, `finished-child` 12/12, `failed-door` 1/1, `custody` 3/3.
- Red, the same on plain live: identity `law` 2 of 4 (same two cases, same list, naming none of these files); identity `zombie-grant` 5 of 5 (tests parts of the identity module that are lost, below).
- Checks: applies; 0 files into the native repo; stage reach clean.
- Not run: type check, Windows, Linux (the `/proc` branch of `processPidEndedV1` is not run), the door closure law on the stage.

## Sync digest

Changed: `🏃️process/🔖️identity/🟦️.ts`, `📚️library/🏗️build/🏁️drained-exit/🟦️.ts`; the new `🏁️drained-exit/🔣️.json` comes with it through the import.

- Read: the running daemon is native. `📒️journal/🟦️.ts` imports the identity module statically; no static chain reaches `drained-exit` (measured earlier).
- Read: a TypeScript daemon sees the digest differ (`🩺️attest`), and after the quiet time runs `self-check` on the new code (`🔁️replica/🟦️.ts` 4690 to 4700), seals a copy and restarts into it; if the check fails it keeps the old code and publishes the refusal. This is what every change of a digest file does.
- Not run: the self-check on this text.

## Comparison with the originals of g1-m03

| File | Differs from the original | Why |
|---|---|---|
| relay | original holds the watch itself and imports `ownedChildDecisionV1` and its notice | the watch is in `🏁️drained-exit`, shared with the door's launch, which may load nothing of the capacity family; own notice, in both languages, saying which status counts |
| relay, notice to a passed stream | none | taken over (`relay-notice-stream`) |
| command | original's status line reads the child's code first and knows `interrupt` | live's `stoppedRunExitV1` decides since; kept |
| command | the guard is also told of a new child and of the recording phase | the coordinator's conditions |
| command, status printing and lazy sealed status | not in the stages | other work |
| door | port type now as the original's (sync or async factory) | taken over; the lazy loading is as in the original |
| door, unknown option and missing subcommand, help language | not in the stages | other work |
| identity | only `processPidEndedV1`; the exiting state of macOS and `LC_ALL=C` taken over; Linux reads `/proc` | the rest is a liveness model of its own, other work |
| lingering-run test | none, the cases are line for line | |
| lingering-run vectors | none | |
| door driver | unchanged from live | |

## Other lost changes seen (not mixed in)

- `requester-gone` (its JSON vectors are not among the originals), `drain-stop-refused` (9 lines).
- Identity: liveness world and memo, zombie state for held records, Linux boot anchor, `signalRecordedProcessV1`, `processWriterAliveV1`; `zombie-grant` is red on live for this.
- Capacity command: status lines with quantities and pressure words; the sealed status loaded only when asked.
- Door: refusals for an unknown option and a missing subcommand; help language resolution.
- Settlement module: another language helper.
- The full list per path: `lost-on-21-december.tsv`; wider and unverified: `lost-on-21-december-wider.tsv`.

# The two bookings name their step (`admission-line-names-its-step-stage`)

Built in TypeScript (9c84dd3d305b78a5): every line of the two gate calls ends in `[step: fingerprint of the inputs]` / `[step: run of the command]`, or the German words. No memory rule changes. 3 of its files are in the sync digest (`🎫️gate`, `🎫️gate/📋️contract`, the library's `🌡️host-capacity`).

Specification for the native route (not built, native files are held):
1. The lines the native gate prints for the reservation of `🏃️run/fingerprint.rs` end in the step "fingerprint of the inputs", in both languages.
2. The lines for the run's own reservation end in "run of the command".
3. The words come from one table both routes read (`🎫️gate/🔣️steps.json`), not from a second copy.
4. One test per route that reads the two admission lines of one `capacity run`.

# g1-m03-622, five points

1. `repo run <project>:dev` ends with exit 2 and "Interrupted system call (os error 4)" after 10 to 16 min in the capacity queue; the server never starts.
2. Still open: last reported today at 13:23; not reproduced, no record of it on the hub.
3. Cure (inferred): the native wait repeats an interrupted call, and the error names the operation. The call cannot be named by reading.
4. Files: native only (`⌨️cli`); no TypeScript way round.
5. Dangers: a native input, so it needs a release; no contract or sync-digest file (inferred).

# A booking that waits while holding 256 MB (read)

1. It is the tooling freshness check (`verify.checkMegabytes` 256, a quiet booking), made by the promotion in the trampoline (`🏛️sealed/🔁️promoter/🎟️capacity`), in the top bun.
2. When something is to be published it grows the same grant to the publication size (1,007 MB would fit): it keeps the 256 while it waits.
3. It does not block itself with its own 256. Inside a command's grant it grows that enclosing grant instead: a booking waiting inside another. Others lose the 256.
4. It gives back: after 20 s it releases and books a smaller step; the last step holds again, up to 300 s while nothing moves, then it defers and releases.
5. Inferred: not the 512 and 768 of `g1-m18-1322`, which are the fingerprint and the run.

# `would-promote.py`: would the tools still be promotable with this stage?

`T/would-promote.py <stage | --live>` with `T/would-promote-capture.ts`. It books its own memory (`bounded.py`); run it plain: `python3 -I would-promote.py <stage>`. Exit 0 promotable (one line), 1 refused with the promoter's rows, 2 anything else.

How: a copy of live with the stage over it under `/private/tmp/wp…` (a shorter root than live's, so the path limit gives no false red; `node_modules` cloned as a whole), the promoter of that copy run with `stage: true` into a private store, all writes below live refused by the kernel. Entries: one kernel that holds every changed file (more if none holds them all), the door when it holds one, the largest kernel when no file of the stage is in a closure. A one-second look for undeclared computed sites runs first and can only refuse (`WOULD_PROMOTE_QUICK=0` skips it).

Measured on the hub: about 3 to 3.5 minutes plus about 1 minute to remove the copy, peak 0.1 to 0.95 GB (`WOULD_PROMOTE_MEMORY`, default 1536 MB booked).

| Case | Exit | |
|---|---|---|
| untouched live | 0 | 5,554 of 5,554 files of the promoted manifest |
| 14:15 stage without the row | 1 | first look 0 s; full capture 171 s, the promoter's sentence |
| 14:15 stage with the row | 0 | |
| a new site with its declaration in the stage | 0 | |
| the same without the declaration | 1 | |
| a missing import | 1 | |
| a file that does not parse | 1 | |
| a stage folder that does not exist | 2 | |

Limits: the text of 14:15 is rebuilt (that stage over today's live, the row taken out). No case changed a file of the door or removed a file. Hub only: it lays the copy from this machine's promoted manifests. It does not run the promotion's suites.

## `would-promote.py`: further paths, and no command from a copy

`python3 -I would-promote.py <stage>... | --live`. Several stages are laid over live in the order given. Each run has its own copy, store and memo.

- **Copy rule (read).** No collector, clean-up, retirement or watermark is on the path: a staged promotion returns before the store is collected. But the load check of the sealed door ran `repo leases status` and `repo capacity status` through the candidate, from the copy, while only live was closed for writing. Now the copy declares no check commands, and `/Users`, `/private/tmp`, `/private/var/folders` and `/Volumes` are closed for writing except the run's own folder, which is also its HOME and TMPDIR. One run of mine (the first harmless-door test) ran the two commands the old way.
- **Nothing promoted.** Changed, new and deleted files that no promoted file reaches, followed over today's imports and not only over the last manifests: one line, exit 0, in seconds.
- Fixed on the way: a file imported since the last promotion was only linked into the copy, so the run ended in doubt.

| Case | Exit |
|---|---|
| sealed door, harmless change (door and one kernel captured) | 0 |
| sealed door, undeclared site (first look and full capture) | 1 |
| door body (`🚪️door/🟦️.ts`), undeclared site | 1 |
| `finished-command-leaves-stage` | 0 |
| a deleted file nothing imports | 0 |
| a deleted file still imported | 1 |
| `old-images-test-goes-stage` (read only); a stage of tests only | 0, nothing of it is promoted |
| two stages, the second made on the first; two files, site and declaration | 0 |
| two stages changing one file, not built on each other | 2 |

A run takes 3 to 5 minutes alone, up to 10 with others beside it. The self-check commands and the suites of a promotion are not run.

## would-promote: a false 2, cured (2026-12-30, evening)

- **Fault (measured).** `workers-name-what-withholds-stage producer-knows-the-fence-stage` gave 2, "No-follow authorizer DATA directory required". The copy only linked 16 `🧬️schema` folders beside modules newer than every promoted manifest; in live all 16 are real folders, none comes from the two stages.
- **Cause (read).** The discovery walks `<folder of every captured source>/🧬️schema` with everything below, and follows relative `.json` literals. The copy took its folders from the last promotion's manifests, which cannot name a folder added since.
- **Cure (in the script, installed by rename).** For every code file it holds, the copy makes the whole `🧬️schema` subtree and every relatively named `.json` real, whatever kernel. A folder of that set that is still a link now ends the run with a sentence naming it.
- **New.** `WOULD_PROMOTE_KERNEL=<kernel folder name>` captures that kernel too, e.g. `preflight`.
- **Measured after.** The two stages: 0, preflight, 5,413 files, 221 s, 6 of 17 stage files in these closures. Untouched live, preflight: 0, 5,407 files, 283 s.
- **Real promotion (inferred).** It would not have refused for this reason. The self-check commands and suites of a promotion are still not run by this script.

# Build Progress and ETA Audit

Read-only sample on 2026-12-03. The Process WASI request was still waiting for its 4,096 MB admission after approximately 7,877 seconds; the corresponding process compile output remained empty. Capacity reported nine waiting operations and insufficient effective spare. Robotic follows the paired path and has no terminal WASI build receipt in the checked owner files. Admission time and paired completion therefore have no supported bounded ETA.

The private Hub native Cargo log had fresh writes, reported 9,722 seconds elapsed and contained 543 distinct `fresh=false` package/target artifact rows, up from 377 in the previous recorded sample. A recent `semio_plugin_actor_input_decoder` artifact demonstrates progress. The sampled Cargo JSON had no `build-finished` or diagnostic error message. There is no reliable total remaining unit count or comparable completed same-source/profile receipt; trusted component, descriptor and publication work follows. An ETA range would be speculative.

The fresh fleet worker snapshot reported zero Ready, 14 working, one silent and one absent. This is not a forecast of future readiness. No duplicate job, build, deployment or remote action was started.

## Native Hub Plan and Compiler Progress

At 2026-12-03 18:52 CET, the private Hub log identified a 2,207-unit artifact plan and 800 emitted Cargo compiler artifact records across 622 distinct package-and-target identities. Recent emitted outputs include JSON and plain-text artifact units. The phase has not returned a Cargo build-finished message. Plan units and emitted Rust artifacts have different accounting, so this sample supplies a concrete phase and ongoing compile evidence without a remaining-work percentage or bounded completion estimate.


## Local worker setup grant released

The local fleet readiness setup previously held 2,681 MB under PID 297. The owned terminal log at 18:43:04 UTC reported exit 1 after the 1,800-second no-progress preparation timeout, with 17 binding changes recorded and no unresolved source transition reported. The setup PID, child, grant and lease were absent from the following authoritative samples. Capacity dropped from four running grants to three and no manual cleanup ran.

The next Process WASI sample still showed only 3,199 MB of sufficient spare against its 4,096 MB reservation. The newer native proof retry is queued behind the aged request. The 512 MB Process WASI source owner is still live and holds an input snapshot required by that pending compiler. The capacity display classifies that quiet holder as orphaned because it has no compiler child; the active source reference explains why it remains needed. The private Hub and its live `rustc` descendants continued. Linux and Windows preparation published fresh heartbeats without reaching Ready for signed dispatch.


## Dependency preparation failures across workers

Fresh `g1-m13` and `g1-m16` tool logs show the same 1,800-second preparation timeout as the local worker, with 17 and 19 completed binding changes respectively. The local log records increasing native input reads from 22,310 through at least 22,631, and a provider replay increasing through 20,012, while its step meter continues reporting 1,746 and 1,777 seconds without progress. The current checked-in meter schema already recognizes those issued counter families. Its local modification time follows the failed host process's start, so an already-loaded older implementation is plausible. The loaded-version check and replay remain open.

`g1-m14` reported a separate fast failure after 945,984 preparation steps. The newest tools log explicitly rejected `dependency-stamp.v1.json` because its dependency image selected plan did not declare that role, reference `6d45fbb8`. The current owned fleet status listed zero workspace-ready workers. An earlier `g1-m01` worker record already proves one WASI compiler unit was offloaded, so action readiness and compiler delegation remain separate evidence.


### Binding-only progress now reaches the preparation watchdog

The current input-read and provider-replay counters already reset the owned preparation watchdog when they increase. The live-child test verified that route. The current watcher previously discarded `dependencies:sync-bindings:322/326:canonical:305:changed:17` because the message has four related counts. The schema and watchdog now accept genuine forward work only: exclusive activity, strictly increasing completed bindings, a fixed total, completed no larger than total, and canonical plus changed equal to completed. Repeated, decreasing, malformed and inconsistent reports remain ineligible. The focused real-child check passed 46 assertions and the independent Python oracle passed 64. Workers already running an older source cut need to load the repaired code before this can affect readiness.

The `g1-m14` rejection also has a current producer. The provisioner writes two dependency stamps into the dependency partition root, while the closed image-role contract refuses the observed stamp filename. Its owner is checking whether those checkout-specific records belong outside the portable image roles and how to keep atomic temporary writes isolated.


### Corrected Process WASI compile admitted

At the 2026-12-03 19:52 CET check, Process had its exact 4,096 MB reservation (6,469 MB available at admission, with a 2,048 MB floor) and was compiling under Cargo PID 66218 on the retained `36c5d9e62ebe` cut. The command uses `cargo rustc --lib --locked --target wasm32-wasip2 --profile wasm-prototype`. The first measured sample contained 92 actual compile-start lines and a live `rustc` descendant. That count measures activity. The Process and Robotic locked graphs had already passed on this cut. Component creation, Robotic build, publication, all three World journeys, other mounted browser gates and cold custody tests remain ahead. Earlier equivalent Process runs took 65–75 minutes after admission.


### Worker retry and edit-health evidence

The dependency stamp relocation passed 15 focused tests on macOS, including both checkout-local control paths, the native descriptor publisher, the linked-ancestor refusal, the Ajv location fixture and the independent Python decision table. `g1-m14` started another tools attempt at 18:57 UTC, counting preparation work again. The publisher was still running, and its report does not establish that it loaded the relocated writers or has recovered the old image. Linux and Windows preparation also remain active without Ready.

The fleet publisher for `g1-m11` refreshed its top-level report after the local source corrections but retained its older TypeScript broken-lane record. The local exact type and regression checks are green. An updated fleet TypeScript result remains outstanding. The operation-progress job was already through its bounded wait and in setup. The current Process compiler log had advanced to 261 compile starts with no error-level Cargo line at the sample.


### Linux inode headroom and Windows phase change

Linux readiness tools attempt 51 progressed into its installed-path scan. Its physical mirror reported 49,540 free inodes out of 5,966,400 with about 106 GB free in bytes. At 19:00 UTC the worker-owned fleet dry run `d2e3713c51b6` finished for `unit-cache`, `ticket-output`, and `overlays`, forecasting zero bytes and zero eligible items in all three classes. No cleanup was executed. Windows readiness dependency attempt 196 advanced from 3,089 to 69,475 installed paths and then entered its fleet-seed phase. Its seed summary contained one failure and no terminal readiness result followed at the sample. Both hosts remained unavailable for signed native test dispatch.


### Linux inode guard stopped tools and automatic recovery started

At 19:02 UTC the owned Linux tools stage exited 1 under the disk guard. The worker measured 14,526 free inodes out of 5,966,400 while about 106 GB remained available. Its next publisher record shows the automatic recovery stage collecting toward an admission target of 150,000 free inodes. The collector trace reached 81,396 while recovery was still running. The earlier requested dry run examined only three collectors and found no eligible items in those classes. The automatic recovery covers a broader worker-owned sequence. No manual cleanup or deletion was performed.

The operation-progress Cargo test still runs on a provisional root. Independent inspection found that the current per-file execution and manifest observations and existing Cargo lane dep-info do not establish the complete compiler-consumed closure for this invocation. Its eventual results remain usable as diagnostics. A coherent scoped verdict still requires a coherently held run or complete, invocation-bound evidence for the selected inputs.


### Linux tools resumed above the inode floor

At 19:08 UTC, g1-m04 had restarted tools preparation on attempt 52 after automatic disk recovery. Its current tools log records 238,748 free inodes and direct dependency-store funding activity (`dependencies:funded-ownership:list:21056`). The earlier partial census at 19:06 UTC still read 81,361, so the recent tools log and running publisher establish the newer state. Linux remains unready for signed native test dispatch. Windows is still in dependencies with a live publisher.


### Native Cargo wrappers contribute to host admission pressure

The active operation-progress Cargo PID 8524 had 19 distinct direct Bun compiler-wrapper children at one sample, generally about 50–90 MB RSS per wrapper. The parent advertised `CARGO_BUILD_JOBS=1`, `SEMIO_COMPILER_PARALLELISM=1`, and `SEMIO_UNIT_CACHE_SLOTS=1` plus an authenticated jobserver endpoint. These settings and wrapper processes alone do not establish how many native compiler units ran simultaneously. The exact scheduler and jobserver relationship is under read-only review. The host at the adjacent sample had about 5.96 GB swap in use and the Warden was regulating over-grant memory use. Process WASI had a live `rustc` compiling `semio_plugin_actor_input_wire`, and the native proof retry remained queued.

Linux remained in tool preparation with fresh dependency frontier activity and 238,713 free inodes. Windows remained in dependencies with 12,914 MB free. Neither worker had become Ready for signed dispatch.


### Windows seed refusal and wrapper admission scope

The active Windows dependency log names the seed failure: the installer skipped its scope because `node_modules/@semio-tech/2d-compute` was classified as a non-relocatable link. The current pack code rejects every drive-absolute target before checking its workspace boundary. It also checks native junction text before normalizing Windows separators and namespace prefixes, even though its fingerprint and restore use normalized text. This explains a concrete failure mode consistent with the Windows report. The live link target itself was not exposed in the log. The dependency stage carried on after the skip, so the seed refusal alone does not establish a terminal readiness failure. Its scoped platform fix is in progress.

Read-only inspection confirmed that the local one-slot Rust gate is after wrapper cache lookup and fleet dispatch. In a later sample, 11 direct wrappers under the native operation-progress Cargo process were sleeping, with one observed scheduler child. The private pool assigned to a single compiler applies to that compiler's internal work. The sample demonstrates wrapper residency, but does not prove a Cargo jobserver token defect or multiple local rustc units. No scheduler setting was changed.

The current Process WASI log had 463 compile starts and the native operation-progress log had 157 at the terminal-marker check. Neither log reported an error-level Cargo line at that point, and neither job had a test or build verdict.


### Shared checkout drive-link fix verified

The shared worktree now uses the same workspace-bound drive-link classification for fleet publication and restore. It normalizes the junction text before path confinement and recognizes namespaced and ordinary drive paths within the authenticated checkout. The focused run passed 20 independent Windows path assertions, three cross-drive fingerprint assertions and two POSIX confinement assertions. UNC and case-variant path components remain outside the declared fixture policy. This is a focused verification of the currently shared fix. No signed Windows seed success has been observed.

The latest Windows publisher still names the dependency stage. Its last tools and dependency receipts have no terminal successor, and the most recent launcher wedge entry predates this supervisor. Linux tool preparation continues to emit live native-input staging progress after inode recovery. The private Hub and both Process compilers remain live.


### Windows machine heartbeat and readiness record diverged

A current `repo fleet status` sample at about 19:14 UTC reported the Windows machine heartbeat one second old and its dependency readiness record 181 seconds old. It classified g1-m05 as silent for readiness while recording the stage as running. There was no terminal result and no fresh wedge record for supervisor 55572. Linux tool preparation separately emitted native input stage 2,756 and 236,796 free inodes. The unsigned watchers still held only their owner markers, and the managed signed source retry had no identities to publish yet.

Both native Viewer archive directories were empty when checked. The mounted Viewer gate explicitly requires the new 200- and 660-step native archives plus their oracle JSON and a successful archive preflight. The controller’s live wait remains necessary. The current Process and Hub compilers were preserved.


### Linux verified a fleet dependency restore

At 19:17 UTC the Linux tools log showed extraction of a 741,074,370-byte dependency pack for `♻️mit-bestand`, followed by the completed restore event for `inst-9d8ae0caaf6cbce36aae3466df17da1b0f363b571f8d0439e0b5d9b7cbde072e`. The implementation emits that key only after extracting units, restoring links, and checking the restored fingerprint and shape against the publisher. This is a real fleet dependency restore. The same worker sampled 170,599 free inodes and still reports tools preparation with `ready:false`.

The adopted Windows supervisor 51824 also resumed publishing fresh dependency heartbeats and a current log footer with 15,755 MB free. The earlier seed refusal is still the newest seed verdict. No completed Windows readiness or signed native suite has been reported. The g1-m11 TypeScript diagnostics at this sample pre-date the most recent local changes.


### TypeScript reporter still carries pre-fix diagnostics

At 19:20 UTC g1-m11 issued another TypeScript report with the same ten diagnostics from the pre-fix code. The current local files still have the explicit snapshot fixture types and the structural Cargo stat interface. The g1-m13 shared journal contains the Cargo verifier's exact current digest at 19:20:21 UTC. The bounded check of the latest three journal segments did not yet find the two exact snapshot fixture digests. This sample establishes the local fixes and one published update. It does not show which versions the remote checker actually read. No source was reverted or changed to clear an unbound diagnostic.

Process WASI stayed active at about 30 minutes from Cargo admission, and the native operation-progress and private Hub jobs stayed live. No gate reached its terminal verdict.


### Linux Hub scope restored and replica evidence

The Linux tools log records a second verified fleet restore, this time for `🌎️hub`. The extracted payload was 741,074,434 bytes and the completed key was `inst-40b740e245c7c03641c3eaf5646acfc4b98e727fb33c7f983a4128499f20fc79`. Free inodes were 104,735 afterwards. The tools stage was still running. This demonstrates that two separate scope restores completed successfully even though disk pressure remains relevant for the rest of the worker setup.

The reissued g1-m11 TypeScript report lacks an input digest or checker-start cut. The Cargo source verifier's exact updated digest was published about 24 seconds before that report. The replacement digests of the two test fixtures were not present in the bounded g1-m13 segment sample. Nearby local replica-health records reported store-call timeouts and an unhealthy mirror. This supports a publication or delivery delay as a possibility and does not establish a TypeScript regression in the current files. No forced sync was run.


### Second Linux inode stop exposes missing retry evidence

At 19:25 UTC Linux tools attempt 53 exited under its disk guard again. The terminal tools footer showed 12,226 free inodes and about 107 GB free. The local guard reported observing 12,310 against its 15,000 floor. After the preceding recovery the first live tool sample had 238,748 free inodes, a net observed drain of 226,522 by the terminal footer. Both fleet pack restores reported success before the stop.

The terminal timing classifies the attempt as interrupted and records no inode growth after supervisor adoption. The current inode estimate ignores interrupted rows and caps the ordinary measured tools estimate at the declared 150,000 inodes. That combination leaves this specific repeat stop unable to raise future admission. Work is in progress on retaining trustworthy same-volume attempt evidence and learning from the typed disk-guard result. Both existing guards and the worker-owned recovery remain in place. Native operation-progress also received a real grant growth from 1,579 MB to 2,301 MB for its active compiler unit.


### New edit-health fixes reached the shared journal

The g1-m13 journal now carries the exact live digests for the stale-reexec and fleet-collection typings at 19:29:35 UTC, just after the last g1-m11 checker result at 19:29:33 UTC. The Cargo source verifier's structural type fix was published earlier and its diagnostics have dropped from the fleet report. The bounded segment sample still did not contain the two snapshot fixture digests. Neither path matched a Git ignore rule in the read-only check, and the lane-in-use fixture is tracked. That leaves publication or checker input evidence outstanding for the snapshot fixtures despite passing local runtime tests.

The native inventory owner progressed through the bounded edit-health wait into source admission with its 1,536 MB reservation. Process WASI entered its 40th minute and native operation-progress its 30th minute of Cargo activity. The signed proof retry remains in the host queue.

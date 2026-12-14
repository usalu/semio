# Worker Interruptions and Release Recovery

All times are Pacific Standard Time. The chat turn timestamps come from the Codex thread record. Build output times come from native run and filesystem records. Boot times come from the macOS session database and the current kernel boot time.

| Time | Recorded event |
| --- | --- |
| Dec 10, 16:47 | macOS rebooted. |
| Dec 10, 17:09:18–17:09:21 | A chat turn failed at the service usage limit. |
| Dec 10, 17:33:52 | macOS wrote a Jetsam memory report with Bun as its largest process, 46 minutes after the reboot. |
| Dec 10, 18:18:53–18:18:54 | A second chat turn failed at the service usage limit. A continuation started at 18:22:02. |
| Dec 10, 21:39:21–21:48 | Play run `20261211T053921029Z-22590-6kupio` captured source `ca47ab9d3ad4`. Its last recorded graph progress was 98 owner checks, with 18 durable checkpoints. |
| Dec 11, 03:30:36 | macOS rebooted. At 03:30:53 its reset report recorded boot failure count 1 and boot faults `rst crash,crash0_in`. The Play run later reconciled to `abandoned` with reason `boot-changed`. |
| Dec 11, 19:21:02–19:21:36 | Codex disk-write diagnostic. macOS took no action. The chat continuation began at 19:21:11. |
| Dec 11, 19:21:36–19:25:06 | Play run `20261212T032136696Z-20380-nlc07y` promoted the launcher and task implementations and logged a memory-admission wait. It never recorded a source capture. |
| Dec 12, 06:06:48 | macOS rebooted again. The evening Play process was gone and its run later reconciled to `boot-changed`. The chat continued at 06:13:04. |
| Dec 12, 06:28:44 | launchd started Play run `20261212T142844346Z-19104-22lfcb`. The boot-scoped job receipt and attempt log were present independently of the chat. |

The persisted chat turns from Dec 10 evening and Dec 11 evening have no recorded completion timestamp. The last build output and next reboot bound those gaps. They do not determine the instant the chat or build stopped. The Codex resource reports say `disk writes` and `Action taken: none`. The examined diagnostic folders contained no matching Codex crash or kernel panic report. Software-update history contains no installation on Dec 10–12. The internal SSD reported SMART status `Verified`, which does not exclude other hardware faults. The reset report is evidence of a fault around startup, without identifying what triggered the reboot. [Apple unexpected restart guidance](https://support.apple.com/en-us/102382)

## Recovery in Service

The user launch agent `tech.semio.worker.play-release` starts the ordinary pinned, local, memory-admitted release with its own lifetime. The first launch through the system shell received macOS Documents access refusal before it could start the build. The active manifest uses the repository’s installed, previously consented launcher and compares it with its existing consent receipt. macOS privacy and power preferences were left intact. A process-scoped idle-sleep assertion ends with the runner.

The launcher uses `RunAtLoad` and does not continually restart failed commands. The portable runner holds an exclusive process lock and records the command identity, operating-system boot identity, per-attempt log and terminal exit atomically. After a later boot, the launch agent can safely retry an interrupted attempt at user login. The same boot and recorded terminal exits are fenced against duplicate execution. Validated graph and compiler caches remain available to the normal repo command. It does not claim that a running compiler process can survive a reboot, that the first source cut can always be reused, or that macOS itself cannot restart again.

Seven runner tests passed in `20261212T142747762Z-18281-r8c3vs`, including a real short-lived child, a concurrent lock rejection, and the synthetic boot-identity transition. The real Play process and durable receipt were verified through launchd. Re-running the installer in `20261212T143013579Z-19931-n0s7nm` kept the same launchd PID and one launch, confirming idempotence. No deliberate reboot was performed while the real release was active. [Runner and recovery contract](release-job-runner.md)

Startup Apple Diagnostics requires taking the machine out of the running build. The present evidence does not justify attributing the reboots to compiler or chat memory or disabling the worker’s resource protection. [Apple Diagnostics](https://support.apple.com/en-us/102550)

The active service also verified operator-controlled retry in production. It recorded exit 130 after the first intentionally interrupted release and exit 1 after the second failed startup. `arm-retry` archived both exact receipts without removing their logs, and launchd started the same command with new attempt IDs. Eleven focused tests passed for the runner including guarded retry, contention and boot interruption. The current service accepted the repaired implementation on its third supervised launch.

The third supervised launch verified the full dependency graph before encountering a worker environment defect. Its launchd PATH omitted the repository-managed Node shim. The corrected installer prepends that directory, and the exact platform probe returned `darwinarm64` under the new environment. The retry archived the failed receipt and re-registered the same launch agent. A separate installer invocation with its explicit reuse option found and preserved the already registered job.

## Sleep Assertion Ownership

The active release supervisor PID 47731 and native build PID 47735 were live when checked. macOS listed its PID-bound `caffeinate` assertion and a second independent `caffeinate` process. Both assertions remained active during the change. The release continued waiting for memory admission.

For subsequent launches, the Darwin adapter takes a named IOKit idle-sleep assertion and runs the portable supervisor within the same process, without an external helper. The assertion remains owned by the supervisor until its release command finishes. Actual macOS run `20261212T153339009Z-53247-asv28f` verified with `pmset` that the assertion belonged to the supervisor PID while the child ran and had disappeared after that supervisor exited. The inactive display retains its ordinary policy. This assertion covers idle sleep; macOS can still shut down, restart, or sleep for other reasons. [Apple power assertion documentation](https://developer.apple.com/documentation/iokit/kiopmassertiontypepreventuseridlesystemsleep)

The next real run passed the Node probe and completed six tasks. At 07:45 Pacific the host memory warden terminated the Python supervisor’s generic script tree after it attributed 4,600 MiB to the 4,096 MiB class. Native `run.json` independently recorded cancellation and the host did not reboot. The user’s separate `caffeinate` remained live. The revised registration uses sibling launchd services. The lightweight observer owns the durable retry receipt and in-process idle-sleep assertion. The build service replaces the approved launcher with the actual native repo process at the same PID and passes through normal build admission. A launchd smoke probe proved that its assigned PID and native repository run record were identical and that the ordinary Node probe succeeded. The real release then started in the separate service with that matching PID relationship and a live supervisor-owned assertion.

Run `20261212T160847901Z-74328-hdjabc` kept that IOKit assertion in supervisor PID 74323 while native repo PID 74328 ran directly under launchd. The compiler failed at step 25, after which both services terminated normally and preserved the native exit status in the retry receipt. The independent user `caffeinate` process PID 52096 still asserted idle-sleep prevention after the release stopped. For retries, use `launchctl kickstart` on the exact stopped supervisor service without `-k`. Cleanup may unload only the two exact stopped release services, leaving independent power assertions with their owners.

At 13:40 Pacific, `kern.boottime` still recorded 06:06:48. The independent `caffeinate` process had continuously held its idle-sleep assertion for over six hours across compiler failures and targeted release retries. macOS also showed the separate supervisor assertion in PID 78429 for native release PID 78438.

At 13:44 Pacific, macOS still reported the independent `caffeinate -dims` process (PID 52096) and the separate release supervisor assertion (PID 78429), and launchd still owned native build PID 78438. The release installer and retry procedure act only on their exact job labels. They never use process-name matching to stop a job or send a signal to the independent sleep guard.

A simulated boot change exposed that the previous log survived recovery but the prior receipt was replaced. The runner now archives the exact receipt bytes and syncs the archive before writing the new attempt. The regression reproduced the loss in `20261212T214612326Z-26317-rh655s`. The repaired runner passed all 15 tests in `20261212T214628390Z-26645-ocwf42`. The running build and power assertions remained in place while the change was tested.

The expanded test also rejected a conflicting archive without overwriting either receipt or starting a child. All 15 tests passed in `20261212T215225710Z-35790-hfx46u`. The live macOS test in `20261212T215232330Z-35910-8pkdem` showed that a short test job acquired and released only its own assertion. After the test, macOS still reported both the production assertion in PID 78429 and the same independent `caffeinate` assertion held by PID 52096 for over six hours.

The 14:42 Pacific compiler failure and retry exercised the two launchd services in production again. The failed command's diagnostic PID had already been matched to the exact native receipt before its cancellation. The supervisor recorded its exit and relinquished its own assertion. The next launch acquired a new assertion in PID 5323 for build PID 5332. At 15:10 Pacific the independent PID 52096 still reported more than seven hours of continuous idle-sleep protection.

The 15:24 Pacific launch exposed a receipt parser defect after an import refusal. The native run recorded exit 75, while launchd reported the annotated value `75: EX_TEMPFAIL`. The old observer expected digits alone and left its receipt in the running state. The regression reproduced this in `20261212T232733113Z-50953-ou4vc3`. The corrected parser retains the numeric exit and the existing signal handling. All 16 runner tests passed in `20261212T232743834Z-51021-2sylcc`, and the same parser read the exact stopped production launchd service as exit 75 in `20261212T232743845Z-51022-sa32eo`. macOS still reported the independent sleep assertion after both release processes had exited.

At 16:21 Pacific, native run `20261213T001322258Z-78666-4jxh48` and the supervisor receipt independently recorded exit 75 from a graph-load failure. Both release processes had exited. The same independent `caffeinate` PID 52096 still held its idle-sleep assertion after more than eight hours. The last boot remained 06:06:48 Pacific.

At 02:00 Pacific on December 13, the same independent `caffeinate -dims` process, PID 52096, had held its idle assertion for 18 hours and 28 minutes. It continued through the dependency image recovery and the graph failure while the production supervisor relinquished only its own assertion after that failed run. The new supervisor, PID 92877, held its own IOKit assertion for native release PID 92882. The boot identity was still the one recorded at 06:06:48 Pacific on December 12. This observed interval verifies independent power-assertion ownership and normal retry behavior.


At 07:32 Pacific on December 13, macOS reported the same independent `caffeinate -dims` process and idle assertion after 24 hours and 37 seconds. The boot time remained December 12 at 06:06:48. Release supervisor PID 5943 also held its own idle-sleep assertion for native command PID 5952. The observed retry, cache maintenance and process cleanup operations left the independent guard running.

# FEM Build Resources

The managed guest build reached source snapshot contention followed by capacity wait. Native recovery initially blocked on the package-cache lock. Two gumball test executables from the closed November 22 FEM ticket were still running more than 30 hours after their November 30 launches. They were processing the `gumball::` test filters in the private `C:/t/pcache` and `C:/t/bulk` lanes. An identity check established their exact executable paths, parent Cargo commands, launch times, and more than 84,000 CPU seconds per test. Both test processes were stopped. Their Cargo parents and Rustup launchers exited.

The build with the original Cargo home cleared the package lock and started compiling after that. It rebuilt enough of the same dependency chain that the isolated offline build remained ahead. The original-home build was stopped in favor of the isolated build.

After increasing parallelism, free space on the system drive reached 1.01 GB. The active component build was stopped, and 24 compiler `.rlib` artifacts totaling 4,208,812,178 bytes were moved from those inactive legacy lanes to `J:/t/codex-fem-camera/legacy-cache`. No source files were moved. The archive retains each file's path relative to the old lane's `debug/build` directory. The generated relocation receipt records the exact source and destination for each move. The isolated component build resumed with four jobs, using the existing completed units and the secondary drive for its compiler outputs, temporary files, and preview storage.

The locked prototype build produced `d82865dd…` and the diagnostic-free 2D recovery and region build `0e3c3c0d…` in the same J: lane. The managed descriptor target stopped before opening the emitter because C: was below its 12 GiB floor. The repository's existing native descriptor emitter described each linked component directly. The resulting semantic Pack and JSON were canonically verified before updating the authored descriptor pair.

A diagnostic-only attempt to disable LTO for the top crate reached `wasm-component-ld` and failed when the linker decoded a WIT component-type custom section. It produced no new component. The archive LocalQuery fix is building with the original locked prototype profile.

The current Windows topology check found one SATA hard disk under G: and J: and a separate NVMe under C:. During the warm Wasm renderer retry, the old exact coalesced link scratch under the retired J: directory was unused by live compiler processes. Removing its 2,080 verified compiler-artifact aliases freed 630,362,112 physical bytes and left 6,851,411,968 free. The earlier broad scan of retired libraries was interrupted before it removed any files. Current compiler outputs, source files and staged browser modules were preserved.

A second targeted pass removed 239 retired Rust incremental graph and query files under the two inactive native diagnostic lanes. The recorded file sizes totaled 6,572,595,564 bytes. J: held 8,633,704,448 free bytes when the pass ended while the active Wasm build had reached retained-tree compilation. The exact removed paths and sizes were logged under the ticket generated folder.

A read-only process snapshot found several concurrent owned `repo cache gc --area=graph-inference` children and resident build hosts; it does not identify which process caused the observed C: growth. The machine-state resolver accepts an absolute short `SEMIO_MACHINE_STATE_DIRECTORY` in place of checkout `.cache`; the checkout snapshot schema puts snapshots under its `s` directory. A fresh correctly issued process using an E: or G: machine-state directory can direct those owned stores there, but a pre-existing resident host may retain its own environment, so confirm the actual host's resolved paths before relying on an override. Ordinary `TEMP`, `TMP`, and `TMPDIR` apply only where a managed child does not replace them. No expensive scan, dry run, process stop or cache mutation was made in this audit.

## December 3 linker reserve

The old FEM bridge verification identifies J:/t/codex-native2db as a completed, released compiler lane. No active Cargo or rustc command referenced it. A package-scoped archive moved three actor input decoder libraries from that lane to G:/semio-offload/retired-native2db. Source and destination SHA-256 matched before each source copy was removed. The archived bytes totaled 3,776,118,502. J: had 4,741,206,016 available bytes when the operation finished. The active renderer target, FEM cache, and verified bridge executable were outside the move. The earlier C: archive pass moved 3,311,859,466 bytes of released compiler data to E:.

## WSL clean file cache and Windows admission

During native renderer admission, the two Linux probes were live and the host reported a 16,433,872,896-byte vmmemWSL working set. Linux showed 10,496,556 KiB in its file cache. A one-time clean-page reclaim lowered the Linux Cached counter to 1,747,528 KiB. Dirty pages and running Linux processes were left intact. A subsequent Windows sample put the WSL working set at 9,337,765,888 bytes.

During the same interval, the repository graph owner's reservation also contracted from 7,225 MB to 3,404 MB. The Windows native owner grew from its 512 MB planning reservation to 2,574 MB for one worker after 100 seconds of capacity wait, then entered build source admission. Both Linux sessions and both Wasm compiler sessions remained active. No capacity floor was changed. The host samples show that substantial reclaimable guest memory and conservative graph reservations can coexist. This single observation does not isolate how much each change contributed to granting the native job.

## Second December 3 capacity recovery

C: fell to 6.86 GiB free while the managed FEM descriptor was compiling and both browser component builds were active. The focused WFC recompile was waiting on the memory governor. The second clean WSL page-cache reclaim lowered Linux Cached from 11,917,252 to 2,334,828 KiB. Windows subsequently reported the WSL working set at 11.51 GiB, down from 17.04 GiB. Live processes stayed in place.

The original two closed cache lanes had no additional relocatable entries for the selected extensions. The closed 2D artifact lane still held roughly 16.4 GB of matching compiler output, and a scoped relocation into the existing E: archive is active. The current Windows pagefile allocation is 28,620 MiB, versus 18,432 MiB in the earlier disk audit, with current usage of 529 MiB. The larger allocation accounts for about 10 GiB of disk use relative to that baseline. The disk samples do not isolate this from concurrent compiler output. [Disk audit](disk-audit.md)

The scoped relocation exited zero after moving 14 compiler outputs, totaling 2,735,451,436 bytes, into the existing E: archive. C: reported 17,270,677,504 bytes available at its end and 23.42 GiB in a later sample. The relocation record accounts for its own bytes. Other disk use also changed during the interval.

## Dependency image wait at the managed FEM handoff

The live lease registry showed one waiter and one wait edge. The managed model process requested shared access to the dependency image at C:/semio/.cache/b/d. The tools setup worker held the same image exclusively for 332 seconds and also held the workspace dependency-binding namespace and native storage mapping. The wait edge pointed from the managed model to that worker. The registry reported zero cycles and no machine-admission waiter in this sample.

The tool setup worker was in the native artifact funding measurement phase. The named source phase surrounds a fresh directory allocation inventory when the artifact is directory-backed, with one progress message before and one after the inventory. In a separate ten-second Windows sample, the setup worker used 1,344 CPU ms, while the managed waiter used 47 CPU ms. The worker and managed owner were preserved. These readings identify live resource contention and the phase holding the lease, rather than a deadlock or an idle process.

A clean long-term improvement is to inventory immutable staged dependency generations before taking the shared workspace's exclusive binding lock, then validate the exact generation and accounting witness during promotion. If the measured allocation can still change, it must retain the existing exclusive scope. Progress based on measured entries and bytes would make this phase observable without competing builds repeatedly sampling the whole dependency store.

A later ten-second Windows sample observed the dependency-image owner complete 170,545 Win32 other I/O operations and 4,594 read operations, while using 2,594 ms of CPU. The model owner in the same interval used 62 ms of CPU. Other I/O includes filesystem operations beyond ordinary byte reads, so this is evidence of active work and is not an exact file count. The native renderer and scoped Hub run had also reached the same dependency-image wait. The recorded process sample is generated/fem-dependency-funding-process-sample.json.

## Windows queue age under grant updates

The warm renderer retry and ordinary native FEM retry both encountered concurrent grant-roster changes. In the warm renderer trace, the outer command restarted after exhausting the filesystem observation retries and its reported queue age fell from 1,040 seconds to 22 seconds. The native renderer retried the same capacity read and reached its third outer restart attempt. Both owners were still queued when observed. The renderer retry later saw the earlier 6,964 MB graph request admitted.

The capacity gate currently creates an arrival time for each invocation, reads the grants roster while holding the gate lock, and removes its waiter when a read error escapes. Restarting above that gate creates a new arrival time. A scoped repair is underway to preserve the same waiter and arrival across classified transient roster reads and to retain ordinary cancellation and lock ownership. No change to the memory reservation formula was justified by these samples.

The correction is in the host-capacity gate. Two focused tests and 21 assertions passed after failing before the change. The neutral fixture covers an exhausted six-attempt roster read, transient contention in the queue, a foreign path that must still fail, and cancellation that removes the original waiter and preserves its reason. SQLite independently derives the expected retry and admission decisions. The WGPU owner had already loaded the prior implementation. It later acquired the Cargo metadata reservation and is waiting for its separate compile reservation.

The dependency-image owner subsequently advanced from funding measurement to JavaScript source-provider traversal and reported 6,503 dependency edges with the exclusive lease still held. That counter is a traversal milestone and has no known total denominator. The later observation confirms the worker moved between stages while the build readers waited.
## 09:02 CET resource sample

The two-second Windows sample showed 100% utilization across 16 logical processors and 14.6 GiB of 64 GiB RAM available. Free disk space was 13.2 GiB on C, 335.3 GiB on G, and 4.1 GiB on J. An earlier 08:49 sample showed 12.1 GiB free on C near its 12 GiB floor. The managed model retry and native renderer remained independently owned. The warm diagnostic Cargo job held its own admission and was compiling.

## WSL clean page reclaim during managed compilation

The managed compiler warden held new units at 2,606 MB of host memory available. WSL had 7,322,740 KiB of clean cache, 264 KiB dirty and no writeback. A single kernel clean-page reclaim reduced WSL Cached to 169,824 KiB. Windows then reported 8,641 MiB available and WSL resident memory of 9,634 MiB, down from a prior 14,260 MiB. The managed owner resumed unit admission. No running work process was stopped, and the Linux graph suite remained live.

## Final FEM compile resource sample

A ten-second Windows process sample measured 6.969 CPU seconds on the managed final component compiler. The direct Cargo compiler used 6.828 CPU seconds and wrote 2,394,908 bytes. Both graph workers delaying renderer handoff also advanced, with 11.000 and 14.938 CPU seconds, and about 15.3 MB of combined reads. All four agent slots were active. The host reported 16 logical CPUs, 7.54 GiB available memory, and 15.54 GiB free on C:, 214.96 GiB on G:, and 4.10 GiB on J:. CPU activity establishes that these processes are still executing, while the logs and receipt checks remain the authority for successful compilation, handoff, and publication.

## Direct compiler charge recovery and fleet readiness

The direct Cargo holder reported a wait from 4,086 MB to 4,086 MB. The capacity ledger simultaneously showed a live grant and an in-place 4,086 MB request under the same holder. The grant had 3,106 MB resident. The current elastic accounting permits that pattern when restoring the charge of a running reservation under pressure. The repeated nominal amount alone does not establish a duplicate or deadlocked build. The host reported 8,933 MB available with a 4,096 MB floor, and negative admissible headroom after existing reservations. WSL had under 1 GiB of file cache at this check. The authenticated worker status listed zero ready workers, 14 provisioning, one silent, and one without a record. The direct Cargo run and glTF source capture were still live.

## Direct compiler resumed and linker disk reserve

The direct compiler restored its retained memory charge after 191 seconds and reached the Hub 3D Viewer application. A new locked Generation3D source snapshot and ongoing compilation brought C: below 12 GiB. The old repo-4 snapshot had a directory lock from a departed owner, so the repository lease primitive replaced that stale generation. Its exact physical path, old receipt, use time, and link to the live ticket directory were checked before the link was detached and scoped retirement began. An interim measurement reached 12.90 GiB free with both FEM builds still live. The active repo-2 lane belongs to Generation3D.

The scoped retirement exited successfully. C: free space rose from 12,660,551,680 to 16,540,045,312 bytes across the operation, an observed increase of 3,879,493,632 bytes with the builds still active. A separate later measurement reported 15.40 GiB free. The checkout ticket directory, main snapshot, and current Generation3D lane were preserved.

A later locked offload reused the retired rs3 lane and verified another eight libraries totaling 1,201,461,564 bytes before removing their originals. It exited zero at 15,099,265,024 bytes free on C:. The exact current component and its staging products were kept.

## Windows capacity ledger temporary files

An independent 32-sample Node 24 probe reproduced one EBUSY with both directory enumeration APIs. The concurrent Bun 1.4 probe passed all 32 reads of each API. The roster held about 913 entries with only 14 grant JSON rows. A separate inventory found 583 upgrade files, 137 phase files, 28 attachment files and 114 temporary files. Among 754 non-row sidecar entries, 692 were older than a day. This evidence establishes transient contention and accumulation, without attributing individual read failures to a specific writer.

A new neutral fixture reproduced an atomic ledger update failing to rename over a directory and leaving a PID-scoped temporary file. The writer now removes its temporary on a failed publication and preserves the original filesystem error. SQLite independently checked success versus rollback. Two existing fixtures also needed deterministic setup. The translated warning fixture now uses independent rosters because the production warning is deduplicated per roster and row. The heartbeat fixture disables real memory observations so it can assert unchanged row contents. The complete file passed four tests and 54 assertions on Windows and native WSL Linux, with read-only source witnesses and Linux-native scratch. Existing live owners may still be running earlier code.

A further rs3 offload completed under the same verified locks, preserving 24 libraries and recovering 1,706,598,700 bytes. Its final C: free-space reading was 15,044,063,232 bytes. The Generation3D native compiler and FEM browser iteration were active through this operation.

After C: fell to 10,873,106,432 available bytes, another locked retirement of the exact old rs3 lane verified and offloaded 173 Rust libraries totaling 4,243,776,446 bytes. The command exited zero and measured 15,033,712,640 bytes available on C:. The retained output and active application builders kept their existing owners.

## Compiler disk floor during the managed rebuild

The managed build reported a 14.4 GiB soft reserve and continued below it after the collector found its two active units leased. The existing locked offload was restarted for the retired `C:/t/rs3` lane with a 16 GiB target. It continues to copy, hash, and record old single-link libraries before removing the exact originals under the three Cargo locks. Concurrent builds are still adding bytes. The latest observed C: reading was 12,259,397,632 bytes and the archive was making forward progress. The grouped native codec run was dispatched with session 41299 and has yet to emit test results.

## Retired rs3 archive finished

The scoped offload finished with exit zero and archived 1,199 files totaling 1,754,505,566 bytes under the existing verified Cargo locks. It measured 13,610,020,864 bytes free on C: at completion, below the 16 GiB target because the eligible files were exhausted while other builds continued writing. Active compiler units remained under their original leases.

## Retired 3db compiler lane

The exact retired `C:/t/3db/debug/build` had 828 Rust library paths at inspection. Process inventory showed no compiler, launcher, or browser referencing the lane. The first attempt failed before copying because two of the three expected Cargo lock files were absent. The retry checked the physical source identity, used the repository's persistent lock preparation for the missing files, acquired all three locks, and began verified archival to E:. At the checkpoint, SHA-256 receipts were advancing and C: had 13,592,432,640 available bytes. The archival owner is session 1655. The managed FEM build continued on its existing owner below the soft reserve.

## Retired 3db archive finished

The locked 3db offload exited zero after verifying and archiving all 828 eligible files, totaling 2,950,474,320 bytes. It measured 16,202,579,968 bytes available on C: at completion. The managed FEM Cargo owner progressed through planning capture into foreign-source admission under its existing build.

The native WGPU owner has a 4,394 MB grant. Its active nested process tree shows two scoped repository cache collections, for graph inference and for the implementation and source snapshots. A process sample confirmed CPU activity. Cargo has yet to dispatch. The managed browser iteration and compiler workers still report full local CPU utilization. A full fleet status read reached a 15-second deadline, so neither an idle remote builder nor a remote dispatch was verified. The local work continued.

## Windows scheduler holder replacement and process lookup

The registered native replay test reached capacity admission and then failed while atomically replacing the Windows scheduler holder record with EPERM. A Rust helper held the destination with Windows read sharing and without delete sharing, reproducing the exact error in the actual scheduler module. The queue now retries transient Windows sharing failures briefly and removes its temporary record if publication fails. The original holder remains readable on permanent denial. The native Windows probe passed replacement and removal after a sharing delay and verified preservation and cleanup under sustained denial. The scheduler pause suite passed 17 cases, with two platform-specific cases skipped.

The first 16-client soak timed out at 120 seconds. Scheduler scans still invoked PowerShell for process-start tokens, so the Windows path now queries the existing native process binding for exact creation FILETIME ticks and uses the existing shell path if the native read is inconclusive. The live token matched PowerShell exactly, with one observed lookup taking 3.90 ms through the native binding versus about 906 ms for the shell comparison. All eight native process conformance tests passed with 1,002 assertions, including the independent Python FILETIME oracle. The rerun brought all 16 clients through execution and reached the fairness assertion after 86.8 seconds. Its finish-time ratio was 1.69 against a 1.50 requirement, so fairness and the later drain assertions remain unverified.

The registered native replay retry passed the earlier holder-publication failure point and entered the repository build route. FEM source compilation, managed browser publication and receipt-bound browser replays are still active.

The retired nrpb archive owner has removed one old 2,885,644,288-byte PDB after copying and verifying identical SHA-256 values under the three Cargo locks. A second check confirmed the original is absent and the archived length matches the receipt. G: reported 24,564,310,016 bytes free. The same owner remains active toward its 25 GiB target.

The retired nrpb archive exited zero after copying and verifying two PDBs totaling 5,651,439,616 bytes. A separate inventory confirmed both originals are gone and the archived files have the recorded sizes. G: reported 27,330,105,344 bytes free. The removed originals were selected from the retired lane only.

A later Win32 inventory again found no process referencing the exact retired nrpb scratch lane. G: reported 26,401,185,792 bytes available. The archive helper was resumed under its existing three Cargo locks in session 72882, using the three prior receipts as the baseline. This run must issue a new verified receipt before counting any reclaimed bytes.

The second retired nrpb archive run was retired after its I/O counters remained fixed, no file was created at the archive destination, and the three prior receipts still matched. It reclaimed no additional bytes. At that observation C: was physically separate from E:, G: and J:, which share disk 0. A host-wide disk sample showed eight queued operations and about 12.45 MB/s reads on disk 0. This supports keeping lower-priority recovery I/O out of that lane while native linking is underway, without attributing the queue to any named process.

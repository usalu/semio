# Bounded Disk Audit

2026-12-02: C: had 4,379,410,432 bytes free; J: had 151,444,357,120 bytes free. The bounded 2026 ticket search found one verified closed-ticket generated output candidate: `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/🗑️generated`, 143,263,748 logical bytes; its `🎫️ticket.json` says `status: closed`. No deletion was performed.

The larger `🌙️11/☀️25/GET-FEM-3D-WORKING-END-TO-END-ON-EVERY-FEATURE/🗑️generated` measures 1,357,172,814 bytes but its ticket is open; `🌙️07/☀️19/HEADLESS-MEDIA-CONTRACT-AND-STUDIO-RUNNER-FOUNDATIONS/🗑️generated` measures 4,152,677 bytes and is also open. Neither is classified disposable. The active ticket's generated Bazel conformance directory measures 191,519,473 bytes and its Nx directory 55,723,111 bytes; these remain active-ticket material. Fleet status showed five active runs including three cargo jobs. Shared caches and native builds were not classified stale. Other inspected root scratch directories `fl`, `native`, `output`, `undefined`, and `units` total under 9 MB. This limited audit does not explain the recent approximately 7 GiB decline and does not establish ownership of uninspected storage.

## Growth follow-up

At the subsequent sample C: had 3,647,623,168 bytes free and J: 148,327,936,000. Windows reported pagefile allocation 18,432 MiB, current use 2,950 MiB and peak 14,410 MiB; `C:\pagefile.sys` was 19,327,352,832 bytes with a December 1 timestamp. This snapshot does not establish pagefile growth as the cause. At least two cargo processes and several rustc processes were active; the largest rustc private allocation was about 1,540 MiB. Build-owned output is not classified stale.

A top-level OS Temp listing found 30 `bazel-jni.*` directories created around 01:16–01:41; their immediate files individually total under 1 MB per directory. The latest `.tmp*` directories similarly had no immediate files totaling over 1 MB. This shallow check does not exclude deeper files, and none was classified disposable without ownership evidence. Largest individual top-level Temp files have unknown ownership and are not candidates. No safe additional large file or definitive growth source was identified, and nothing was deleted.
## 3 December recovery

C: reached 5,075,255,296 bytes free. The earlier retired 2D FEM lane under `C:/t/2dcb/debug/build` contained 12,641,968,066 bytes in 1,011 Rust libraries. The targeted archive checked for active compiler consumers of the retired lanes, resolved each source and destination, and moved only selected regular `.rlib` files to the existing archive on E:. Each source remained in place until the copy matched its SHA-256 and length. No current build or ticket-generated directory was removed.

The archive exited successfully after 36 files and 4,151,822,304 bytes. The command measured 15,334,404,096 bytes free at exit. A separate later sample measured 17,712,529,408 bytes free and confirmed all 36 archive destinations, destination sizes, scoped paths and missing originals. The archive accounts for its recorded bytes. Other disk use also changed between measurements.

The clean skill's repository-wide cleaner can remove large generated files and build directories. This recovery instead used the exact retired archive because active artifacts, shared caches and open ticket output are still needed.

## 3 December 2026 at 12:27 CET

C: fell to 8.13 GiB while the current build and browser verification owned their working artifacts. The follow-up archive verifies the exact retired `C:/t/2dcb/debug/build` subtree against active compiler command lines, copies only regular `.rlib` files, compares SHA-256 and length, and deletes the verified original after rechecking it. The receipt contained 47 files totaling 2,879,105,790 bytes at the preceding sample. A separate 12:26 sample measured 10,531,831,808 bytes available on C:. The archive is active with a 14 GiB target.

At 12:33 the follow-up archive had verified 139 copies totaling 5,697,978,910 bytes. C: had 11,027,443,712 bytes free. The earlier 12:31 sample was higher at 12,282,298,368 bytes, so active growth continues. Physical performance counters show E:, G:, and J: share one disk. It had a queue length of 7 and approximately 1.2 MB/s reads in that snapshot.

## 12:45 CET disk pressure

The follow-up 2D archive exited after verifying 975 libraries totaling 8,490,145,762 bytes. The next independent C: sample was 4,093,616,128 bytes free. The first and follow-up archive receipts together cover the original 1,011 retired Rust libraries. Process inspection identified other old build trees at `C:/t/3db/debug/build` and `C:/t/rs3/debug/build`. Their newest observed libraries preceded 2 December, and no active compiler or editor command named either exact tree. A new archive checks the exact physical directory, timestamp, current consumers, file length and SHA-256 for each, then preserves verified copies on E:. Its first receipt covers 390,266,090 bytes. Current builds and browser stages remain in place.

The second targeted archive completed successfully. It verified 53 libraries totaling 5,157,581,102 bytes under the retired 3D build lane. The command reached its C: target before moving any libraries from `rs3`. A separate sample measured 18,268,114,944 bytes free on C: afterward.

## Retired rs3 lane recovery

On 2026-12-03, the exact `C:/t/rs3` lane had no matching live compiler, linker, Bun, Node, or editor command in the Windows process inventory. Its three existing Cargo profile lock files were exclusively held with the repository-issued physical lock interface for the entire relocation. That interface uses the Windows whole-file `LockFileEx` range used by Cargo. The exact source and archive directories were checked for real, non-link identity. Six `.rlib` files older than 2026-12-02, totaling 1,188,282,254 bytes, were copied to `E:/t/codex-fem-retired-authority-scratch/rs3`, hash-verified, and removed from the retired lane while the lock remained valid. The operation stopped above the 14 GiB floor, with 15,397,253,120 bytes free on C:. The executable procedure is `rs3-locked-offload.ts`; its per-file receipts are in `🗑️generated/rs3-locked-offload.jsonl`. The current native producer was not touched.

## Retired redo-o2 compiler outputs

The exact C:/t/redo-o2 Windows Cargo tree had no matching live compiler or editor during the admission check. The archive run verified all three Cargo-profile file locks and moved only pre-December 2 .rlib, .rmeta, .pdb and .lib files. At this checkpoint 47 files totaling 4674954296 bytes were verified on E: before source deletion. The host still had 13.07 GiB free on C: and 154.44 GiB free on E:. Active builds continue to consume C: space.

The redo-o2 archive finished successfully with 54 verified files totaling 5,006,005,486 bytes. Its completion sample had 17,957,543,936 bytes free on C:. The next independent sample had 17743728640 bytes free.

## December 4 scratch recovery

At 2026-12-04T10:20:39.877Z, the G: scratch partition retained only 212,992 available bytes. The local FEM archive/compiler failed with Windows error 112 while writing the 2D editor and both viewer apps. The separate reactor test build failed while creating a dependency archive. Neither reached execution or published a replacement. E: had more than 145 GiB available for a scoped archive.

The observed retired G:/t/nrpb debug tree held 1,606 uniquely linked Rust libraries totaling 49,133,488,886 logical bytes, last modified November 23. G:/t/fwl completed its earlier World3D validation, and no active matching compiler was found in the process check. The archive uses the three exclusive physical Cargo profile locks, refuses links, archives individual old files to E:, rechecks exact paths and source identity, and verifies SHA-256 and length before removing the source. It preserves current work in G:/t/cwfg and G:/t/actor-wire and stops when G: has 25 GiB free or the destination reserve is reached. The recovery launch starts the warm FEM component once at least 20 GiB is free. The companion browser watcher requires a fresh timestamp, a new hash and a successful Cargo exit in its exact recovery run. No recovered-bytes claim is made until there is an archive receipt.

Recovery reached 25 GiB free and the warm FEM Cargo resumed with three jobs after capacity admission. A separate receipt check confirmed 162 reproducible November 22 nrb Rust libraries removed, totaling 22,323,948,280 bytes. The exact retired scratch path had no active matching process and the three Cargo profile locks were held during removal. At that checkpoint, 37 fwl files totaling 4,597,745,212 bytes were archived with verified digests. The check confirmed all original paths were absent and every archive output had the recorded size. The browser watcher uses 6248 for 2D and 6249 for 3D and now covers the staged descriptor, armed palette, 2D solve recovery, and 3D geometry and entity edits. It is still waiting for the new component.

During the next concurrent FEM and reactor builds, G: declined toward 21 GiB. Three generated November 22 nrpb Rust libraries totaling 3,994,150,370 bytes were removed from the verified retired lane under the same three exclusive Cargo profile locks. All three source paths were verified absent. The operation exited zero at 27,227,717,632 bytes free. The earlier separately archived nrpb library remains in its verified E: archive, and current FEM and reactor build directories were preserved.

The next guarded nrpb pass removed another 25 reproducible libraries totaling 10,594,202,460 bytes and exited successfully at 34,577,833,984 bytes free. An independent check confirmed that all 28 recorded paths from the two passes were scoped to the retired build lane and absent. Together they reclaimed 14,588,352,830 bytes. This kept the active FEM and reactor lanes intact and restored headroom for the queued WFC build.

The third locked pass scoped to the retired nrpb build lane recovered another 10,757,238,568 bytes from 75 old single-link Rust libraries. Process inventory showed no owner for that lane before admission, and the cleanup finished at 34,361,618,432 bytes available. An independent check confirmed that all 103 receipt paths were absent and matched the exact retired root and library policy. The three passes reclaimed 25,345,591,398 bytes.

The fourth locked pass recovered 9,063,592,520 bytes from 131 verified old Rust libraries in the retired nrpb build lane. It exited successfully at 34,381,053,952 bytes free. The independent receipt check confirmed all 234 recorded library paths from the four passes were within the retired lane and absent, totaling 34,409,183,918 bytes reclaimed.

The first guarded C: archive checkpoint confirmed 1 retired replace profile compiler outputs totaling 222118656 bytes archived to E:. The originals were absent, archive lengths matched, and free space sampled at 16580710400 bytes. The operation has an active handle and will stop at 16 GiB free or when its eligible files run out. The preflight found no process referencing the retired build path, and the archive only transfers old files under the three exclusive Cargo locks. The repository retired-area dry run listed 16 KiB for removal.

The C: transfer exited successfully after archiving two retired compiler files totaling 443,528,642 bytes. The independent recheck confirmed both originals were absent and both archive files matched the recorded size and SHA-256. C: had 17,619,546,112 bytes free at exit.

The next G: recovery passed the physical retired-lane and owner checks, took the three Cargo profile locks, and removed 1,371 reproducible old Rust libraries totaling 8,085,789,914 bytes. The cleanup exited at 26,916,052,992 available bytes. The independent recheck verified all newly recorded originals were absent and scoped to the retired path. The active WFC and actor lanes were excluded.

C: briefly sampled 4,479,905,792 bytes available. The independently checked retired C:/t/reb/debug/build directory had no matching process owner and no reparse point. The guarded removal took the three Cargo profile locks and removed 957 reproducible old Rust libraries totaling 5,121,012,294 bytes. Verification confirmed each source path was absent and within that directory. The operation exited at 11,083,145,216 bytes available. The separate replace archive remained active.

The concurrent C: archive reached its free-space target and exited successfully. It moved 44 additional retired compiler outputs totaling 3,960,075,800 bytes to E: with SHA-256 verification before each removal. An independent pass verified all recorded source paths, missing originals and matching archive lengths. C: had 17,194,020,864 bytes available at exit.

A later G: pass started after checking the retired fwl build path for matching processes and reparse points. At the first independent checkpoint, 13 newly archived retired compiler outputs totaling 769376406 bytes had matching archive lengths and absent originals. The transfer remained active and G: sampled 20835442688 bytes free. Active Actor and WFC build roots remain outside its scope.

When C: fell below 10,000,000,000 available bytes during concurrent verification, the retired bulkchk lane had no matching process owner and no reparse point. The guarded cleanup took the three Cargo profile locks and removed 560 old reproducible Rust libraries totaling 3,249,095,910 bytes. The independent recheck verified every source path was absent and inside the retired scope. The cleanup reported 12,861,071,360 bytes available.

The guarded fwl archive completed successfully after 1,611 additional retired compiler files totaling 6,272,892,324 bytes. Every copy was hash checked before source removal. The independent recheck verified all original paths were absent and all archive sizes matched. The transfer ended with 25,194,270,720 bytes available on G:.

The current Windows C: sample was 8,972,222,464 available bytes. A bounded read-only audit found 5,066,936,178 old single-link compiler-output bytes under the previously retired C:/t/replace/debug/build and 4,504,536,437 under C:/t/redo-o2/debug/build. The replace lane first cleared a fresh process inventory, then its established exclusive Cargo-lock SHA-verified archive started under session 77350. The live receipts record verified E: copies and the subsequent removal of their C: originals. The process remains active, with no second archive started. Active preview, actor, WFC, and FEM outputs are outside its scope.

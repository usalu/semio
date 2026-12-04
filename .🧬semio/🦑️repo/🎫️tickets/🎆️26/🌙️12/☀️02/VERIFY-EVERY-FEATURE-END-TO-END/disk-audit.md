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

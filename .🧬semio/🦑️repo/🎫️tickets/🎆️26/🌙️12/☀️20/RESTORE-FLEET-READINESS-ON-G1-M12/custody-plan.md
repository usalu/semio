# Local custody capture

The local replica must remain isolated while preservation and reconciliation are assessed. The merging skill permits no Git merge on a fleet worker. Do not seed, join, toggle synchronization, rebaseline, acknowledge conflicts, or restore a saved version over live files based on this capture.

custody.py is a macOS APFS clonefile-based, local-only capture. It records source paths, metadata, ACL text, extended attributes, symlink targets and hardlink inode relationships in a JSONL manifest. Each cloned file receives a short flat identifier. Source and clone SHA-256 are compared and observed files and directories are rechecked. Errors and unclassified filesystem boundaries are recorded; a reported race retains the clone identifier. Capture has a 5 GiB free-space floor and never falls back to copying file contents. The destination itself is excluded and other mounted devices are reported as unclassified, not silently classified as caches. Symlink targets outside the worktree are not traversed.

This procedure is not a filesystem snapshot, cannot rule out changes that occur between checks, and stores the capture on the same APFS volume rather than an independent device. Other filesystem-specific metadata may not be represented. A complete marker records only checks performed, not global consistency, semantic reconciliation or durable independent custody. Preserve prior recovery archives and replica state regardless of this run result.

The APFS synthetic fixture verified file cloning, hard links, symlinks, output exclusion and incomplete status on an injected race. repo tools exec --light git -- check-ignore confirmed the generated output location is ignored. The capture was submitted as run 20261227T021949268Z-1544-s79ra5, session 30778, under the maintenance operation. Its outer 512 MB launcher is waiting for admission; a status check reported 12.17 GiB free, below the 13.5 GiB hard watermark. The earlier unstarted 2048 MB and 256 MB requests were cancelled. A disk-backed SQLite index bounds memory use. It has not yet been assessed as complete.

## Bounded Git and replica-state capture

The separate custody-fast.py run 20261227T022217287Z-5672-oynnyf made 626 APFS file clones from 2,069 observed entries in the ignored custody-git-20261227 directory. Its manifest records the Git index, seven observed pack files, selected checkpoint and WAL files, and the retained lost tree. The run is marked incomplete because the fsmonitor IPC socket was recorded but cannot be cloned. No file races or missing source files were recorded. It did not clone the full worktree or all replica state, and did not calculate content hashes. The output is on the same APFS volume and is not an independent backup.

The bounded clone and verifier passed a synthetic fixture. A separate clone/source SHA-256 verification was submitted through the 256 MB capacity gate as run 20261227T022311044Z-9333-7vnynk, session 18577; it completed successfully, verifying all 626 regular-file clone hashes against unchanged source identity, size, mtime and ctime. The socket remains uncloneable; the result does not establish an atomic snapshot.

An APFS local Time Machine snapshot was observed by the coordinator. It is purgeable and is not an independently durable backup.

The full capture was admitted under maintenance and remained in progress at 99,000 files with zero errors on the last progress report. Its status is not a completion verdict.

## Protected relocation and source-only retry

The repository build-output collector preview would delete the numeric clone files, so the verified Git capture and interrupted broad capture were atomically renamed on the same volume into /Users/ueli/.local/share/semio/replica-recovery/g1-m12-20261227-git and /Users/ueli/.local/share/semio/replica-recovery/g1-m12-20261227-partial. Both destinations were checked absent and same-device before the move; the destination directory was fsynced. The broad run was interrupted at 145,000 captured files, exit 130, before completion; its partial files are retained without a completion verdict.

A source-only capture to the protected directory was submitted as run 20261227T022632384Z-24118-55nqup, session 84796. It excludes .git because of the separate verified capture, and .cache/b/p/m because this separate device identifies itself as repository:products-store. Other preexisting preservation archives remain included. The source-only fixture passed. The new capture was initially waiting for admission; do not infer completion.

The protected source-only retry was interrupted at 138,000 files, exit 130: it was still scanning cache closure files while free space approached the floor, before the traversal reached the source tree. Its partial output remains at g1-m12-20261227-source. Root traversal now scans source paths and preservation inputs before .cache; the ordering is covered by a fixture. The source-first run 20261227T023139013Z-39533-3rg5iy was submitted as session 60300 and was initially waiting for memory. All interrupted captures must be retained.

## Visible working changes

The first bounded status enumeration refused more than 10,000 rows before creating output. The coordinator authorized a 25,000-row cap. Run 20261227T023927568Z-3027-8jo6n9 then recorded 14,933 read-only Git status entries and cloned 12,891 regular files to the protected `g1-m12-20261227-visible` directory, with zero reported clone or metadata races. Ignored files are outside this scope and the capture is not atomic or independently durable. A bounded verification checked the first 50 eligible tracked files, 171,434 source bytes, against the clones with matching SHA-256 and source metadata. Full 12,891-file verification was submitted as session 95219 and was initially queued for memory; the sample is not a full verification.

The full visible verification subsequently checked all 12,891 files: 12,849 matched source digest and captured source metadata, while 42 clone digests differed from the later source. All 42 current source files had changed metadata since the original clone; the per-path metadata fields are in `custody-visible-differences.md`. Their current variants were separately cloned and SHA-256 checked as 42 files totaling 20,371,672 bytes in protected `g1-m12-20261227-current-42`; the old clones remain intact. These observations do not establish which work should win or prove a global snapshot.

## Source-first terminal result and supplement

The source-first run ended incomplete after cloning and source/clone hashing 664,302 file entries, with 274 final-recheck errors and two documented exclusions. Its manifest SHA-256 was `5832a7ff96d6c8df3c64a14b2117aacfa54c0ce14e05e94f83553da81aa77b0b`. The recheck errors include changing cache material, directories, ticket inputs and source files. The full list is in `custody-visible-comparison.md`; a recheck error means the source changed after it was captured, not that the earlier clone is current.

The comparison found every one of 10,453 distinct visible regular-file paths in the source-first manifest. Of these, 10,421 visible-clone hashes matched and 32 differed. The visible capture contained 12,891 file rows because 2,438 paths occurred twice in Git status. These comparisons span different times and do not establish a consistent global snapshot.

For source recheck exceptions outside cache and generated-log paths, 16 extant regular files were separately cloned and SHA-256 checked, totaling 4,226,453 bytes, with zero reported capture errors. They are in protected `g1-m12-20261227-supplement`; seven other selected exceptions were non-regular directories. Selection and skipped records were moved into that directory. Its inherited `captured.json` scope text incorrectly says visible verification differences; the manifest and retained selection record show the actual non-cache recheck-exception scope. Existing earlier versions remain intact. No capture is on an independent device, so the sole-copy and concurrent-write risks remain.

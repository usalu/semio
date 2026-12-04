# Native Source Snapshot Enumeration

The ordinary source snapshot capture requests exact physical file observations from the selected Rust repository executable. TypeScript still resolves Cargo workspace roots and holds the snapshot lane. Rust uses the same authored source roster, effective roots, direct Rust-root member exclusions, and top-level file rule. It sends paths and raw decimal size, nanosecond mtime and inode values, plus symlink targets, in a bounded record stream. The caller accepts the scan only after it verifies the terminal row count and receives a successful exit. The existing per-file copy retries, content hashing, journal handling and repeated complete listing remain in charge of snapshot consistency.

At most four native readers visit independent subtrees. APFS supplies size, mtime and file identity in one bulk directory operation. Other filesystems can use the portable directory and metadata reader. Windows uses a handle opened without following reparse points for file identity and samples the actual Bun stat representation before accepting the result. The pre-admission door forwards cancellation to the scanner and retires its capture instead of running the pending command on the live tree. The synchronous post-exit verdict still uses the established TypeScript scan.

## Verification

- The shared fixture uses Ajv, the existing TypeScript enumerator, and Python's independent lstat oracle. It covers Cargo-expanded scope, nested exclusions, a heavy Rust member, top-level policy, Unicode and newline paths, dangling and directory links, nanosecond time and exact identity. The capture fixture exercises a file edit during cloning, incremental warm consistency and cancellation after receiving a native observation. The final targeted tests passed 26 assertions. The broader snapshot and closure suites passed 30 tests with 182 assertions before those two extra assertions were added.
- Three read-only pairs on the live macOS checkout found 180,171 source files each. TypeScript took 16.97, 12.55 and 14.13 seconds. The complete native listing and consumer took 4.67, 3.71 and 5.11 seconds, for a 4.67-second median against 14.13 seconds. Two pairs matched every fingerprint. Four files changed between the two observations in the last pair while the roster count held. Each native scan used 150,307 APFS bulk directory reads. [Timing harness](verify-snapshot-inventory.ts)
- The native public repo typecheck ran on the existing warm snapshot lane with a full verification. It captured 180,176 files in 14.20 seconds with 51 incremental copies, no removals and two rounds. The native enumeration phases took 4.02 and 4.44 seconds. Total time was 17.24 seconds and the compiler reported zero diagnostics, with all eight used files unchanged. The earlier tracked run took 20.50 seconds across a different live cut and used the optimized frontend. [Prior tracked check](native-typecheck.md)

The public scoped TypeScript diagnostic run passed all three snapshot source files with zero errors and zero diagnostics.

The integrated CLI passed cross-target cargo check for x86_64-pc-windows-gnu. The public process and exact physical metadata comparison ran on macOS. No Windows or Linux kernel run of this new scanner was performed.


## Completion verdicts and lane ownership

The public command completion path now reuses the native inventory when judging the whole checkout. Commands recording a set of used files retain the cheaper hash comparison for those paths. Digest-mode commands retain the admitted fingerprint map directly, avoiding a second read and two additional maps of the full manifest. The ordinary front door awaits the native verdict and releases the lane. Forced process exits have the synchronous verdict available. A lane request which exhausts all pool slots and finds its process-named fallback also held now reports the collision before reading or writing that lane.

The four snapshot suites and public-door suite passed 68 tests and 840 assertions, including exact path changes, cancellation, the independent Python inventory oracle, lane collisions, release at command completion and one ledger receipt per command. A single measured pair on the changing macOS checkout judged 180,281 admitted entries in 14.40 seconds through the synchronous path and 6.01 seconds through the new native path. Both found the intentionally omitted root file. Additional edits appeared between measurements, so the pair is a timing comparison. [Whole-checkout timing harness](verify-whole-verdict.ts)


## Snapshot lane donors

New lanes rank donor manifests by filesystem modification time, acquire each candidate's real lease, and only then read a closed manifest. A valid donor ends the search. Earlier code loaded every donor before taking any lease, so a writer could replace the manifest between its read and the clone. The new neutral fixture uses SQLite for independent donor selection and checks physical lease ownership at every parse. It verifies newer open and held candidates, an older candidate which is never read, and lease release. Three focused tests passed with 17 assertions.

## Sealed snapshot digest

The managed macOS release hashes the complete closed manifest in Rust. On the 180,386-file comparison the median was 95.3 ms against 600.7 ms for the host projection. A fresh installed typecheck observed 180,408 files and completed without diagnostics. [Digest and recorded-source evidence](native-recorded-source-verdict.md)

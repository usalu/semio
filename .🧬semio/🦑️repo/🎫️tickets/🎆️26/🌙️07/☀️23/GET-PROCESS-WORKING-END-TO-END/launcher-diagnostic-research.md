# Native Launcher Diagnostic

`report_workspace_failure` previously discarded the original workspace I/O error when language resolution failed. The fallback now reports the original reason followed by the language diagnostic, without selecting a locale. A Rust regression covers both messages; an independent Python source-level proof verified routing, message order, and preserved exit codes. A Rust compilation attempt was cancelled while waiting for shared capacity.

The same bilingual error also arises from other launcher routes. The captured snapshot `repo-72000` contains the protocol at the registry-declared path, and its required fields satisfy the current validator; the emitted error alone does not identify the failing route.

## Snapshot Lane Reproduction and Repair

The failing centered-mesh v3 receipt binds digest `99e385b0a8ef` to `/Users/ueli/.l/3f08/s/repo-7`. Its manifest claims 79 files under `🧰️framework/🔨️modules/⚙️runtime/`, but the physical directory is absent. A read-only native `repo --version` with both workspace variables pointing there reproduces the exact bilingual error. The held `repo-72000` snapshot and its native version check succeed. The time and cause of the lane deletion remain unknown.

Incremental refresh trusted the lane generation and did not verify presence of manifest entries. The refresh now checks the full expected physical roster, restores missing entries from the persistent base, invalidates the lane pin before repairs, and refuses to seal if a source is missing. It does not rehash existing files. The focused advance suite passed 28 tests, including missing-file/subtree repair and incomplete-base refusal; the missing-file regression failed before the change. A read-only Bun benchmark on a held 177,378-file lane took 12.75 seconds for 117,294 directory listings. Existing native delta compares source inode fingerprints, which differ for the lane clone; a presence-only native protocol would need additional work.

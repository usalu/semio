# Retained-command compiler diagnostic

The batch run 20261229T145522980Z-27234-pdopo3 states source snapshot 0f596a178327, and the cross-epoch and mounted-store failures show semio-plugin-retained-command (lib) with two E0433 errors. The test runner retained the bounded tail after those two diagnostic bodies: the actual unresolved paths and line numbers are absent, so their cause cannot be inferred safely from that log. The 0f596 checkout snapshot and its finished Cargo lane were not present at the checked local owner roots.

A literal mounted-path scan found ten retained-command source files; all ten and its Cargo.toml matched current live bytes to release cut 1bbea6a11038. No obvious undeclared semio_* crate reference was found in that mounted production set. This does not prove that dependencies on 1bbe match the failed 0f596 closure or that all macro/implicit sources were enumerated. Claim lookup reported the main retained-command root, job, reserved module and Cargo.toml unheld, but the claim store reported 26 pending events so this is not a complete ownership proof.

The coordinator owns a metadata-only typecheck against the cut with genuine dependency rlibs and a queued Cargo recovery; no competing compile was started here. No source was changed. Await the exact diagnostics before selecting a repair.

## Follow-up diagnostic routes at 15:42 UTC

The managed Cargo attempt `20261229T152932712Z-98730-x8g20h` waited for capacity and stopped before compiling because the selected retained-command package is outside the chosen Framework workspace membership and Cargo refuses a direct feature selection for it. It did not establish the underlying crate error.

The scoped metadata probe `20261229T153140455Z-59583-0mjapf` reached Rustc but direct .rlib arguments selected stub metadata from this repository's split artifact cache. The probe now passes the actual .rmeta files and uses the managed execution gate. Corrected run `20261229T154145710Z-94250-drzxgt` is queued. Both routes use registry-owned compiler tooling.

## Native suite settlement at 15:46 UTC

Run `20261229T145522980Z-27234-pdopo3` ended with status 1. Clipboard packet, private cross-epoch, mounted Store, editor unit and validation model routes each failed during the retained-command dependency compile. Model laws reached their 900-second capacity deadline without starting. This batch therefore supplies no XLSX test execution verdict. Blocker `g1-m11-1021` tracks the shared compiler issue.

## Exact failure and import repair at 15:50 UTC

The managed Cargo unit fingerprint retains the original native compiler JSON. Both errors were E0433 for the missing `ArtifactGenesisPublication` type in the retained command job at lines 661 and 663. The diagnostic-only compiler check `20261229T154145710Z-94250-drzxgt` had already exposed the same two names with cached split metadata. It also reported mismatches from mixed dependency instances, so it is not a functional compile result. The genuine Cargo diagnostic establishes that the original managed failure contains only these two source errors.

The shared retained command job now imports the existing public type from `semio_plugin_retained_work`; the manifest already names that package. Exact live SHA-256 `e45ec05cc2f26c4a99b2b58a9b757a4eec54d07a72211081698cf9be7a3b1aa5`. The current release staging source was copied before this import was restored and still showed the former SHA-256 at 15:50. A scoped native retest of the current source was submitted.

The focused private cross-epoch run `20261229T155252686Z-33018-c4x74z` issued source snapshot `c89e39113d13`. The current retained job import SHA matches its compiler read root byte-for-byte. The managed Rust tool check passed and Cargo execution is pending.

## Exact repaired crate compilation at 16:07 UTC

Run `20261229T155252686Z-33018-c4x74z` emitted both managed Rust library artifacts from source `c89e39113d13`.

- `semio_plugin_retained_command_operation` compiled freshly and emitted `libsemio_plugin_retained_command_operation-38edeefffeff0a68.rlib`.
- `semio_plugin_retained_command` compiled freshly and emitted `libsemio_plugin_retained_command-07cd565b7313eb89.rlib`.

The shared missing-import blocker was resolved on this evidence. The XLSX test executable and terminal test verdict remain pending.

# Native Cargo Witness Seam

`test-file/🏃️run/🟦️.ts` schedules a Cargo route using `cargoFingerprintV1` against its checkout, checks that scheduler key again at admission, and invokes `repo cargo` in that checkout. Its result row is constructed after the nested process returns. Scheduler sharing does not transport counts or an execution witness.

`test-file` and `cargo` both normally request root-mode snapshots. The nested invocation inherits the snapshot marker and process invocation marker: `snapshotDueV1` suppresses a nested snapshot when either exists. The nested Cargo root is consequently the outer test-file root. The outer command can instead run live or in digest mode, and snapshot acquisition can fall back to live unless `SEMIO_SOURCE_SNAPSHOT_FRESH=1`. A strict consumer needs that fresh mode and must validate the root-mode consistent receipt against the checkout and actual held manifest.

The scheduler fingerprint is not portable source evidence: it incorporates Cargo arguments and environment and uses a file enumeration that follows symlinks and silently ignores read errors. Moreover snapshots may link heavy members to live files. Matching two hashes around execution does not prove that the bytes read during compilation were stable. A sound implementation needs a portable, fail-closed source manifest derived from the exact selected Cargo closure, checking every path and content against the held cut and rejecting unreadable, missing, externally linked or otherwise uncovered inputs. It must not issue evidence for shared, failed, unexecuted or zero-test results. The native platform and architecture must be collected in that same real local execution.

The snapshot parent performs its final source verdict only after the test-file child exits and prints the JSON. Therefore a child receipt cannot claim that final verdict unless the snapshot boundary is changed or an independently verifiable held-source guarantee is established before the child writes its result. 

## Strict Source Identity Prerequisite

The separate Cargo source identity module verifies a consistent root snapshot receipt and an open closed manifest, enumerates the selected existing Rust dependency and mounted-owner graph, compares the selected file roster and SHA-256 contents against the cut, and refuses links, missing files, unheld additions and read failures. Its portable identity hashes UTF-8-sorted path and content-hash pairs; it does not change the scheduler key or produce an execution witness. The caller must keep the snapshot lease and descriptor held. The existing graph and Cargo dynamic inputs require separate completeness proof before a native acceptance witness can be issued.

The language-neutral fixture passed against the independent Python oracle and third-party noble SHA-256 implementation. Two focused tests passed with 13 assertions. The managed typecheck and suite runner waited on machine capacity and were cancelled; no typecheck verdict is available.

## Native Result Contract

The test-file result schema now defines optional native evidence containing a snapshot digest, portable source identity and process platform and architecture. Semantic validation rejects evidence on remote, shared, non-Cargo, unsuccessful, zero-pass, failed, unverified or not-run rows. A neutral vector set matches an independent Python oracle and structural schema validation matches Ajv. Four focused tests covering the result contract and source identity passed with 36 assertions.

Evidence emission and the strict command option remain unimplemented. This is a deliberate fail-closed boundary: Rust ownership discovery suppresses manifest parse and directory-read failures, limits mounted-file traversal to 64 files, and recognizes literal path attributes and include macros but not arbitrary generated or virtual inputs such as include_str and include_bytes. The source verifier cannot currently establish that its selected graph contains all bytes the compiler reads. Enabling a strict flag that emits evidence before resolving that boundary would make the evidence misleading.

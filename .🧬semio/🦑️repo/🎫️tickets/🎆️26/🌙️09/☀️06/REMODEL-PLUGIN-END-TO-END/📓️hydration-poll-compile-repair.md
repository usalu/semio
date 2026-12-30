# Hydration head retirement compile repair

The native volume retry reported the original-effect ValueError requiring conversion to OriginalTurnFailure, and the head retirement poll being returned from an outcome-only closure. The first now uses the existing error conversion. The head path now returns the original poll before that closure after earlier-priority work, including any active retirement, has been handled. Pending and failure remain original; a completed child reports parent progress, retaining its exact work and physical receipt rather than claiming the entire hydration is complete. This also aligns active-retirement priority with close_demands.

Tree-sitter parsed both edited Rust files without errors. No native compile or poll law was run in this repair; the controlled native retry is needed for type and behavioral validation. The shared transfer-owner hunk was not edited.

The combined canonical `semio-os-store-document::hydration-unit` suite was queued with the machine state volume. The governed runner reported lane space contention and no test result yet. Two new fixture includes were corrected from three parent directories to two after confirming the old paths did not exist.

The requested three-test run reached the compiler and failed before tests with E0432 for `semio_os_store_document_mounted_pack`. The current document Cargo manifest contains that dependency, but its modification time postdates the run launch, so that run cannot validate the current Cargo graph. A fresh governed test selection is needed; no test passed in this run.

The refreshed warm-lane `hydration-unit` retry compiled successfully. The metadata physical-receipt law and accepted/rejected head custody law passed. The separate `envelope_catalog_close_marks_only_admitted_progress` law failed at its denied handoff with `WorkLimit` from whole-operation preflight. Cargo reported two passed and one failed; the aggregate test-rust wrapper marked all requested selectors failed because the group exited nonzero. No follow-up fix was made in the parent-owned handoff or test.

After the replication feature forwarding appeared and the unit-cache loss module was supplied, the exact denied-handoff test was retried using the stored repo generation. The launcher started but path validation stopped before Cargo because the UI retained tree content crate Cargo.toml was absent. The path was still absent on recheck; no test ran and no unrelated crate was created.

# Archive Interaction Settlement State

The managed EN 1990 test failed before compiling the editor: live `semio-plugin-instance-app` references `ActiveDocumentArchiveLoad.interaction_settled` at `🔌️plugin-app-impl/🦀️.rs:864,875`, but its type lacked that field. The reader runs one interaction initialization after a successful non-merge archive load and marks the operation only after success.

The held signed cut `181f4fa150a9` contains the same archive-load type as the pre-fix live tree but does not contain either new reader, so that cut is not affected by this specific mismatch. The live contract now stores the operation-local boolean and initializes it to false in `new`; `new_paged` delegates to that constructor. The existing child-member-registry Rust law now asserts the new operation starts unsettled. No other initializer exists.

The installed tree-sitter Rust parser reports the same pre-existing parse limitations on the modified archive files as on the held baseline. The new Rust assertion has not run. One managed native EN 1990 rerun is queued with one compiler job, filter `matrix`, and `🗑️generated/en1990-matrix-native-receipt.json` requested; no separate archive compiler job was started.

The one-job native rerun was gracefully cancelled (SIGINT, exit 130) at the coordinator’s request when the host fell below its disk hard floor. Its shared lane was `p6d4b3`; it had reached upstream `semio-ui-layout`, not the archive consumer or EN 1990 editor. Neither new regression ran. The held signed release build was not touched.
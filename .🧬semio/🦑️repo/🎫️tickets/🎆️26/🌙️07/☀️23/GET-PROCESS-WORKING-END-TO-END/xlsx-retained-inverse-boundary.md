# XLSX Retained Inverse Source Boundary

The Hub descriptor run on snapshot `41e8ddd9ebac` stopped at source admission before compilation: its cargo log records 22 files and 269,588 bytes against 32 files and 262,144 bytes for `semio-s-artifact-stdio-xlsx-base-retained-inverse`. The expired old lane was not reconstructed.

The existing `rust-source-closure.ts` ticket tool invokes the production `readRustSourceClosureV1`, reads the package manifest lib path and measures its unique successful source reads. With `target_arch=aarch64,target_os=macos,unix`, both the held coherent publication snapshot `65d8e7b86dd3` (`/Users/ueli/.l/3f08/s/repo-2`) and the current live source measured 18 files and 243,677 bytes, 18,467 bytes below the byte ceiling. The current manifest has no declared features and its lib path is `🦀️.rs`. The present sources include the separate `semio-s-artifact-stdio-xlsx-base-retained-remove` package for numeric cell removal.

This establishes the source-admission count for the selected library target and configuration, not a native compile or runtime result. No production files were changed and no new heavy compile was launched.

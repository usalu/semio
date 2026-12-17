# Replication Frames Diagnostic

The isolated descriptor build at snapshot `35ccf73aea71` failed with E0432 at the replication facade exports on lines 10 and 214: `semio_framework_replication_frames::OriginalErrorCode` does not exist. The live wire crate exposes the same concept as `original::ErrorCode`, and the facade already exports `original`. Removed both stale exports from the facade. The integrated build retry is delegated to the parent task.

# Borrowed Worksheet Control View

The isolated `🗑️generated/control-read-view/control.rs` adds borrowed-view forms for control birth, construction, output transfer, retirement output transfer, alias creation and close receipt. Existing `OriginalWorksheetRead` entry points delegate to these same paid paths. Both ordinary and reserved views are accepted: active operations use `can_prepare` and the exact bound lease and snapshot, while retirement checks the original pinned read, source binding, lease and snapshot without requiring a current Store generation.

Run `20261213T031001044Z-11233-3k3eip` structurally checked that the paid effect tails are unchanged for birth, step, transfer, alias and close receipt, and checked active and stale-retirement source gates. No Rust compilation or native integration test was run. The caller must retain the original Store read through control retirement. No live product source changed.

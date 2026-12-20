# Snapshot Validation Checkpoint

The managed native build reported E0061 in `ValidatedSnapshotRecordReceiving::admit_box`: the wrapper accepted the caller's validation checkpoint but omitted it when calling `Self::admit`. The wrapper now forwards that same function as the sixth argument. The recipient stores and invokes it on the actual typed snapshot; no replacement callback or default was introduced.

A focused Bun/SQLite guard first observed five arguments, then passed one test and three assertions covering the forwarded argument, stored function and validation call. Existing real Rust receiver tests and the managed native build remain the end-to-end verification; no duplicate compilation was launched.

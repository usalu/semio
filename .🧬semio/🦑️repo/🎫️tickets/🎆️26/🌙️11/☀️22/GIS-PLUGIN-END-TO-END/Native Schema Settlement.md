# Native Schema Settlement

The native schema matcher retained a metadata field referencing the removed `drive::Settlement` type. The field was initialized to `None` and never written; its selection and close guards were unreachable. Metadata operations are selected from the resident acknowledgement and executed by the current driver. Removed the stale field and guards without changing that driver's settlement or close operations.

Verification: searched the schema Rust sources for all metadata field references before removal. A full native build and existing fixture tests remain to be run by the coordinating build process.

# Schema Matcher Settlement Repair

The matcher contained an `Option` referring to the nonexistent `drive::Settlement`. Inspection of the schema module found no writes to that field after its initialization. Its selection and close checks were therefore unreachable. Removed the field and those checks.

The actual key frame still owns acknowledgement state. The walker selects metadata, acknowledgement, Source Post and settlement from that frame; the driver resolves settlement with `key_frame::settlement_of`. A post-edit search confirmed those paths remain and no `self.metadata` or `drive::Settlement` references remain in the schema module. This is static validation; the parent task runs the native build and component checks.

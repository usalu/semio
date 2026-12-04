# Worksheet foundation import

The `7314fd4213a4` snapshot failed because `authored-insertion.rs` imported `super::indexed_insertion::WorksheetIndexedEdit`, which its frozen sibling did not declare. Since that snapshot, the shared live `indexed-insertion.rs` has acquired the public `WorksheetIndexedEdit` owner; physical-foundation mounts both modules and the import names the live owner. Its `birth_demand`, `birth_work`, `receive`, `prepare_demand`, `prepare_work_demand` and `prepare` calls have corresponding public definitions. `WorksheetIndexedCommit` remains a distinct commit loan type.

This structural check resolves the specific missing-symbol diagnosis but does not prove the entire crate compiles. No source was changed or Cargo launched; a fresh actual compiler run is required.

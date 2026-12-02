# Puzzle Member Witness Source Skew

The taxonomy retry reached `semio-plugin-document-media` and passed the earlier E0277 site, but Cargo reported E0599 for `LocalMemberGenesisStage::advance_witness`. The same run had logged a deferred digest mismatch for the exact Store `member_open` local-stage source before the error.

The current document vocabulary stores `Box<dyn store::os_store::member_open::LocalMemberGenesisStage<M::Open>>`. The Store member-open operation reexports the local-stage trait, whose live declaration includes `advance_witness`; its `RetainedLocalMemberGenesis` implementation supplies that method. The document's current caller uses that same method. The observed compiler failure is consistent with the previously captured Store source and a later document edit, rather than a missing method in the live API. No source was changed for this diagnostic. A fresh coherent source selection is required to prove the live compilation.

The owning invocation subsequently ended with exit 1. Its post-failure graph comparison also encountered a transient missing `createPackedRowListBuilderV1` export while the replica was changing, and its live-tree verdict reported 58 changed files. No further producer was started from this task.

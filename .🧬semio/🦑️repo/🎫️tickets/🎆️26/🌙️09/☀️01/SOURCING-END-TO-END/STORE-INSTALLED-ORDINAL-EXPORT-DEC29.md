# Mounted Store ordinal witness export — 29 December

The mounted Sourcing curation crate aliases `semio_os_kernel` as `store` (`🗿️artifacts/🗂️curation/🦀️.rs:9`). Its editor mounts `🎮️commands/📥️import-stock-csv/owned-wire.rs` at `✏️editor/🦀️.rs:74–75`, and that file mounts `measure.rs:47–48`. The stock UI being dormant does not remove this source from compilation.

`measure.rs` uses `store::os_store::StoreInstalledOrdinalWitness` twice in `StockPairArchiveQuote`. Its definition is public inside `🏪️store/⚙️engine/🧱️store-components/📥️lifted/🏪️store/📬️store-owners-batch-fold-and-history/🦀️.rs:7`, and the `StoreOwners::hold_installed_ordinal_proof` method is present at line 408. However, the defining module is private and not reexported by its parent at `…/store/🦀️.rs:89–90`, and the main Store facade at `🏪️store/🦀️.rs:547` reexports other core types but not this witness. The type requires reexport through both boundaries for the existing path.

The independently assigned restoration of `ArtifactOriginalOrdinalMeasure` and `ArtifactOriginalOrdinalProof` is separate. Current Store facade exports `ArtifactPreparedOperationError`, `ArtifactPreparedOperationProgress` and `one_item` at lines 456–458; no second missing symbol was established in this narrow read. No compile or edit was run; this is source-path evidence, not a complete compilation verdict.

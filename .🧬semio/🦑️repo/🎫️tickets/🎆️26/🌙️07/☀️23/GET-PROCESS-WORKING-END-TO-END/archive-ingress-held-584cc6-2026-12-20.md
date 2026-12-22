# Held archive ingress

In held source 584cc6, Instance Members `document-load/🦀️.rs:46` delegates archive loading to `self.ingest.begin_document_archive_load`. Envelope Jobs `envelope-jobs/🦀️.rs:82` calls `admission.transfer_command_step`, which the document archive owner defines and which calls `ActiveDocumentArchiveLoad::from_command_parent`. The older audit described the transfer as if directly invoked from Members; that location was inaccurate.

A scan of 1,926 held plugin Rust files found no `from_paged_parent` reference. All three inspected files match live byte-for-byte (`20261220T225505133Z-27474-i9ax8r`). The prior E0599 cannot arise from an actual call to that former name in these held files, though this static audit does not prove the current route compiles or runs. No source was changed and no build started.

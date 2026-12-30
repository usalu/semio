# Archive copy review

Read-only review of the Rust archive-copy path. Tag 52 is encoded and decoded in the regular and paged command paths; copy admission uses `ArchiveLoadIntent::Copy`, binds the target root identity and generation, and rebinds direct members whose owner is the source root. The Rust composed-app regression exercises copy, child owner rebinding, saving and reopening.

The composed-app regression calls `admit_document_archive_copy` directly, so it does not exercise tag 52 through the runtime exchange; the paged decoder test separately covers the tag. The regression does not exercise copy-specific malformed closure, cancellation or target-change retirement. These are coverage limitations, not confirmed failures. No compiler or test was run during this review.

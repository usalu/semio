# Archive media port custody

The sealed WASI run failed E0308 because the completion accepted `Option<(String, Media)>` but the `ArchiveMedia` variant declared only `Option<Media>`. Existing publication retirement test explicitly matches and checks the port and media pair. The variant now owns that original pair, and the mounted archive producer borrows the media field while keeping the port in the original completion for derived controlled retirement. No name or media is discarded or copied.

The declaration crate passes `repo limits`. Existing publication-retirement test and its neutral input exercise this owner, but were not compiled or run; the next managed WASI capture must validate the Rust graph. No heavy build was started.

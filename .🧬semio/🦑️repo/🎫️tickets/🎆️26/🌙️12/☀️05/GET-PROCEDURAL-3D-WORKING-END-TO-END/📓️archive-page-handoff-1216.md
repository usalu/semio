# Verified archive page handoff

The managed native Generation 2D text-codec test stopped before execution in run `20261216T005026229Z-41097-3trt11`. Rust reported E0308 in `semio-plugin-instance-app`: `ActiveDocumentArchiveLoad::new_paged` accepts `DocumentArchiveParentPages`, but the caller supplied the `VerifiedDocumentArchiveParent` wrapper after calling `archive.take()`. The run exited 101.

The ingress owner produces that wrapper only once it has verified the paged archive. The app now consumes it via the existing `into_pages()` move at the already-admitted loader boundary. It reads the verified history length and checks the yield, cancellation, fuel and retained grant before it moves the pages. The loader still validates its own paged parent metadata and hash. The existing reactor cancellation path uses the same ownership move for bounded archive retirement.

The exact native test command has been restarted. A separate existing artifact-app law sends sealed paged ingress through `PluginApp::begin_paged_document_archive_load` and is a direct archive-path verification target.

The managed retry `20261216T011809897Z-3615-awjpsn` compiled the repaired app and reached the native DSL fixture test. Its failure was the Demo’s authored layout record. This supplies compilation evidence for the handoff change.

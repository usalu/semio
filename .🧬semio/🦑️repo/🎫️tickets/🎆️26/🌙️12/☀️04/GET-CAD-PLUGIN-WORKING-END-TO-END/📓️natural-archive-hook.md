# Natural File Archive Hook

The VcsArtifactApp natural-file branch in plugin instance members media-transfer converts the bytes to Media and calls dispatch_import_media. This route returns an applied Emit only. The media runtime already handles MediaConsumption::DocumentLoad by parking the archive and invoking begin_document_archive_load under the operation and original admission authority.

A safe natural-file archive producer needs a retained resumable cursor owned by the original media operation, explicit source and receipt handling, cancellation and retirement, and the live ArtifactRef and OwnerRef. ArtifactApp natural-file methods are static and expose no such cursor; adding a stateless synchronous conversion would violate original owner accounting. The picker job has the same Emit-only boundary and also needs a bridge. No generic changes were made pending a complete ownership design and tests.

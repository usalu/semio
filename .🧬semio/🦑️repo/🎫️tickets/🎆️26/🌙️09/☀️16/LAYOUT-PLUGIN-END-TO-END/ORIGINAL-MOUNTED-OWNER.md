# Original Mounted Owner

The active wgpu shell holds the Store mailbox in ShellSyncChannel. Its new open_original entry point checks the exact active ShellSyncOwner (plugin, instance, binding generation, actor URI, document display key) and the separate typed ArtifactDocumentKey before accepting a Hub document. SyncState::open_original refuses a detached shell and delegates through that active channel. The typed key is necessary because the existing display key uses a slash delimiter. The returned Store request retains one bounded, correlated response owner; it supports paged reads, progress, replay by offset, and cancellation on drop.

The existing guest Host::resolve_link_retained receives one terminal Vec, and RequestRegistry chunk accumulation also rejoins the whole result. It cannot safely carry large paged originals or ZIP scan/replay; LinkResolve has not been wired to this seam. A distinct guest open/pull/close protocol and per-request retained source owner remain necessary.

The neutral owner fixture and its JSON schema cover foreign plugin, instance, generation, actor URI, display key and local documents. A third-party Ajv run validated the fixture and an independent scope comparison. The Rust owner regression also checks the typed key, actual mailbox open and drop cancellation, but is unexecuted while host capacity blocks native runs.

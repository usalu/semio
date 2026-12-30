# Native AP1 integration audit

Read-only source review of the native archive integration, without running a full native build.

## Findings

1. The native save and open paths unconditionally call `native_archive_roots::read_archive_roots`. The `ArtifactApp` defaults for `document_query` and `snapshot_byte_references` return `None`, and `archive_parent_byte_references_v1` propagates refusal. Therefore an app that does not advertise byte-file support cannot save or reopen a reference-free AP0 archive. Gate the query on the owning app's complete declaration, including commands of every mode, and keep query refusals fatal for opted-in apps. Add a native AP0 round trip for an app using the default unsupported query. Sources: `📥️staging/📂️doc-open/🎨️theme-file-import-and-accessibility/💾️save.rs` and `📂️open.rs`; `🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs`; `🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs`.

2. The native drop drain enqueues an OPEN action for every unmatched file and puts its path into `dropped_sources`. `start_native_open` pops a path before checking whether `start_native_archive_import` can start. Dropping multiple archives together, or dropping one while an open is running, loses paths after the first with `document.open-busy`. Retain each queued path until its open has started and schedule the next when the running operation finishes. Sources: `📥️staging/🖐️pointer/⌨️keyboard-and-palette/🔁️deferred-menus/🦀️.rs`; `📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/📂️open.rs`.

## Other observations

The archive query is framed as `readDecodedState` and the bridge returns the `version/kind/state` envelope expected by the native decoder. The save captures app instance, document ID, and revision, checks identity around the root query, and checks it again immediately before commit. This is source-level inspection, not a concurrency proof.

The browser's declaration rule scans app commands and all mode commands for either numeric `fileReferenceAbove` or the string `fileCatalog`/`fileCatalogAssets` pair. The native catalog picker demonstrates the typed Rust declaration lookup through `action_session_for_owner`, `app.commands`, `app.modes`, `command.args`, and `ArgSchema::String`. Block 3D and Block 5D declare `fileReferenceAbove`; Block 2D exposes neither marker in the Rust source search. The review did not prove whether any undeclared owner can retain historical blobs, so the declaration is an assumption that needs an explicit contract or test.

Gateway and drop observations are static analysis; no end-to-end native executable was run during this audit.

## Native drop queue change

The queued native drop now carries its original plugin, instance and controller, waits for the document-open and native-save lanes to be idle, and starts with an explicit path instead of consuming a chooser request. Successful native-open publication rebinds only drops owned by the replaced instance to its successor. The settle pump advertises an idle queue so the next drop is drained without spinning while busy. An owner that changed independently is refused by the existing current-editor guard.

A focused extracted-source Rust verifier passed one FIFO/busy/rebind test; the real shell test `native_drop_queue_waits_and_rebinds_only_the_published_owner` is registered in the wgpu local-folders suite. Repository test execution was requested; the extracted verifier alone does not establish a native end-to-end pass.

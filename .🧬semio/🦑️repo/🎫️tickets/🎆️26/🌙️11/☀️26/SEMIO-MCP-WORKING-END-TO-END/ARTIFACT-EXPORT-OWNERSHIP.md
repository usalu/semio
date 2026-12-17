# Artifact Export Ownership

Export metadata now comes from installed descriptor rows, including authenticated Hub selections. Rows include app IO formats and owned artifact-kind formats, deduplicated. Bound export ports and formats match schema, plugin, and app together; unbound selection keeps the existing plugin fallback. Requested formats continue to name output ports.

The neutral editor ownership vectors cover IO formats, foreign kinds, and duplicates; Python SQLite independently verified their expected format sets. A Rust regression loads the committed text descriptor. Rust tests were not run because the coordinated BIM build is the only permitted Cargo process.

A direct Rust regression exercises duplicate schemas with distinct plugin and app owners. The installed Bun runtime at `/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun` ran `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧪️tests/🧫️fixtures/editor-ownership.test.ts`: 3 passed, 0 failed, 18 assertions.

## Archive export investigation

`🏠️workspace/🛂️gateway-backend/🧩️artifact-creation-and-routing/🦀️.rs` `export_artifact_media_scoped` reads the parent pack and spr and obtains only the app ID from the binding. The Plugin branch passes only that pair to `🏠️workspace/🧩️artifact-app-frames/🦀️.rs` `export_media_scoped`; `drive_export_media` constructs `DocumentArchivePack` with `members: Vec::new()`. The ShellDirect `AppCommand::ExportMedia` also carries only the parent pair. Thus neither path passes `binding.archive` into export. By contrast `🏠️workspace/🔀️routing-and-shell-routed/🦀️.rs` `seed_session_guest` obtains the folder binding archive and supplies it to `load_session_document`. Stored child members consequently cannot reach the fresh plugin export guest through this export path. This is a source trace, not an end-to-end reproduction.

## Folder export archive correction

The plugin export route forwards the existing bound archive to the existing stepped carrier load. Its binding must match the plugin and current document pair; the decoded sealed archive must also have the same root pack and SPR. A parent-only carrier remains in use when no archive is bound. ShellDirect serializes only the pair in `🐚️channel/🦀️.rs`, so it now refuses bound archives instead of silently omitting members; carrying them through that protocol remains future work.

The neutral `🏠️workspace/📨️plugin-artifact-channel/📂️documents-and-backbone/🧪️tests/export-archive.json` fixture includes empty, seeded child and nested child cases. Rust regression `export_archive_preserves_owned_closure_and_rejects_stale_root` verifies decoded ownership and stale root refusal. SQLite recursive traversal independently passed all three vectors. Rust compilation and guest export end-to-end testing remain pending; no Cargo process was started during the coordinated build.

## Shell export and MIME review

ShellDirect now decodes and verifies an archive root once and permits a valid empty-member archive; it refuses a nonempty one. The shell's agent route targets a mounted instance and submits export using its live document identity and revision, but does not compare the supplied pair or verify that instance's owned-member archive matches the bound archive. Thus its current identity check cannot establish exact archive equivalence. Rust fixture coverage checks empty, seeded, and nested decisions.

The typed `MediaExportStatus` contains a separate `mime_type` string and opaque descriptor bytes. Shell agent routing receives status but returns only descriptor and data in `exported`; the gateway's MediaOut path likewise treats the descriptor as bytes. This source trace did not establish a general typed MIME field inside the returned descriptor, so deriving MIME from it would be speculative.

The archive test is in package `semio-os-mcp-plugin-runtime`, not `semio-os-mcp-workspace`: run `cargo test -p semio-os-mcp-plugin-runtime export_archive_preserves_owned_closure_and_rejects_stale_root` after the coordinated build.

# 🩹 First Errors of `semio-os-channel` (tests)

Workspace `Cargo.toml`, revision `tree-20261227T1200`, checked on g1-m01 at 2026-12-27T21:11:44Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-command-tests -p semio-os-history-codec -p semio-os-history -p semio-os-history-identity -p semio-os-history-record-decode -p semio-os-history-file-decode-tests -p semio-os-history-record-decode-tests -p semio-os-history-testing-retirement -p semio-os-history-schema -p semio-os-spr -p semio-os-spr-laws-tests -p semio-os-channel-archive -p semio-os-channel-archive-ingress -p semio-os-channel -p semio-os-channel-projection -p semio-os-channel-tests -p semio-renderer-wgpu-native-runtime-modules -p semio-os-native-runtime-reader -p semio-renderer-wgpu-shell-keys -p semio-renderer-wgpu-shell-history -p semio-renderer-wgpu-deadlines -p semio-renderer-wgpu-shell-async -p semio-renderer-wgpu-shell-dock -p semio-renderer-wgpu-engine-text`

## Landings That Probably Broke It

- agent: stage-compute-3 (`stage-compute-3-20261225T021331-97f256`, 2026-12-25T02:13:31Z)

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧪️tests/🔬️large-archive/🦀️.rs:4)

```text
error[E0432]: unresolved imports `semio_os_channel::document_archive_encoded_len`, `semio_os_channel::document_archive_encoded_len_for_parent`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧪️tests/🔬️large-archive/🦀️.rs:4:55
  |
4 | ..._document_archive_bytes, document_archive_encoded_len, document_archive_encoded_len_for_parent, encode_document_archive_bytes, Doc...
  |                             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no `document_archive_encoded_len_for_parent` in the root
  |                             |
  |                             no `document_archive_encoded_len` in the root
  |
help: a similar name exists in the module
  |
4 - use semio_os_channel::{decode_document_archive_bytes, document_archive_encoded_len, document_archive_encoded_len_for_parent, encode_document_archive_bytes, DocumentArchiveArtifactRef, DocumentArchiveOwnerRef, DocumentArchivePack, OwnedDocumentMemberPackEntry, DOCUMENT_ARCHIVE_MAXIMUM_BYTES, DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS};
4 + use semio_os_channel::{decode_document_archive_bytes, document_archive_into_fields, document_archive_encoded_len_for_parent, encode_document_archive_bytes, DocumentArchiveArtifactRef, DocumentArchiveOwnerRef, DocumentArchivePack, OwnedDocumentMemberPackEntry, DOCUMENT_ARCHIVE_MAXIMUM_BYTES, DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS};
  |
```

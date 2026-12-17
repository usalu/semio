# Replication Facade Build Blocker

The frames crate no longer defines `OriginalErrorCode` or `original_socket_witness`; the causal crate no longer defines `canonical_envelope_actor`. The replication facade reexported these absent names in three places, causing unresolved import errors in the native build. Removed those stale reexports; actor precedence is implemented directly in `mutation_envelopes_from_edit_since`. The hub original source and upload modules still refer to the removed error and original frame variants, and require separate reconciliation. No compiler was started to avoid duplicating the active native build.

## Hub Consumer Audit

The only Hub references to `OriginalErrorCode` are in `🏗️bootstrap/🔌️document-socket/📦️original-source/🦀️.rs` and `📦️original-upload/🦀️.rs`. The upload file also imports the source module. Neither is mounted from the document-socket root or another Rust module, and neither is a live compilation unit in the inspected tree. Their `ServerFrame::Original*` variants and `ORIGINAL_PAGE_BYTES` are likewise absent from the current wire crate; `ClientFrame` has no corresponding requests. No replacement wire owner was found. These files should not be remounted without the actual successor protocol and end-to-end migration. No Hub code was changed.

The prior BIM test and component describe process handles are no longer available, so neither result is established by this audit.

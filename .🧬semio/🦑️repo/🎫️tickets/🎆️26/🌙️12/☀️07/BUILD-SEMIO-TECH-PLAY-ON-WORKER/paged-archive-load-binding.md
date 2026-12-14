# Paged Archive Load Binding

`begin_paged_document_archive_load` is reached by the authenticated native folder reopen route. The route admits the request only when its document id and schema match the current live instance. `VerifiedDocumentArchiveParent` owns the original pages after extent and SHA-256 verification; its framing refuses nonzero members. The app now transfers those pages with `into_pages()`, an empty member list and `require_current_document=true`, and retains the existing history decoder. The paged parent verifies the decoded document id against the current store and always checks schema.

Ordinary imported archive load and merge use their separate existing `begin_document_archive_load` and `begin_document_archive_merge` paths, preserving member custody and merge behavior; no unverified input is converted into the paged proof. The peer owns the paged parent and is running the shared Flow wasm check.

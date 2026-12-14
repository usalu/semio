# Paged Archive Document Authority

The Flow wasm build failed because `PagedArchiveParent::new` no longer accepted the current-document authority flag already supplied by `ActiveDocumentArchiveLoad::new_paged`. Instance staging uses that flag to require the decoded history document ID to match the currently open document, while always enforcing the schema. The paged parent now retains the original flag; the existing identity guard remains unchanged.

The live-source release wasm check for `semio-plugin-document-media --lib` passed in run `20261212T191702072Z-44746-ymg09r`. A collaborating agent reconciled the outdated plugin-app caller for authenticated folder reopen: that ingress verifies the current document and schema, and its framing rejects nonzero member counts, so it passes the verified pages, an empty member list and `require_current_document=true`. The full live-source `semio-os-flow-wasm --lib` release wasm closure then passed in run `20261212T192013844Z-48135-us4x03`.

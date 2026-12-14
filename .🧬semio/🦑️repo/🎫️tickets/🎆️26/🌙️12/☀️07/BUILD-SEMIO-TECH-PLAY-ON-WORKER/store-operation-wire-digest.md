# Store Operation Wire Digest

Release `20261213T025037684Z-85375-uzmktx` failed `semio-os-store-one-item-operation-wire` at five `crate::batch_digest` references. The extracted wire crate has no module at that path; its existing dependency `semio_os_store_canonical_json` owns `batch_digest`, and its parent publication crate already reexports that same canonical module.

Restored exact server-authored `406e402b192fc0fd5f3055bd5d7e5d19fc48b72ee2a76158142d6656ea2405ad` over verified live base `4ad7956d8e48b23906b93f9d2e55c9a01ad29e7166691451b61f243ed14ce2bb`: five references address the canonical crate directly, preserving the public trait identity. The peer republished the old base after the authored fix.

The requested narrow shared release Cargo check entered run `20261213T031751734Z-6589-tgrgym`, lane `p9214d`. Changed producer input digests first triggered actor-typegen, mutation-schema-document-index, ui-axes and ui-contract; the crate check subsequently queued behind `repo-mcp:install` for capacity. No compiler result was available when this note was written.

After capacity admission, the exact `semio-os-store-one-item-operation-wire` shared release `cargo check --offline --lib` passed in `20261213T031751734Z-6589-tgrgym`, exit 0, compiler time 44.40 seconds.

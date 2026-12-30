# Typed operation source headroom

The held d5b guest source admission found `semio-plugin-instance-typed-ops` at 262,151 bytes against a 262,144-byte bound. The tag file was the point at which the whole source set crossed the bound, not the cause. The held cut was not modified.

The live source moves the existing `store_unit_run` batching algorithm and `OriginalPublicationAdvanceFailure` into the already depended-on `semio-plugin-composition-publication` owner, with explicit reexport and import. The helper is preserved verbatim apart from public visibility; the existing four durable publication callers retain their behavior. The owner now contains a real unit test for an accumulated progress receipt followed by a blocked step, including remaining grant and work accounting. This is a source ownership refactor, not a new wire or lifecycle feature.

Scoped `SEMIO_LANGUAGE=en repo limits` after the move reported typed-ops at 260,055/262,144 bytes, leaving 2,089 bytes; zero scoped source sets exceeded their limit. A separate existing `semio-plugin-publication-mounted` set remains near its limit at 261,522/262,144. The new child source path is 121 characters. No manifest or lock changed.

Pinned `nightly-2026-07-20` rustfmt parsed all three live files with `--emit stdout --config skip_children=true --edition 2021` and no file writes; the admitted formatting lane reserved 512 MB. No Rust compiler or Cargo test ran, so the added unit test is not yet executed and type checking remains for the next exact build.

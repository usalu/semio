# WGPU Paged Byte Spans

The shared value PagedBytes already owns separately admitted pages, provides reserved appends, byte-source reads, and funded cold retirement. It cannot itself adopt a separately owned checkpoint page without copying, and this increment does not claim a lane bank or receiver integration.

Added PagedBytes::contiguous_at: a borrowed slice into the page containing a requested offset, with None at or beyond the end. A caller controls each visit, can stop between spans, and retains original custody without allocating or flattening. Future lane ownership still needs bounded storage of multiple verified page owners, authenticated ordered frontier and a cross-owner reader.

A neutral JSON corpus drives a Rust unit test that checks all returned spans and EOF against Serde-decoded inputs and the contiguous Vec oracle. Independent Node Buffer corpus check passed (run 20261212T143010470Z-64220-mpdvwr). Rustfmt parsed the edited owner and test (run 20261212T143022072Z-64333-3c6z4h). The Rust test has not run; no native build started.

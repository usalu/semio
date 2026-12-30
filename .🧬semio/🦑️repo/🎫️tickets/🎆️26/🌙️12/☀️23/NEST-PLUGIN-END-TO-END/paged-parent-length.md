# Paged parent diagnostic length

The 548d WASI build reported E0599 for `PagedBytes::byte_len` in the paged-parent stall diagnostic. The diagnostic now calls the inherent public `len` method. `ByteReadSource` implements `byte_len` for `PagedBytes` by returning `self.len()`, so the displayed logical byte count is unchanged. This source-level equivalence was checked against the existing implementation; no build was run.

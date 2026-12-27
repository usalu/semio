# Portable document carrier

The persisted document archive contains a parent pack, SPR and owned member envelopes. Its signed bytes and channel admission remain unchanged. The portable file carrier uses a distinct `SEMIOARC` magic, version 1 and little-endian lengths to contain that exact archive and canonical `semio-blob:` references with raw file bytes. The TypeScript implementation returns Blob slices to avoid copying payloads. Its decoder checks bounds, canonical references, root uniqueness, declared size and exact end. Payload content authenticity remains the byte-tree store’s responsibility before publication.

The shared fixture was generated independently with Python `struct`. TypeScript compares its output to this byte fixture and tests malformed inputs. The Rust twin reads and emits the same fixture; it is standalone and has not been wired to a Rust package.

The WGPU shell picker (`📥️staging/📂️doc-open/🎨️theme-file-import-and-accessibility/📦️archive.rs`) currently reads and decodes the nested archive directly. Its export (`📤️archive.rs`) encodes and presents that nested format. It cannot consume the new portable carrier. The generic blob port provides verified stepped reads and receipt-gated writes, while native folder storage contains blob operations; no renderer connection from this shell to those authorities was established. Interoperation requires explicit reference enumeration, a live provider with ownership/hold lifecycle, and a crate-bound carrier integration. No WGPU endpoint was changed.

TypeScript fixture tests pass. Rust fixture compilation and repository typechecking were stopped after waiting for machine capacity; Rust parity remains unverified.

The standalone Rust codec passed the independently generated shared wire fixture with direct `rustc --test` through the repository tool runner (`20261226T195954842Z-11274-bi96j2`). The latest five TypeScript cases include nested archive slicing and cancellation and refuse oversized declared attachment extents. This validates carrier framing parity, while native shell integration and the typed Shooting Rust actor query remain pending a full build.

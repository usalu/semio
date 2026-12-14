# Original paged collector

The shared decl-media paged receiver now supports a bounded configurable page size, preserving the existing picker default. DocumentOriginalPagedCollector wraps that same funded PagedMediaSource, not a second contiguous buffer. It checks sequential offsets, declared extent and partial-page pointer/length identity; limits one copying turn to 63 octets; quotes metadata and backing; supports paid cancellation/retirement; and donates its original ControlledRetirement<PagedBytes<N>> only once complete. Its caller must bind it to a valid issued session. It is not mounted in Layout or the Original session.

Changed files under 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📥️original-media: 📥️receiver.rs, 🦀️.rs, 📥️document-collector.rs, document-collector.json.

The neutral fixture describes 110 bytes in pages of 100 and 10; Python hashlib independently verified ordered reconstruction and its SHA-256. The Rust owner test covers the 64-work ceiling, out-of-order and duplicate pages, a replaced partial page, source transfer and retirement. It has not been run: dependency image is absent. Rustfmt parsed the changed files but --check exits 1 on formatting differences. This capability still requires compile and funded lifecycle verification, scoped session integration, and mounted end-to-end testing before use.

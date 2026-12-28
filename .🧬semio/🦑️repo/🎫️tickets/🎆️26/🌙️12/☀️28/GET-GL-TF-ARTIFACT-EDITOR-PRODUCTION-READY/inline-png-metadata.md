# Inline PNG metadata

Scene assembly streams canonical inline Base64 PNG data through the existing byte decoder, retaining only a 24-byte image prefix and an eight-byte hash word. The exact length initializes the existing content-key algorithm and the decoded count must match it. Noncanonical padding, percent data, unknown formats, JPEG and all compatibility cases fall back to `image_bytes`. Buffer-view images and renderer body uploads retain their existing paths.

A neutral Node Buffer fixture covers eight lengths, all hash word remainders, dimensions, and fallback examples; an independent Python implementation verified its lengths and keys. Authored Rust parity assertions compare the fixture, MIME and legacy hash. Rust files passed syntax parsing; no Rust compiler/test was run.

The standalone Python oracle confirmed the fixture again after sharing the production content-key mixer and adding early rejection of non-PNG bytes. It covers eight canonical cases and four fallbacks. The three touched Rust files passed syntax parsing. The scoped working-tree whitespace check passed.

# PNG 16-bit oracle normalization

The `png-16-bit` failure was a quantization-policy mismatch. Both Draw decoder implementations normalize 16-bit channel samples to 8 bits by rounding, while the Sharp sRGB raw output for this image takes the high byte. For example, original sample 511 maps to 2 with normalized rounding and 1 in Sharp. An independent Node zlib decode confirmed the unfiltered 16-bit words and both policies (run `20270101T065218842Z-19334-a3g5jb`). No production decoder changed.

The shared fixture keeps Sharp pixels with tolerance one only for this 16-bit case and now additionally specifies exact normalized full and reduced pixels. Rust and TypeScript tests assert those pixels with zero tolerance. A separate Node zlib oracle checks the raw words and the reduced fixture independently. The entire Bun picture-pixels suite passed 39 tests / 2,968 assertions in `20270101T065425208Z-87831-vp3i4x`. The Rust test update has not been compiled or run.

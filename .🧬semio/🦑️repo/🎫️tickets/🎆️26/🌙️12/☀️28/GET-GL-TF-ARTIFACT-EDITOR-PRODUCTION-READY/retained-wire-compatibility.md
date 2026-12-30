# Retained glTF wire compatibility

An archived JSON root can begin with a UTF-8 byte-order marker. The retained archive now gives the JSON receiver and its release proof the same stripped extent. The original archive member remains intact. GLB still uses its existing JSON chunk padding and keeps its prior byte-order-marker behavior.

The shipped GLB codec and the test-mounted direct FileWork path share BIN length validation. For a URI-free first buffer, missing BIN, truncated BIN and more than three padding bytes all fail before the retained path releases its wire or moves the original file. The shipped parser still returns the borrowed declared byte extent. Existing archived GLB validation runs through the package BIN cursor.

Retained wire release now checks that the typed asset version contains a non-whitespace Unicode scalar, matching the shipped document parser. It scans at most 128 scalars per paid turn, keeps the offset on a UTF-8 character boundary, and retains the original input and decoded output during the check. The native law covers a zero-length value, a blank multibyte value, a normal version, a version following two pages of whitespace, and a one-byte-short cursor grant. This gate preserves the parser's existing version policy, which checks that the field has content.

## Verification

- Khronos glTF Validator independently refused all three malformed BIN cases.
- FFlate and TextDecoder independently recovered the JSON root and the raw marker in the new archive fixture.
- ECMAScript Unicode White_Space matched all four asset version cases.
- Six changed Rust files passed syntax parsing. The native crate build, lifecycle tests and packed browser run remain pending.

The retained FileWork path remains test-mounted. The shared GLB length helper is used by the shipped parser. Independent checks run through `retained-wire-compatibility-oracle.mjs`.

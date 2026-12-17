# Original Upload Codec

The document-original schema now defines upload open, page, commit and cancel, and opened, accepted, committed, closed and error responses. Rust and TypeScript codecs validate closed message shapes, safe integer identifiers, 16 KiB pages, the 1 MiB capture maximum, media type syntax and 32-byte hashes. The shared neutral fixture covers all nine variants. The Rust upload fixture test passed via the authorized native fallback. The TypeScript codec and independent Ajv checks passed through `repo test-file` (three tests, 43 assertions).

These DTOs do not install an active Hub upload path or preserve per-socket lifecycle by themselves. The capture admission helper is available for that route, and must be released while waiting for remote input. TypeScript's built-in JSON parser accepts duplicate keys whereas the Rust parser rejects them; callers must not use the TypeScript parser as an authorization boundary.

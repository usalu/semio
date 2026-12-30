# Try HTTP host validation

The shared URL answer validator now rejects malformed bracketed IPv6, unchecked colon shapes, forbidden host characters, malformed percent escapes and invalid UTF-8 percent sequences. Rust uses the standard library IPv6 parser; TypeScript validates the bracketed literal through the platform URL parser. Both validate decoded host characters and preserve valid Unicode IDN and percent-encoded UTF-8 labels. HTTP(S)-only and whitespace/port rules remain in force. A scoped repository scan did not find an existing native HTTP URL parser to reuse.

Neutral `urlHostCases` vectors extend the existing shared validation fixture; TypeScript checks them against WHATWG URL, while the Rust fixture test consumes the same cases. Red TS fixture run 20261226T214549581Z-39081-i99917; final validation, pattern and visibility fixture run 20261226T214653616Z-6011-sxnypg passed. The native test remains unrun. A standalone rustfmt check was cancelled while waiting on tool admission (20261226T214705584Z-17791-sdvm4t), so it is not native syntax evidence.

This is not full WHATWG URL or IDNA parsing. In particular `http://256.1.1.1` and `http://xn--` still pass the current Forms host check while WHATWG URL rejects them (TS differential 20261226T214725923Z-39243-3jec6r). A comprehensive follow-up needs a canonical, shared IDNA and WHATWG host parser; this scope avoids inventing partial IPv4 or punycode implementations.

## Bilingual respondent journey

The Forms Playwright journey imports the same neutral validation vectors, loads an HTTP(S) URL question via the existing backup/restore flow, checks malformed host and out-of-range port refusal with localized message and `aria-invalid`, and verifies a valid IDN URL submits and is stored. The driver was unchanged. Strict journey TypeScript passed (20261226T214940663Z-80450-t4s6o6); Playwright discovery found both locales and 88 tests in two files (20261226T214940585Z-80451-4kumbm). No served browser run was performed because the current distribution remains unavailable.

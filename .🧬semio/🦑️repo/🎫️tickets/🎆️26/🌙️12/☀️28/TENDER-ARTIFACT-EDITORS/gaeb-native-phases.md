# Native GAEB X80 and X81

The Rust GAEB codec now exposes `decode_x80` and `decode_x81` for strict phase-specific imports, along with `encode_x80` and `encode_x81` for GAEB DA XML 3.4 output. The broad `decode` interface remains available. The phase-specific default estimate route can use `decode_x82`, while `encode` continues to write X82.

The official X80 and X81 schemas both permit quantity, unit price, line total and VAT fields. Imports use an explicit UP before a catalogue UPAvg, and absent quantities and prices project as zero. Stated bill totals that disagree with the projected positions carry a commercial warning. A missing bill cannot produce a Tender, including in otherwise valid X80 wrappers. Catalogue lower, mean and upper prices are validated in X80, X81 and X82 even when an explicit UP takes priority. A reversed pair, duplicate field, malformed decimal, more than thirteen significant digits or more than three effective fractional digits causes refusal. The shared Tender takes the explicit or mean price and does not store the range bounds separately.

The native writer uses the supported priced form for X80 and X81 and retains verified native-only metadata in the existing XML companion. The native reader also recognizes the unpriced X80/X81 variant and verifies its native companion without adding prices. The exact readers check both the phase namespace and the DP value.

Ten Rust unit tests passed, including independently generated browser X80 and X81 fixtures for priced and unpriced input, catalogue mean input and a valid X80 wrapper without a bill. xmllint validated both native exports and both catalogue mean controls against the official GAEB DA XML 3.4 2026-09 schemas. The browser independently decoded the native outputs and verified price, VAT and stable private position IDs.

- [GAEB DA XML 3.4 definitions and schema downloads](https://www.gaeb.de/de/service/downloads/gaeb-datenaustausch/)

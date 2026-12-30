# Replace Hit wire offset

The existing action emitted the hit's folded character offset in the numeric `y` field. Replay previously treated missing or non-numeric offsets as zero, clamped negative offsets to zero and truncated fractional offsets. Those values could replace the first matching occurrence instead of refusing the edit.

The authored action and replay now use one validator for nonnegative integral offsets representable on 32-bit and 64-bit targets. Ordinary entry can still use the field's established localized number parsing. Replay requires the encoded offset to be a JSON number. The selection identity and offsets of valid matches remain unchanged.

Eleven [neutral inputs](pdf-find-offset-cases.json) agree with the [independent SQLite oracle](pdf-find-offset-oracle.py). Pinned Rust type-checked the exact mounted validator with its test fixture and parsed both product and native regression files. A native integration case exercises an actual matching object, successful replacement, and invalid live-action and replay payloads. Its executable run and browser verification remain pending.

# Typed Download Base64 Conversion

The retirement-quote archive already uses bounded `String.fromCharCode` conversion in the legacy-named segmented drain, as measured in [the earlier handoff](draw-browser-download-handoff-dec13.md). Its typed drain instead concatenates one character per input byte. Both routes use the same regex, `atob`, and indexed output copy. Typed admission bounds each page to 1–4096 bytes.

The first typed candidate scanned for non-ASCII and then used bounded spread conversion. The same Chromium comparison reported original median 57.1 ms and spread median 96.2 ms across nine alternating samples, run `20261213T231420405Z-3652-fdo1ed`. Reject that candidate.

[The guarded staging script](stage-typed-base64-fast-dec14.py) checks the source archive SHA-256 `5174cfc6a42921a30deb3ef4255c126b2669ab13e36c25df6cebef71145e59fc` and replaces only the typed conversion helper. The resulting [TextDecoder candidate](🗑️generated/wgpu-typed-download-base64-text-dec14.zip) has SHA-256 `9e841f9cc519abcf5059766be0a2b95a359c9ad1652ac56db0e33aac75859836`. It checks every input byte for ASCII before decoding with a singleton UTF-8 `TextDecoder`; tail handling, validation, cancellation, and the legacy drain are unchanged.

Paired Chromium run `20261213T231541720Z-4800-4klefv` measured medians of 58.8 ms before and 30.5 ms after across nine samples each. Saved PDF and 32 MiB downloads matched their expected digests; cancellation during the final write prevented a third download. The fresh source guard matched 344 bases and the sink source. The candidate is selected subject to the final TypeScript check. The supplied PDF pages do not establish mounted guest performance.

[The oracle runner](check-typed-base64-fast-dec14.py) and [tests](typed-base64-fast-dec14.test.ts) exercise both archived drains with Python-generated base64 and expected bytes, page widths 1, 2, 3, 4, 7, 4095 and 4096, malformed padding and grammar, existing acceptance of nonzero padding bits, and immediate typed non-ASCII rejection before another read or a write. Run `20261213T231547323Z-4886-1rzyng` passed 7 tests and 366 assertions. This is an isolated host test, not mounted guest evidence.

# Streaming startup size measurement

The Play exporter measures a first-visit asset by streaming it through the system gzip compressor and counting the output bytes. It measures files sequentially. Binary files retain their stored length and overlapping patterns count an asset once. This change scopes memory use to the streams during transfer-size measurement. Other phases still inspect or copy assets separately.

The multi-chunk fixture checks the emitted size and wire fields and the combined first-visit total. The one-shot compressor supplies the reference transfer length. Independent fflate decompression and the fixture SHA-256 also verify the original text. Python gzip returned a different valid compressed length, so the test uses the same system compressor settings for length equivalence.

The full 32-test Play static-site suite passed with 189 assertions in `20270101T070204431Z-91043-fd4ulk`. All 29 assets in the installed predecessor's first-visit table had identical synchronous and streaming lengths, including the 6,584,613-byte main bundle. All 29 also matched the shipped table in `20270101T070204429Z-91044-03xai5`. The current source-cut check passed at App channel 29 and the isolated stager passed. The native release stayed queued under host memory pressure and Pages certification still needs a fresh candidate.

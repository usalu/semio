# Sourcing prototype wasm sections

The active prototype Sourcing module's linked core wasm is 307,028,687 bytes. A bounded section walk verified its Wasm magic, version, section lengths and exact file boundary without decoding code or buffering large sections. Code accounts for 287,177,305 bytes (93.5%). Data accounts for 17,942,576 bytes (5.8%), the element section for 956,290 bytes (0.31%), and the function section for 774,920 bytes (0.25%). The only custom section is `producers`, occupying 94 bytes including its section header. Its two tiny adapter modules are 1,165 and 524 bytes.

This explains why stripping custom sections would make no material difference to current startup. The measured core is a prototype artifact. No released browser transfer or execution speed was established by this section inventory. The compression checks were measured on separate activated extension modules, not on this 307 MB core.


## Full-size streaming compression

A complete streaming pass over the receipt-qualified host module produced 57,694,064 gzip bytes at zlib level 1, 81.2% fewer than the 307,028,687 original bytes. It took 1630 ms wall time and 1485 ms process CPU including incremental SHA-256. The raw SHA-256 matched the transpile receipt `ed154145f5354362d1ab7be584cd34d589a7018f4c49ac918ca759e8f4fa90f9`, and size, inode and mtime were unchanged across the read. The run did not retain a compressed file or measure a browser or network.

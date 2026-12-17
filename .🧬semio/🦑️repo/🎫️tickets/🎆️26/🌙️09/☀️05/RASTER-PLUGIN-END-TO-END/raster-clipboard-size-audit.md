# Raster Clipboard Size Audit

The workspace clipboard fragment wire limit is 6,307,840 bytes, including 16,384 bytes reserved for metadata. Raster conservatively reserves five wire bytes per numeric PNG byte, leaving at most 1,258,291 PNG bytes; paste applies the same cap. The retained PNG encoder currently uses stored Deflate and rejects by its exact uncompressed-size estimate before writing: 512 × 512 is 1,050,436 bytes and fits, 560 × 560 is 1,256,558 and fits, 561 × 561 is 1,261,048 and fails, and 1024 × 1024 is 4,200,516 and fails regardless of content. Sources: kernel clipboard constants, Raster clipboard `📏️wire/🦀️.rs`, `✂️copy/🦀️.rs`, `📌️paste/🦀️.rs`, and pixels PNG `✍️encode/🎟️work/🦀️.rs`.

The first-party `RetainedDeflateEncoder` in framework `🗜️deflate/🛫️encode/⏳️cursor/🦀️.rs` offers incremental fixed-Huffman LZ77 with funded paged history and closure, but produces raw RFC 1951 Deflate, not a complete zlib or PNG stream. No existing drop-in retained compressed PNG encoder was found. A bounded producer can wrap that compressor in RFC 1950 and PNG IDAT framing with Adler32 and CRC, enforce actual compressed output and cancellation/retirement grants, and preserve the existing clipboard protocol and dependencies. Compressible images can then fit substantially larger selections; incompressible images still require a clear bounded refusal. Test with an independent PNG decoder, exact alpha, tiny grants, cancellation and incompressible near-limit cases. This is a feasible composition, not verified integration or a performance claim.

## Cancellation frontier of the stored encoder

Source proof: stored `PngEncodeWork` reserves its entire calculated output in one `Vec<u8>` before encoding. A 512×512 RGBA image requires 1,050,436 bytes, greater than the mounted interactive close grant of 1,048,576 bytes. The general Vec retirement cursor first discards logical items, then quotes `capacity * size_of::<T>()` as one release; no grant smaller than the original backing can retire it. Thus cancellation after output allocation but before output transfer can strand the encoded output owner. The normal shared-turn release share is smaller still. This follows directly from the producer, cursor, and mounted policy; it has not yet been measured in a focused native cancellation test. A falsifiable test reserves a 512² encoder with a capacity grant at least the encoded output, cancels after allocation, then drives close with a 1,048,576-byte release grant and checks the quoted release and terminal state; a 511² control should fit the same absolute release grant. Do not infer this failure for a completed output already transferred to another owner without tracing that owner separately.

## Compressed producer prototype

An unwired `📋️clipboard/🗜️compressed/🦀️.rs` accepts caller-owned filter-0 input bytes, stages raw Deflate into separately retired 4096-byte pages and frames PNG after exact length is known. Its final Vec uses the existing checked exact-backing allocator and is bounded by the caller-supplied wire and mounted release ceilings. Production and staged test code typechecked together under Rust edition 2021 using real wasm metadata in 20261213T103834378Z-94690-pyjq98; the tests have not run. This remains an experimental helper and is not ready to integrate. The separate Node zlib + Sharp reference checked exact 1024² RGBA in 20261213T102804486Z-87850-28cy06 (22,202 bytes); this is not a test of the retained Rust producer. Remaining work: connect and batch the borrowed scanline producer, derive the final Vec ceiling from the actual mounted close quote, independently decode actual Rust output with Sharp, exercise denied/tiny grants and cancellation at every owner frontier, verify incompressible size refusal, and measure realistic timing.


## Staged runtime fixtures

Ticket-local clipboard-compression-cases.json and clipboard-compression-cases.rs define asymmetric 7×5 and 1024² RGBA cases, a denied allocation test, and funded retirement after partial input. clipboard-compression-oracle.ts checks every decoded RGBA byte and dimensions using Sharp. The Rust fixture and actual producer passed wasm32-wasip2 metadata typechecking in 20261213T105012376Z-2805-qvh9x2; the Rust producer has not yet run. The oracle itself passed against independently generated Sharp PNGs in 20261213T104953182Z-2616-6gc54r, which validates the oracle but is not producer evidence. Native execution is blocked: the cached deflate artifact requires value crate hash 805944d09ceb80eead5be2defee3854e, absent from the three available native value artifacts (run 20261213T104717482Z-576-zwzaew). Existing native-transpile and wasm artifacts may enable a small preview2 component after the active component link completes.


## Actual Wasm prototype results

The initial startup failure came from an invalid test copy grant of 4096 against a 4109-byte admitted first frontier, not a proven compressor defect. With 8192 copy bytes and 254 work units, the next test exposed a real logical-capacity error: PagedBytes<4096> limits the entire sequence to 4096 bytes, rather than selecting a 4096-byte page size. The unwired output now uses an 8 MiB logical cap further bounded by the actual caller limit.

The actual Rust producer compiled to a wasm32-wasip2 test component and produced 7×5 and 1024² PNGs in 20261213T110011903Z-9741-ygk7yr. The outputs were 205 and 113997 bytes respectively. Sharp independently checked dimensions and every RGBA byte in 20261213T110021743Z-9908-gutca0. A partially consumed input cancelled and retired under 254-work turns in 20261213T110029796Z-9982-d2rd42; a tiny-output-cap refusal followed by retirement passed in 20261213T110042553Z-10098-y1c4ai. These tests use direct input bytes and a fixture effect source, not the projected adapter or mounted interactive context; admission under the actual mounted contract and integration remain unproven.


## Projected end-to-end fixture

Ticket-local clipboard-projected-cases.rs ran the real borrowed scanline projection, bounded batching, Deflate and PNG producer together in wasm32-wasip2 under 254-work effect turns. For a live source slice and full rectangles, exact 7×5 and 1024² output and a partial-run cancellation/retirement all passed in 20261213T110206536Z-11013-saczkg; Sharp verified dimensions and every RGBA byte in 20261213T110214560Z-11108-82fn2m. This covered no sparse selection spans and did not exercise the mounted original-caller lifecycle. The projected path remains unwired.


## Adaptive 512² screening

Current CopyImageWork selects the projected compressed path when the stored PNG would exceed 512 KiB, so a 512² crop does not use the older stored-encoder estimate. A full 512² crop supplies 1,049,088 filter-0 bytes. ProjectedClipboardPng batches up to 512 transitions within each retained effect and actual work grant; each input byte requires a scanline step and a compressor step, in addition to matcher, output framing and retirement steps. Sparse selections scan their bounding rectangle and additionally observe selection ranks; output size and matching work are content-dependent.

The actual current projected producer at a 254-unit effect grant produced a 512² patterned full-coverage PNG of 33,862 bytes, with Sharp verifying every RGBA byte in 20261213T112642377Z-26806-0sj0co. Run 20261213T112634069Z-26713-51vg2u took 2.838 seconds for its combined 7×5, 512², 1024², and partial-cancellation cases; that direct Wasm measurement does not predict React, clipboard serialization or OS latency. Sparse selection spans, incompressible content, and public end-to-end timings remain unmeasured.

## Public 512² Clipboard Check

Headed normal React 6181 run `20261213T113914854Z-38714-0q4gsr` imported a 6,402-byte Sharp PNG fixture in a full 512² document. The public Copy command produced 14,739 bytes. Independent Sharp decode matched all 1,048,576 RGBA bytes, with 906 ms elapsed from Copy submission to captured and verified output. The earlier browser attempt never submitted Copy because its generated input exceeded the browser harness’s diagnostic import threshold. The successful fixture uses a different 8×8 tile palette.

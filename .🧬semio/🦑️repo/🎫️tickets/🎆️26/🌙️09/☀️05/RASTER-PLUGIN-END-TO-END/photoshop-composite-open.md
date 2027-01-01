# Photoshop composite-only natural Open

The natural-file source classifies a Photoshop document without semantic layer records as a composite and returns custody of the original bytes. The Open cursor now routes that owner through the existing incremental Raster image decoder and candidate builder, privately constructs a standard asset and single pixel-layer mutation, and applies both through the existing private snapshot worker. It refuses image dimensions that would require the import builder's resizing path, preserving the document canvas extent. The decoder, candidate, construction admission and source remain subject to the original funded retirement sequence.

The Rust acceptance source uses the existing independently produced ImageIO RGB8 Photoshop fixture (5 × 3, no layer records) and checks that Open produces a single layer and asset with the independently specified ImageIO RGB values. A separate cancellation case exercises funded cleanup after partial work. A targeted managed repository test has been submitted; its result is not yet known. This source-level fixture and uncompleted managed run do not establish native compilation, executed pixel equality, PSB behavior, or mounted UI proof.


RGB16 support is now implemented in the existing owned raw, PackBits, ZIP and predicted ZIP composite codecs. Samples are converted from big-endian unsigned 16-bit to RGBA8 with integer rounding; ZIP prediction retains the preceding 16-bit sample across turns and resets it at each row. The additional ingress acceptance source compares the complete PSB RLE and ZIP and PSD predicted ZIP pixel planes against the independent fixture JSON, checks ImageIO raw, and exercises a fourth alpha plane. Natural Open also has an RGB16 PSB composite acceptance case. These new cases have not yet produced a native result.

The initial targeted natural Open managed test timed out after 300 seconds without a verdict. A separate targeted RGB16 ingress managed run was submitted. An earlier stdio suite pass reported by the coordinator predates these codec changes and does not verify them.

An independent Node system-zlib decompression of the PSB ZIP and PSD predicted-ZIP fixtures, followed by the documented 16-bit row carry, matched every sample in their fixture JSON. This checks the expected planes and carry law, not the Rust implementation or its funded lifecycle.

The bounded composite codecs deliberately accept RGB with three or four channels at 8 or 16 bits. Other colour modes, bit depths and compression codes retain typed refusal. Images requiring the image builder's fitted resize are refused rather than silently changing the canvas.

The PSB RGB16 RLE fixture was also independently unpacked row by row and matches every byte in its JSON planes. This validates fixture interpretation only.

The predicted-ZIP acceptance case also asks the existing ingress to decode with a one-item grant, exercising state across small turns in the authored test. No result from that test is yet available.

The later targeted RGB16 ingress managed test also timed out after 300 seconds without a verdict. Capacity reported multiple queued Cargo requests. Native compilation and execution remain unverified; no test success is inferred from either timeout.

The repository blocker-report tool was called for the native-test queue; it failed with `blocker.store: corrupt event log: g1-server staged append size`.

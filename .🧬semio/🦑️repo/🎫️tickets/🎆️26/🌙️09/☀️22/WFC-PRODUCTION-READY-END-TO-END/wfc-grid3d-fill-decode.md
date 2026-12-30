# Grid3D preview cell decode

Fill previews and completed parts decode the same authored unpadded cell code string. The decoder previously scanned the 64-byte alphabet for each incoming symbol. A 256-entry constant table generated from that alphabet gives one lookup per symbol and uses an invalid marker for other bytes. The field width, bit order, output values, short-input behavior and invalid-symbol refusal stay the same.

The language-neutral fixture covers all 64 alphabet symbols and five invalid examples, including multibyte input. Python's standard Base64 implementation independently confirmed the symbol values and invalid examples (`20261229T142402988Z-96720-8hls26`). The existing Rust fill test file now decodes that same fixture through the actual owner. Native test execution and end-to-end timing are pending. The active release snapshot `27bedc327f906e55d34cd29cc1ef2361a8236d403dfb0d1c083f166e2bb0d59a` predates the lookup change.

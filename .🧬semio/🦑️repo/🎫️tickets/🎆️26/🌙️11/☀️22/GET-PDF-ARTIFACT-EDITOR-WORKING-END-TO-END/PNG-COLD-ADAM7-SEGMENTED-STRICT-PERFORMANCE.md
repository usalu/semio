# Cold Adam7 segmented IDAT: strictness and performance

The proposed cold-only source traverses the CRC-validated IDAT chunks without concatenating compressed bytes. It shares the existing inflate and unfilter core. A strict segmented zlib reader rejects whole unused bytes between the final DEFLATE block and Adler-32 while accepting unused bits in the last consumed byte. The existing contiguous helper keeps its permissive surplus-byte behavior. Current regular streamed PNG also rejects whole surplus bytes. The old cold route accepts them. Python zlib independently rejects the constructed surplus stream and accepts the exact stream with six nonzero padding bits.

The language-neutral cases in png-cold-adam7-idat-strict-cases.json cover 45 independently encoded images and fragmentation patterns, including empty IDAT chunks, one-short pixel admission for every image, five corrupt or truncated cases, explicit padding, surplus, and the unchanged contiguous helper. Pillow provides expected RGBA; Python zlib independently checks input integrity and exact end consumption. Native and pinned Wasip2 metadata runs passed for dynamic and generic variants (20261228T175034027Z-29894-907t4y). Actual Jco/WASI runtime passed all 45 and the negative cases for dynamic, generic, and specialized variants (20261228T175050118Z-31038-cxwlje and 20261228T175154475Z-33673-xqdzhx). These are extracted actual decoder cores, not linked application tests.

For a 4,959-byte compressed fixture split over 4,961 IDAT chunks, the native old compressed Vec reached 8,192 bytes capacity, while the segmented reader allocated no owned compressed buffer. Both still allocated 196,608 bytes for chunk descriptors; the descriptor collection remains proportional to chunk count. On WASI the corresponding descriptor capacity was 98,304 bytes. No paid retained-source effect or resource-accounting behavior is established by these cold tests.

The independently generated 768×512 Adam7 RGBA8 benchmark contains 1,572,864 RGBA bytes, 1,573,824 raw scanline bytes, and 1,569,236 compressed bytes. Ten samples per mode alternate baseline and candidate order after warmup. These are native extracted-core microbenchmarks on one host, not application or Wasm performance measurements:

| Reader | Whole decode baseline → candidate | Contiguous inflate baseline → candidate | Run |
| --- | --- | --- | --- |
| Dynamic ByteSource | 12.02 → 14.21 ms (+18%) | 6.24 → 8.80 ms (+41%) | 20261228T174849236Z-25208-r5h594 |
| Generic ByteSource | 12.24 → 14.68 ms (+20%) | 6.48 → 9.04 ms (+40%) | 20261228T175050118Z-31038-cxwlje |
| Generic plus specialized contiguous slice | 12.52 → 15.11 ms (+21%) | 6.57 → 7.51 ms (+14%) | 20261228T175154475Z-33673-xqdzhx |

Pillow verifies the complete decoded pixels, and Python zlib verifies the inflate reference. The specialized slice reduces but does not remove the bulk regression. The segmented path itself remains slower in this representative fixture. Keep all variants ticket-only; do not mount until a shared reader can avoid this regression and the linked application behavior is verified. Full Cargo and browser builds were not run.

Reproduce using png-cold-adam7-idat-strict.py, png-cold-adam7-idat-monomorph.py, or png-cold-adam7-idat-specialized.py with --run; the matching -wasi.py and -bench.py scripts run runtime and timing checks. Generated patches are ticket-local and are not mounted.

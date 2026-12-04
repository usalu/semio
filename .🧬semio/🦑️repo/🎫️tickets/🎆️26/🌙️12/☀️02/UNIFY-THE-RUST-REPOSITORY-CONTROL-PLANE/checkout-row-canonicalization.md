# Checkout Row Canonicalization

The checkout snapshot computes each path's UTF-8 sort key once. Capture sorts the rows once and uses that order for both the sealed row file and the returned snapshot. The standalone row formatter still accepts unordered inputs and leaves their order intact.

## Canonical order and capture

The language-neutral fixture covers combining forms, private-use and replacement characters in the BMP, supplementary characters, variation selectors and ASCII prefixes. Python's UTF-8 byte sorting reproduced the exact mixed file and link row text and digest. A physical six-file capture exposed two canonical sorts in the previous source and one in the current source. Returned rows, the on-disk row file and the standalone formatter agreed. The maintained Bun 1.4.2 test passed from a physical closure with five assertions. [Physical regression](verify-checkout-rows-order.mjs)

## Retained checkout benchmark

The registered release's retained cut `c1cb3be21f14` provided 173,374 rows and 43,483,308 bytes of canonical text. Every run emitted the retained bytes with SHA-256 `c1cb3be21f14a5d0e660d9121f01ec1cc7eae11f36586e4f436aea7d39cb2d18`.

| Five runs, milliseconds | Samples | Median |
| --- | --- | ---: |
| Recorded prior run | 129.5, 109.1, 107.6, 107.1, 111.4 | 109.1 |
| Prior encoder, interleaved replay | 129.1, 109.8, 113.9, 109.7, 108.5 | 109.8 |
| Current encoder, interleaved replay | 76.4, 75.8, 74.4, 75.7, 73.4 | 75.7 |

The current median was 31.1% lower than the paired prior median for the standalone formatter. The capture also removes a separate sort, whose end-to-end wall-clock effect was not measured. The paired run alternated encoder order in Node 24.15.0 and loaded the changed source and its 58-file physical closure. The measured current owner SHA-256 was `6b31c8919bb49506b65d8bc1e164c3eed6eeb2b3465049d7f279aaf2df4a5120`. [Measurement driver](measure-checkout-rows-closure.py)

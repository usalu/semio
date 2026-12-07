# Space blob HTTP streaming

The authenticated Space blob GET now emits the DB's retained pages as individual HTTP body chunks. It sets the length from the opened source and copies at most one 16 KiB page per chunk. The previous response first allocated a contiguous buffer for the entire blob. Empty results close immediately. A complete stream returns its retained DB pages before handing out the final data chunk. If the connection drops early, the DbIoPages owner enters the existing lost-owner return path.

Four neutral cases cover empty content, exactly one page, a one-byte tail and three pages. An independent Python hashlib and slicing check reproduced the four byte digests and frame boundaries. The native test drives Axum's actual body stream over DB page results and is still pending. The scoped whitespace check passed.

The DB adapter still admits up to a 1 MiB result as retained pages before this HTTP step. Package still needs the source owner that verifies an authenticated document revision and link, holds one immutable blob through export, and lends its pages under the original operation. The endpoint remains scoped to the existing Space blob policy.

## Address verification

Space blob uploads now validate their requested BLAKE3 address before invoking the payload store. Previously a mismatched request could return a bad-request result after storing the bytes under their computed address. Downloads now verify the exact retained pages against the addressed BLAKE3 digest before constructing the response. Both checks yield after each page and retain the pagewise HTTP body.

An independent noble BLAKE3 check passed four extents and distinguished two final-byte corruptions. The native fixture checks that the upload gate and response constructor refuse those corruptions through their own typed failures. Native execution and the registered Package provider are still pending. This change verifies content for an already authorized Space blob read. The separate document-revision and link qualification remains required for the Package operation.

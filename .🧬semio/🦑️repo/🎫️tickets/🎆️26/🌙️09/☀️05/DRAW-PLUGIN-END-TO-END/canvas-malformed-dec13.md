# Canvas typed malformed content and local discard

Two private overlays apply in order to `wgpu-mounted-canvas-raster-jpeg-metadata-dec13.zip`:

- `canvas-content-discard-dec13.guarded.patch`: SHA-256 `f3eadbd295d2bbb218d61ada22584648132aa4763ec0dbeab145025172942b3c`.
- `canvas-malformed-on-discard-dec13.guarded.patch`: SHA-256 `1fe17d1b3da5f8a5fca6d1ca3c1b20cc39a3838b4d03eaf4c08d630be458af07`.

| Owner | Archive SHA-256 | Final SHA-256 |
| --- | --- | --- |
| PNG decoder | `bd3bf183cb7a02c40c33a0eafb335a73f60c0b34bb074f5a043440c6750eed60` | `5bb0a8d8df02bbf2c4a4c0a5ee15ae5227345037f2b6708077b15705ae328ea8` |
| JPEG decoder | `ff7f8df80ff330ce4cf5c028d67fd440cffe766e7a15f4c65a8307f1c3c644a1` | `4c1e8211d3e63f9f3441292eb58eb1995e3c0cba93002a00f3a618d605ff8245` |
| Image decoder | `519877db0405578df27ce1d9706030e72569d725f0a9103b448dfa6a89bcc717` | `ca198028c8347d7821c305e2b06006fbbf0153ce5b95701db13798d212bf8bfa` |
| Prepared reservation | `d1f398ef55694f4e73c9cadf294215bb2114edd3197efc497fc7f6f46513d306` | `790ae768943c8e2d741e592a9b6d24508441d7026b24d53a62bccf79c9af8b14` |
| Canvas packet | `ed8e6b084784f34806fa93fb9fa20c86d4cc75ff503c882cf92101873aa801a3` | `558cb15998866a40a8d52d9cf69b97dc9ffe6a5eb06cb31919e4e7f8d3ef3498` |

Audited malformed PNG and JPEG checks now construct explicit codec `Content` variants; the image decoder propagates them into `ImageDecodeError::Content`, and the frame conversion records `CanvasRasterFailureKind::Content` only after a reconciled turn. Ambiguous source, DEFLATE, allocation, Work, ownership and ledger failures stay infrastructure. This is intentionally a conservative subset of malformed cases; it does not infer a class from reason strings at runtime. Unsupported JPEG remains infrastructure while the current Canvas MIME gate refuses that route.

`failed_content_key()` borrows the exact active key. Before reservation it is owned by the request; after reservation it is borrowed from the new `PreparedRasterReservation::key()` accessor. The first overlay alone does not include that later key fix and must not be used alone for codec failures. The consumer must finish its funded suppression while borrowing the key, then call `begin_discard_content()`, which only flips an inline flag. `discarding_content()` exposes this state; `next_demand` and `next_turn_work` quote the existing close path, and `discard_content_step` retires only that conversion. Successful reaping returns `Pending(progress)`, clears its fault and resumes the untouched collector. Normal full close supersedes an in-progress discard.

Nine isolated native frame and decoder tests passed against actual staged decoder and prepared modules (run `20261213T200238063Z-14023-hy0ply`). A CRC-corrupt PNG between valid before/after requests produced a typed content fault, exposed its exact reservation-owned key, locally retired and preserved both valid raster outputs. A truncated JPEG was tested through actual `ImageDecodeJob::advance_one`, produced a typed content error and retired; it was not tested through the still-disabled Canvas JPEG MIME path. Tests also cover infrastructure refusal, normal close while discarding, paid retirement and valid PNG output. Mounted scheduler integration, full workspace compilation, broad malformed codec cases and binary-source typed error propagation remain unverified. No live product source or mounted consumer was edited.

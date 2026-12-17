# Binary source content classification

`canvas-binary-content-dec13.guarded.patch` is staged against `wgpu-mounted-canvas-raster-jpeg-admitted-dec13.zip`; patch SHA-256 is `1426432ba1e44d62d6c01baa02157cd5579fdaeedf41fd5a0d34bf9a49e0f4af`.

| Owner | Base SHA-256 | Staged SHA-256 |
| --- | --- | --- |
| Binary source | `008661fbab3c2bcf54190283658d58bb22a611085c95e35c8f35ea0a6bf8fb57` | `25d06ae3a65a3713be7e7aebe7e1704e2d2db5411725737ed7764b7831cdb783` |
| Image decoder | `ca198028c8347d7821c305e2b06006fbbf0153ce5b95701db13798d212bf8bfa` | `0f18a86622bfb2b17586143e261d19374cb0acf43d2793295e427e6b2be88d1e` |
| PNG decoder | `5bb0a8d8df02bbf2c4a4c0a5ee15ae5227345037f2b6708077b15705ae328ea8` | `a2046ed7d1eddc0fa4ecee197570cf87138a1c3025f14649ca16c09b2ddadc5a` |

Explicit malformed data-URL syntax, percent escapes, Base64 byte/quartet/length and short encoded source checks now produce `BinarySourceError::Content`; the managed image decoder propagates that typed variant while preserving the original one-turn receipt and marker reconciliation. No runtime message-string inference is used. Work/size limits, allocation, original-source identity and ownership failures remain infrastructure. Missing URL header is content; an otherwise unfinished header exceeding the 4,096-byte parser limit remains infrastructure. The PNG combined truncated-or-limit check is separated: a physically truncated chunk is content; exceeding configured chunk count is infrastructure.

Nine isolated native tests passed with actual admitted-stage frame, image, PNG and binary-source bodies (run `20261213T201111126Z-21277-04tl8x`). Six distinct malformed data URLs were processed consecutively between two valid rasters; each returned a reconciled content fault and exact key, was locally discarded and both siblings survived. Direct changed-identity, source Work limit and excessive-header cases stayed infrastructure. PNG truncated input and configured chunk-limit input produced distinct types, with controlled retirement after failure. The harness compiles extracted staged modules and a structural prepared-input fixture; it is not the mounted frame or a full workspace compilation. The new public error variant requires full-workspace exhaustiveness verification before composition.

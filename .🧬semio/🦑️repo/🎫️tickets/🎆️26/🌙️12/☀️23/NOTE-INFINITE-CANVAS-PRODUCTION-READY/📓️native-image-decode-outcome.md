# Native Ink image decode outcome

Source-only audit; no native execution or product edit. The current native missing-asset label detects absence of asset data. It does not distinguish an existing corrupt asset from pending upload.

## Exact owner and result

`🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🪣️packet-image-and-blend/🦀️.rs:80` calls `queue_canvas_image_upload_with` with PNG/JPEG source decoding, dimensions and a synchronous encoded image decoder. The typed result is `Result<String, RasterUploadRefusal>`: `Busy` is retryable pressure/retirement; `Invalid(&str)` is a source-specific terminal refusal, including malformed base64/dimensions, decoder failure, excessive source/pixel credits or an invalid raster key. The owning classification is `🎯️targets/🧊️wgpu/🧬️element-contracts/🦀️.rs:147`; admission, decode and refusal parking are in `🖌️canvas2d/🖼️scene-nodes-and-image-upload/🦀️.rs:312–400`. A returned `Ok(key)` means queued, not proof that the texture was presented. Refusal-ring admission can itself yield Busy while retirement/backpressure is present, so absence of an Invalid result is not proof of validity.

The actual Ink consumer `🖋️ink-canvas-render/🧩️ink-preview/🦀️.rs:520–538` immediately collapses either error to `false` in `ink_draw_asset`; its preview caller currently paints the same fallback on both. Returning a local outcome enum (missing, busy, invalid, queued) from this consumer is the direct native seam for a localized invalid-asset fallback, while retaining retry on Busy. Source refusal includes policy/key capacity errors as well as decode failure, so an unavailable label is more accurate than claiming all Invalid means corrupt image.

## Replacement and ownership

The upload texture key is `canvas-image:<surface_id>:<layer_id>`, where the preview uses host ID and block/preview-node key. It is **not** source-versioned: `source_identity` is passed to the reservation but the published key is built from surface/layer only. This key alone cannot safely identify an Invalid as belonging to current bytes. The separate plain UI-image resolver in `🗣️Interpreter/🎯️targets/🧊️wgpu/🖼️ui-image-loading/🦀️.rs:204–233` demonstrates source-sensitive behavior by pairing its ID with the complete source: only matching Invalid is suppressed, Busy is retried and a successful changed source clears refusal. It is a useful pattern, not an Ink-owned cache and not proof of resource lifetime handling for Ink.

The smallest first step is to consume the immediate typed result in the current paint with no retained failure cache: every paint evaluates the currently projected asset and a replacement naturally has its own synchronous result. That preserves Busy retry but may repeatedly decode a bad source. If caching is added, bind it to a bounded, collision-safe exact source identity including MIME/derived source, live host generation and the precise preview owner; invalidate on replacement and retirement. A fixed texture key or asset key alone is insufficient, and storing unbounded data URLs per block conflicts with bounded lifetimes. Queued old uploads and generation/retirement need separate presentation-order proof before claiming that replacement cannot briefly paint stale pixels.

## Focused proof seam

Existing `🎞️Scenes/🧪️tests/🔬️wgpu-raster-frame-cost/🦀️.rs:171–172` asserts a malformed PNG gives `Invalid`; it does not prove Ink fallback, replacement or presentation. A native mounted Ink test should supply malformed nonempty data, Busy followed by successful admission, and replacement with valid bytes for the same host/block/preview key; assert distinct localized state and subsequent paint, plus stale owner retirement and bounded decode retries. Decode once with an independent library for exact valid/invalid content. Test GPU presentation ordering separately from queue acceptance. None of these tests was run in this audit.

## Immediate typed outcome implementation

The native Ink model now carries Missing, Busy, Invalid and Queued through the image draw call. Both image blocks and widget image previews use the existing localized unavailable label for Missing/Invalid, and keep their prior pending fallback on Busy. No refusal is retained: the current projected source is offered each paint, so replacement is re-evaluated. No texture key or upload/presentation ordering changed. Invalid is an upload authority refusal and may include capacity or key policy as well as decode failure.

The adjacent neutral `🖼️states.json` and source Rust test cover exact English/German mapping and a successive invalid-to-queued source outcome. AJV/Lodash oracle passed six cases in run 20261228T094407038Z-16399-s65d91. Tree-sitter parsed both changed Rust files in run 20261228T094339564Z-13678-u96irx; the pre-change light source check intentionally failed in 20261228T094256093Z-9333-zzceyl. This is not a native red/green execution. The Rust test, real decoder admission, replacement with same layer, asynchronous texture presentation ordering and GPU lifetime remain uncompiled and untested until native capacity is available.

## Status helper consolidation

The typed `ink_asset_status` now maps all four states directly; the duplicate boolean status helper and its redundant unit test were removed. The shared neutral corpus keeps missing-to-queued and invalid-to-queued transitions in both locales, and the original source witness now checks the typed branches and both consumers against the catalog. Eight-case oracle passed 20261228T094559569Z-26564-13yfm0; original witness passed 20261228T094559572Z-26566-p07zoc; Rust parser passed 20261228T094559571Z-26565-zo28nj. These remain static/fixture checks, not a native compile or rendered-frame proof.

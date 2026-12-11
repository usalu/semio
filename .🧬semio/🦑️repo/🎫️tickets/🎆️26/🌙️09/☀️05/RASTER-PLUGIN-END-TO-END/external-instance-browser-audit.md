# External Instance Browser Audit

The prior c9 browser diagnostic log contains two instances of “A valid external Instance reference no longer exists.” The same diagnostic list immediately before them contains two groups of WebGPU invalid Texture, invalid TextureView, canvas_surface_blit command-buffer validation and Queue.Submit errors. The collector retained text without a source stack, so ordering alone does not establish whether the Instance messages originate in Chromium, component transport or teardown, nor that they caused the invalid texture. Searches of the product runtime and installed wgpu/vello Rust sources found no matching literal.

For a fresh browser run, record ordered console type and location, pageerror stack, GPUDevice uncapturederror and device.lost reason, with timing relative to page/browser close. Capture the earliest validation message rather than only the downstream invalid texture and blit chain. No browser or build was run in this audit.

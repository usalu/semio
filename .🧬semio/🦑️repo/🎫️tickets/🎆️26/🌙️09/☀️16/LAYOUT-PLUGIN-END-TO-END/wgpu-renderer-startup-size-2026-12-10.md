# WGPU Renderer Startup Artifact Size

The published prototype renderer with SHA-256 `2b857a272f1f94e278b39fc932e32189ac5e986a9e766a5703c18c2989f6c6cc` is 182,052,120 bytes. Direct section framing over the published Wasm recorded 99,859,172 bytes in the custom `name` section, 73,277,551 bytes in code and 8,331,486 bytes in data. Names account for about 54.9% of the raw browser artifact. The `target_features` and `producers` sections are both small.

The deployed-byte path remains the official renderer publication, whose exact current bytes are already queued for Chromium. The next size improvement should come through the existing wasm-bindgen owner and profile policy, with runtime and tool receipt verification. The local section inspection made no changes to the artifact.

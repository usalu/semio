# WGPU browser receipt and boot verification

The normal generation3d URL returned a valid same-worker admission receipt from the November 26 renderer. The receipt echoed the current JS operation, clock binding, absolute deadline, and fuel. The renderer then failed in the plugin-parse stage because the installed procedural manifest carries a localized label object and the old renderer expects a string. The current Rust manifest reads the localized label object.

The apparent receipt mismatch came from cleanup. Boot failed before the runtime had attached, then the original frame Source attempted a runtime-only close and read the preceding admission receipt after that attempt threw. The rejected close left the real plugin-parse error unpublished and the UI reported a boot timeout.

The frame Source now resolves the attached runtime before issuing a close turn and preserves the original native exception if receipt recovery also fails. The worker reports an existing fault even when cleanup fails. The UI retires that worker without treating the failed cleanup as an orderly close.

The browser package's exact source profile and named build inputs now include the new localized-label parser and its package manifest. The canonical package projection also points at the verified digest of the current checked-in catalog.

The JS regression failed before the fix and passed afterward. All four original-frame TS tests passed, as did type checking of the affected runtime sources. The complete package projection rendered seven artifacts from 508 exact inputs. The live Chromium probe against the normal URL with the newly rendered browser and worker JS and the older renderer reproduced the manifest error, saw it immediately in the structured fault, and verified worker termination.

The companion serve on port 6119 mounts the current browser bundles and the renderer bindings on the ordinary WGPU routes. Its three browser routes returned the same SHA-256 digests as the regenerated artifacts. The fallback on port 6118 remains available.

Before renderer staging, HTTP on port 6119 served procedural core `ef180ba2e451fe24f359c8de23289dd678d9ae97d61e9499a5fa3eef8f601f49` at 225252534 bytes and BRep core `9c740f8f66e8276df0723f4ffca6ec54918120df3f6335ab52d514734f6455c0` at 110518698 bytes. The companion accepts the same explicit requester and BRep evidence roots as the React diagnostic lane. The available BRep evidence candidate has digest `942565f2a2da069240c8f6b8d03d837c2551be1cf5707112e678b347ba49e726` at 73899720 bytes.

The managed renderer lane spent over an hour reaching 534 distinct packages. I copied 1.3 GiB of its build outputs and fingerprints to the ticket before cancelling that run. Direct Cargo resumed with the same pinned compiler and browser prototype flags in a private target. Cargo reused copied outputs and detected shared source changes through checksum freshness. The resulting current renderer and its separate component admission results are recorded in [WGPU browser component admission](📓️wgpu-current-component-admission.md).

The managed binding tool path was absent. The ticket-prepared Darwin ARM64 executable passed the tool registry's exact 0.2.129 version check after the archive's SHA-256 matched the [official immutable release](https://github.com/wasm-bindgen/wasm-bindgen/releases/tag/0.2.129).

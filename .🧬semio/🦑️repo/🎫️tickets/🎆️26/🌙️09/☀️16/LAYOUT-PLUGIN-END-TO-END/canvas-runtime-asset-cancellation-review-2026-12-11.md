# Canvas Runtime Asset Cancellation Seam

The WGPU `RendererBindings` includes the shared `RuntimeAssetBindings`; its production worker passes the owning boot signal through a two-argument fetch adapter. The page helper also forwards the signal. Existing one-argument test fetch callbacks are TypeScript-compatible and ignore the extra argument, but do not themselves model cancellation.

The Rust browser door receives all seven byte vectors together after the JavaScript installer has completed its pre-install abort check. A separate existing ownership defect is in `🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🦀️.rs:321–323`: it leaks each vector before the install-once and parse checks. A malformed font/icon set or repeated install therefore permanently leaks the input buffers, even though installation is refused or treated as already installed. This is not an abort-before-install leak; it is a Rust rejection/retry ownership issue. The browser door masks AlreadyInstalled as success.

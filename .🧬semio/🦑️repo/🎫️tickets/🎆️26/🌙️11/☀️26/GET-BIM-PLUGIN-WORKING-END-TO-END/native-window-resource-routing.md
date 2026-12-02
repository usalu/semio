# Native Window Resource Routing

The WGPU shell and its image requester now share the window resource action declared by the neutral schema. The action identifies the window, an exact live generation, the resource owner key, the canonical resource address, and the page. Page zero clears that address. The shell verifies the owner digest, mounted window, generation, and page extent before scheduling the corresponding body refresh. The same route can serve scene resources once the native reader is connected.

The dock scheduler records resource requests by mounted window. Closing a window or replacing its session retires those requests even after the engine refuses further actions from the old generation. Ordinary form pages and the resources of a still-mounted window sharing the same body keep their state. The shell regression covers both same-body close isolation and segment-switch coalescing.

The shared action publisher reserves the exact UTF-8 bytes for its action, field names, and string values. The previous 1,024-byte credit could permanently refuse a valid composite scene owner. The new round-trip fixture exercises a 512-byte window and a 1,028-byte owner. That fixture followed the integrated renderer check's first source capture and still needs its own compile receipt.

The generation check accepts the live presented and candidate owners and refuses zero, missing, stale, and closing windows. The engine regression exercises those conditions. The resource contract distinguishes canonical request addresses from page response keys and rejects zero, out-of-range, and noncanonical page keys. All three standalone Rust contract tests passed under an explicit 768 MiB machine grant. Scoped repository limits and Rust syntax parsing passed. The native shell builds and engine tests still require a compile receipt.

The held browser generation continues independently. It includes the earlier scene support marker and guest producer, while the native scene capability remains gated until reader publication and cancellation are wired.

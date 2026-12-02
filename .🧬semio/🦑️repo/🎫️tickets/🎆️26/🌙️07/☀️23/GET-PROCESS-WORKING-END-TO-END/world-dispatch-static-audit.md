# World Dispatch Static Audit

The shaded mesh handler maps the ray's triangle index through `meshData.faceIds` before calling `onComponentHover` or `onWorldPick`. For an interaction domain, both resolve the component via `world3dComponentInteractionTarget`. When `componentSource` is present this requires 64-character lowercase hexadecimal source handle and revision, and a unique nonzero decimal u64 component reference at the face group index. An invalid or missing reference resolves to no target: hover offers a null ID and select dispatches an empty target list. Selection rendering also requires exact round-trip through the same resolver.

This is a conditional failure path, not evidence that the Process scene has invalid source data. The live instance, mesh references, and action arguments must be checked to determine whether it applies. React can replace the inline mesh callbacks on rerender; tracing should wrap the current callback or the stable downstream dispatch boundary.

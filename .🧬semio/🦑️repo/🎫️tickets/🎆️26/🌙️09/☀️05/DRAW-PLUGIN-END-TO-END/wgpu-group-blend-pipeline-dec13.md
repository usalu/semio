# Held WGPU Group Blend Pipeline and Copy Pass

The draft patches target only the factory target resource file and world material and effect encoding file. The factory inserts bindings 0 and 1 as unfiltered textures, binding 2 as a 16-byte uniform, the exact ticket WGSL with SHA-256 e063d38524eb470a442796feb161aa5794834adea821f6fd83815007c4288403, and replacement blending into the caller supplied attachment format. The copy/pass method accepts an already-admitted scratch and parameters, copies the supplied actual parent, and renders to its view using Load/Store and the group scissor. It does not allocate or upload a uniform.

These pieces are unwired, uncompiled and untested as renderer integration. The caller must guarantee scratch is distinct from parent and group, admitted and retained until GPU completion, format and dimensions match the actual parent, the views are sRGB, the extent is the full attachment, the origin uniform is zero, and parameters are held for the submission. Scratch reuse is safe only with ordered submission. Do not wire non-normal rendering before these guards exist.

The current scalar owner writes a normal-group uniform and immediately submits the corresponding fresh command encoder; distinct same-depth submissions are ordered, so the existing owner is safe under that invariant. A future batched encoder must preserve command-specific parameters or use command-ordered uploads.

The parent shader oracle separately tested the shader; it does not establish integration correctness. Re-read both live files and verify unique anchors before applying patches. GPU budget, lifecycle, resize/session identity, real renderer readback and Rust compilation remain open.

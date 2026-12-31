# Smaller mounted-scene compilation-unit split

Two independent production owners can move to separate real Cargo units without rewriting the publication coordinator. Mounted `📐artboard-work/🦀️.rs` is 8,088 bytes and `🖼framing-work/🦀️.rs` is 4,230 bytes; both implement funded geometry framing, and their existing embedded tests move with them. Replace `use super::*` with explicit dependencies on the drawing snapshot/model, geometry, painted scene, and retained grant/progress types; expose their existing worker methods.

Mounted `📦owned-lane/🦀️.rs` is 11,721 bytes and its included `🧪️row-segments.rs` is 5,398 bytes. This retained UTF-8 lane owner has explicit external imports and no parent dependency; expose its existing owner and methods across the crate boundary, and preserve the mounted public reexports of `LaneView` and `LaneSegment`. Preserve its included tests and relative path. Register both Cargo units with workspace and repository infrastructure. The three source files total 24,039 bytes, plus 5,398 included test bytes; rerun `repo limits` on the actual extraction to confirm its accounting and target reduction. No build was run.

For comparison, candidate-assets and candidate-raster total 29,061 bytes but their original candidate-assets tests directly exercise sibling scene bindings and JSON projection (`🖼️candidate-assets/🦀️.rs:119–121`), requiring deliberate integration-test ownership and avoiding cyclic dependencies. The framing plus lane split has a smaller interface and retains those tests untouched.

## Implemented split review

The added `semio-s-artifact-draw-drawing-scene-canvas-output` package is a drawing workspace member and workspace dependency, and appears in the drawing Cargo lock. The moved artboard, framing, and lane tests now belong to that package; a focused mounted-package test does not execute them. Include the new package explicitly in the focused native test gate. The lane row-segments relative test path remains intact. Source review found no definite visibility or missing-dependency error; no compile was run.

## Implemented canvas output split

Artboard work, framing work, and the funded resource lane now live in the independent Draw canvas output crate. The mounted crate continues to own jobs, publication, and retirement. It still exposes the same lane view and segment types to its callers. The moved modules keep their original tests, including the row-segment digest and UTF-8 cases. The new crate is included in the Draw workspace and lockfile, and the release source policy requires its root and three implementation files.

- The original mounted test compilation unit was 283,116 bytes, over its 262,144-byte gate. After the split, `repo limits` exited successfully with 253,615 bytes and one near-limit warning. The three affected Cargo manifests and both crates were included in that gate.
- Locked offline Cargo manifest inspection confirmed the new workspace member, library root, and mounted dependency without a back-edge in `20261230T192543967Z-33685-h1lr4j`. Rust source and moved tests passed the independent syntax parser in `20261230T192448486Z-76321-tpwiaj`. The updated release source policy passed three tests in `20261230T192634529Z-87730-olgfai`.
- The eight original output tests were submitted together under `20261230T192512527Z-1968-vgfgqj`. The scheduler merged them into one queued build of that crate. The existing mounted integration run remained live under `20261230T182731975Z-49604-83w0iq`. Native compilation and execution remain pending.

The release producers, staging, acceptance, and promotion were confirmed live in `20261230T192609133Z-54233-gfuufy`. The Pages checkout still contains the preview.

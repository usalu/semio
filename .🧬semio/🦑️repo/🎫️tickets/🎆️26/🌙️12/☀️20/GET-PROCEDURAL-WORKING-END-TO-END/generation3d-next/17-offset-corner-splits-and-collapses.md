# 17 — offset corner splits and edge collapses

Apply after 07.

## What changed (`B/🛠️operations/↔️offset`)
- New `🔷️convex/🦀️.rs`: a convex planar solid whose corners split or edges run out is rebuilt as the intersection of its moved half-spaces (one face per job unit).
- Closed shell: new `ReshapedShellJob` / `ShellJob::Reshaped`. When walls meet (convex planar, box, complete sphere/torus/cone/cylinder) the solid comes back unchanged with `shell.no-cavity-left`.
- Offset that consumes the whole convex solid: new refusal `offset.solid-vanishes`.
- Typed report `offset.edges-added`, `offset.edges-removed`, `offset.faces-removed`, `shell.no-cavity-left` (EN/DE) via `OffsetSolidJob::adjustments()` / `ShellJob::adjustments()`.
- Fixtures `reshaped` (values confirmed with manifold-3d half-space trimming under node), Rust and TypeScript tests; `box-too-thick` and `cylinder-too-thick` moved from refusals to results.

## Refusals kept, and why
`offset.corner-splits` / `offset.edge-collapses` remain for: non-convex or curved-face solids (needs a general straight-skeleton/self-intersection removal, too large to do well here), open shells whose cavity changes topology but does not run out (rim correspondence), and draft.

## Open
Report not yet on the shared notice contract. Nothing compiled or run in Rust.

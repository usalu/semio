- **What it changes:** four locks in which outside packages change. No outside package gets another version. How: as in portion 13. Cargo accepts all four with `--locked`.

| Workspace | Package | Now | Proposed | Why |
|---|---|---|---|---|
| iso16757 | base64 | – | 0.22.1 | `semio-os-flow-mesh` needs it. Same version and checksum as in the hub's lock. |
| space home bridge, space bridge | taffy | 0.9.2 | – | Nothing of ours in the new lock asks for it any more; before, `semio-framework-ui-wgpu-layout` did. |
| the same two | grid | 1.0.1 | – | Came only with taffy. |
| forms bridge | 294 (wgpu, winit, vello, parley and what comes with them) | see `open-locks-2026-12-31.md` | – | The bridge's own manifest is unchanged since 5 November. What it depends on no longer reaches the renderer; 282 own packages (renderer, fonts) leave with them. |

- **Recommendation:** all four. A package that leaves a lock is one that Cargo finds nowhere below the manifests; a build cannot need it.
- **Large because old:** the two space bridges gain 476 and 525 own entries and lose 286 and 274; their locks had not followed for a long time.
- **Not run:** any build.

# Native Semantic Step Selectors

The semantic Step regression tests live in five artifact Cargo workspaces. Run from repository root with this template and the manifest directory and package shown below.

```text
repo cargo --store=shared --configuration=prototype --language=en -- test --manifest-path '✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/VARIANT/Cargo.toml' -j 1 -p PACKAGE --lib one_semantic_step_publishes_one_visible_turn -- --test-threads=1
```

| Manifest directory | Package |
| --- | --- |
| `🖼️bitmap` | `semio-s-artifact-wfc-bitmap-tests` |
| `🔲️grid2d` | `semio-s-artifact-wfc-grid2d-v1` |
| `◻️2d` | `semio-s-artifact-wfc-2d-tests` |
| `🧱️grid3d` | `semio-s-artifact-wfc-grid3d-tests` |
| `🧊️3d` | `semio-s-artifact-wfc-3d-tests` |

Require the filtered test to be counted and passed. A compiler check or Cargo success with zero selected tests supplies different evidence. The Bitmap command was started locally. The Grid 3D file is tracked separately through registered remote-only test-file preparation. No native Step verdict is available yet.

Local sessions now also own the Grid 2D, WFC 2D and WFC 3D filters. Their selected paths were reread before launch. The runner has not produced a verdict.

Current command handles are Bitmap 51236, Grid 2D 64379, WFC 2D 38994 and WFC 3D 19499. Grid 3D remote-only preparation is 81997. Bitmap has requested 3,614 MB through the repo capacity gate. The other three local commands report actor-type generation refreshing changed upstream descriptors.

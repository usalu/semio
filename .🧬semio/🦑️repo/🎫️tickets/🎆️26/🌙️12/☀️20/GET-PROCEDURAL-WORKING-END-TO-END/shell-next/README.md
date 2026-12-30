# Shell patches against the source copy `/Users/ueli/.l/3f08/c/194f6609cf16`

Apply from the root of a copy of the sources, in this order, with `patch -p1 -F0 < file`. The two are independent. No component rebuild.

| File | What it does | Tested (on the live tree, not on the copy) |
|---|---|---|
| `01-canvas2d-pinch-pan.patch` | TypeScript. The 2D drawing keeps pinch and pan (`touch-action: none`) instead of the browser zooming the page. The file has CRLF line endings, so has the patch. | `📐️Canvas2dHost/🧪️tests/🎯️drawing-surface` |
| `02-phone-finger-targets.patch` | CSS only (not TypeScript). Phones get the 44 px finger target tablets already had. | `📐️Layout/🧪️tests/🧩️component` (19 passed, real Chromium) |

Not patched:
- Documents (new, open, rename, delete) and saving in the browser do not exist in this copy. In the live tree they are `ShellHost/🗃️browser-documents` and `📁️folder/🌐️browser` (added 24 Dec), intertwined with other newer shell changes: re-capture the host sources, or let their author backport.
- Import refusal texts come from the components (`generation3d` import: English only).

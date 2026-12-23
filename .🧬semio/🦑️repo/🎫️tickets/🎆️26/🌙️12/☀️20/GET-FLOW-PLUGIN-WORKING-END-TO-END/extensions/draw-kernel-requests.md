# 🖍️ Draw → core: drawing kernel requests

The three functions (`path`, `transform`, `set_opacity`) and the defects below are answered by the source changes listed in `../drawing-kernel-fixes.md` (not compiled yet). How each defect reproduces on the kernel as it was, and where the draw crate checks it (`✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/🧪️tests`):

| Defect | Reproduction through `DrawingKernel` | Draw check |
|---|---|---|
| A group's fill, stroke, opacity and clip were ignored | `rect` → `circle` → `group` → `set_fill(group, red)` → `flatten_scene(group)`: every node has `fill: None` | case `draw.style.fill` on a `draw.group.merge` |
| `apply_clip` ignored the clip's transform and groups | `translate(rect(2,2,4,4), 100, 0)` as clip of `rect(0,0,10,10)`: `SceneNode.clip` stays at x 2..6; a group as clip gives an empty clip | case `draw.clip.apply` with a moved clip |
| `retain_sync` dropped the children of a live group | `group([a, b])` → `retain_drawing_handles(&[group])` → `flatten_scene(group)`: `MissingHandle` | test `a_retained_group_keeps_its_children` |
| SVG and PDF export ignored geometry and style | `translate(rect, 5, 0)` → `export_svg`: `<path>` has no `transform`; `export_pdf(circle)`: empty content stream (cubics dropped) | cases `draw.export.svg`, `draw.export.pdf` (signature and `<path`/text only) |

Host retention (source only, not compiled): see `../snapshot-and-host-source-findings.md`, "Drawing retention".

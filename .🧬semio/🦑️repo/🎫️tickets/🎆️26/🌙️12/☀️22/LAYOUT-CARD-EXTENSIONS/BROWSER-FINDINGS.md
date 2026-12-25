# 🧭️ What the first runs in the browser showed (25 December)

First run that opened: 04:42, component of 04:36 (150 MB optimized, 33 MB compressed), page 64 MB in 220 files.

| Finding | Cause | State |
|---|---|---|
| Canvas empty, font 404 | A static site shipped only three fixed package assets, not those a plugin declares | fixed in the site publication, tested |
| Press, drag, resize, page change refused | Layout never installed a presence preparation factory; `canvasPointerUp` was declared View | fixed, native tests added, not yet run |
| Preflight panel not drawn | Two findings of a parent page's story shared one row key | fixed, tests added |
| Small text overset | Every story used the line height of the first paragraph style | fixed in the paragraph engine, tests added |
| Text field does not open | Renderers read only the first metadata layer of a canvas | fixed, tests added |
| Slow typing ends the plugin | A cleanup step runs without its action (`original vector erased close requires its actual action`) | open, native test `canvas_text_typed_across_idle_pauses_paints_every_input` |
| PDF export never ends | The export job answers "more work" without progress | open, native test `every_layout_export_finishes_for_the_brochure` |
| Edit menu without clipboard, export list order, inspector order, title "No example" | declarations | fixed, not yet seen |

Works: start, brochure, live preview, selection, keyboard nudging, undo, local saving and reload, find, German, context menu, zoom.

## Building
- `frozen.sh` lays our sources and the shared fixes of `frozen-shared.txt` over `~/.lfz`; the cache cleaner deletes everything unknown below `~/.l`.
- A release build compiles from an immutable snapshot: every source change costs a full compile (about 25 minutes). Collect fixes first.
- The compiler image holds 11.5 GiB: clear lanes, runs and stages of older sources before a build.
- `.cache/b/p/m` is detached when idle; `frozen-component.sh` keeps it in use.
- Large native test programs need about 6 GB each to link: one package per run.

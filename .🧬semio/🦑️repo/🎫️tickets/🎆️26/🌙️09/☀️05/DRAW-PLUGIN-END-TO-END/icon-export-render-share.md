# Icon export render progress linkage

The Task Manager imports `ICON_EXPORT_RENDER_SHARE` and calls the five-argument `iconExportProgressText`, but the live IconRenderHost export module exposed neither the constant nor that argument. Its existing Task Manager component test fixes the value at 95% during packaging, and its IconRenderHost test fixes 1.5 of 2 work units at 71% in both languages. Restored `ICON_EXPORT_RENDER_SHARE = 0.95` and use the explicit locale with `Intl.NumberFormat` to report the same fraction in the progress text. The four-argument text still reports image counts, and packaging retains its existing labels.

Focused icon export tests went from 12/13 to 13/13 passing; the suite now also explicitly asserts the constant and full-render 95%. The full Draw linker was not rerun here.

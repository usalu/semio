# Pending picture helper recovery

The document-load effect imported an absent pending-picture helper. The restored owner attaches an EN/DE labeled image, progress and cancellation button to the matching scoped window body. The caller retains completion authority: `sent` updates progress while current, `drop` is idempotent, cancellation acts once while current, and owner/window retirement removes the stand-in. The helper does not attach to another window or accept a non-image data URL.

The language-neutral lifecycle fixture passed AJV and the SQLite oracle (20261228T071116688Z-75547-qqjhr8). Five focused DOM tests passed for progress, cancellation, drop, stale ownership and a different window (20261228T071116673Z-75546-2z1mw4). These tests do not establish an end-to-end file import or a full Vite release build.

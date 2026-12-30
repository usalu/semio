# Nest release audit, 2026-12-26

The later [production readiness report](📝️production-readiness-1226.md) records the browser smoke tests completed against the existing Pages build and the changes made after this audit.

The existing static output at `/Users/ueli/Documents/nest.semio-tech.com` was served locally on port 18743. HTTP requests to `/`, `/2d/`, and `/3d/` each returned 200 and `text/html`. This proves only that the entry pages are served, not that the application boots or works.

Computer-use browser discovery returned `No browser is available`. Consequently neither variant was opened, no solve or controls were exercised, and console errors were not observed in this audit. Release readiness remains unverified for the current build.

Earlier browser results are documented in `📝️nest-handover.md`: on 2026-12-24 the then-built site started solves in 2D and 3D and finalized with undo/redo; subsequent fixes were listed as not yet compiled. These historical results do not establish the behavior of the current sources or the current static output.

Source inspection identifies additional preview gaps:

- 2D `🖼️scene/🎨️paint/🦀️.rs` computes violation marks against the committed document even while a drag, rotation, or solver candidate is being previewed. Candidate outlines also omit holes and labels.
- 3D `👁️viewer/🖼️scene/🎨️paint/🦀️.rs` filters preview bodies against the committed document's loading sequence, and suppresses violation marks on previews. Mesh container edges are limited to 600 and annotations are truncated without prioritizing faults or selection.

Recheck both variants in a browser with the final rebuilt site: load examples, solve while inspecting live preview, finalize, undo/redo, drag/select, abort, and inspect console and failed network requests. Validate preview loading steps and overlap feedback in particular.

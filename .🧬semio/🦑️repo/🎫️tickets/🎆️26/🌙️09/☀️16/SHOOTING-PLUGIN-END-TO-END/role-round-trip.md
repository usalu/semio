# 🔁️ Editor, Viewer, Editor (2026-12-28)

Observed on the published build of 2026-12-25 (headless Chromium, 1440x900).

| Finding | Root cause | Fix | Where it stands |
| --- | --- | --- | --- |
| Viewer shows a speck | Viewer scene sent a default camera and no fit lane | Fit lane, `preserveCamera` camera, active asset only; orbit, zoom and pan stay with the host | Rust, needs compile and rebuilt site |
| Viewer has no drawing | No such window | `shooting-view-drawing` beside the scene; shot chooser is the framework `shots` selection; request builder shared as `shooting_drawing_window` | Rust, needs compile and rebuilt site |
| Notice after switching back | A background report of the new scene host (`registerSourceLayers`) is cancelled; the old build told every faulted completion | The live tree already tells no quiet or overtaken completion | Needs rebuilt site |
| Orbit lost | New editor instance starts on the default camera; the old build has no kept view | The live tree's kept view carries it; round-trip session added to its fixture | Needs rebuilt site |
| Panels closed | Dock panels survive; window panes (window options, utility bar) were component state | Pane folds kept per app in `WindowPaneStateStore` | TypeScript, needs rebuilt site |
| Active role button says there is no other view | One refusal for "already there" and "no sibling" | `roleSwitchRequestV1`: `none`, `switch`, `unavailable` | Surface-switch law: 8 passed |

Journey 11 of `site-journey.mjs` covers the round trip; it has not run against a build holding these changes.

Not done: export and copy from the viewer (needs view commands with retained job factories and proofs in Rust; optional in the request).

Proven (local runs): pane folds 5/5, kept view 21/21, surface-switch law 8/8. Not proven: TypeScript typecheck (no run finished), Rust compile and tests, journey 11.

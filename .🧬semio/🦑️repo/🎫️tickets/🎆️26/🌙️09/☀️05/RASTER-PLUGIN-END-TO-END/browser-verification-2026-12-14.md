# Raster Editor Browser Verification (2026-12-14)

Target: `@semio-tech/framework-os-dev:dev-raster-react-prototype`. Vite 7.3.7, served at `http://127.0.0.1:59265`, checked in the built-in browser. The component was rebuilt from the split editor crates; its report is at `.cache/b/r/m/components/runs/wvy48uj/r/report.md`.

| Check | Result |
|---|---|
| Load: plugins, Demo document, composite and navigator render | pass, no console errors |
| Brush stroke (Tool → Brush, colour `#2878dc`, size 24) | pass: the stroke renders in the composite and the navigator, and the "Editing image" status shows with progress and cancel in Tasks |
| Undo (Cmd+Z) | pass: the stroke is removed after re-render; "Rendering image" shows with Cancel |
| Redo (Cmd+Shift+Z) | pass: the stroke is back |
| Import PNG (Command → Transfer → Import PNG, a 64×64 generated PNG) | pass: an "Imported Image" pixel layer is added, centred |
| Import of an animated PNG (an `acTL` chunk injected) | pass: refused with "Animated PNG files are not supported. Choose a still PNG."; no layer added |
| Locale switch to Deutsch and back (Command → Language → Set Locale) | mostly pass; gaps below |
| Two clients | not testable on this target: no hub runs, and the status bar shows "Remote: detached" and "local only". A second tab opens an independent Demo document. This is covered by the Rust `two_raster_clients_*` tests. |

## Gaps (agent fixing; see `raster-i18n-gaps-fix-2026-12-14.md`)

- **German locale:** the layer tree root header "ARTIFACT" and the command group tab "Artifact" stay English. The panel button translates to "Dokument".
- **Default layer name:** "Imported Image" is not localized at creation.
- **APNG refusal accessibility:** the refusal banner is transient. Its accessible announcement still needs confirming.

## Method notes

The built-in browser can't drive the native file picker. The file input's `click` was captured in page JavaScript, and a generated PNG was assigned through `DataTransfer`, which runs the app's real change handler. The APNG was the same PNG with a valid `acTL` chunk (with CRC) inserted after `IHDR`.

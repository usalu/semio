# Read-only Note media and attachment previews

The Note viewer declares a composite canvas with editing disabled. Its web renderer now lets this surface use retained media controls and download attachments. Preview widgets, checkboxes and other mutations still use the existing edit capability. The generic inactive preview retains its inert presentation, and offscreen and far-zoom culling still control which previews mount.

The language-neutral media fixture specifies retained audio, video, attachment and edit behavior. The mounted regression validates the preview with Ajv, checks accessible media names with dom-accessibility-api, and verifies that a keyboard-focusable attachment button retrieves exactly the projected bytes without issuing a document action. The disabled Caption button cannot open a widget editor.

- Before the fix, the regression failed because the native player controls were absent. Run `20261228T043815282Z-9989-ofylfi`.
- After the fix, all nine mounted files passed, 135 tests in total. Run `20261228T043835665Z-11651-z2n6wl`.
- This run uses JSDOM and a download-port spy. Actual media decoding and saving through browser UI remain to be verified against a build from these sources.

A source-backed Chromium run confirmed actual WAV playback, a browser download containing the exact four retained bytes, and suppression of widget editing in the viewer. Run `20261228T044431589Z-43728-tlc9ph`, also documented in [Locked table preview](📓️locked-table-preview-audit.md). Native video decoding in the current source, Firefox and WebKit, and composition with the exact production WASI component remain separate verification.

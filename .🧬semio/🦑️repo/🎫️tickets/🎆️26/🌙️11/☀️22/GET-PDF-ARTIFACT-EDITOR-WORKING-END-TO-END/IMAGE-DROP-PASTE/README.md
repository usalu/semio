# 🛬️ Images dropped or pasted onto a PDF page (2026-12-23)

Prepared, applied nowhere. Rust not compiled, TypeScript not typechecked, nothing seen in a running app.

## Landing order

After the whole list in `PDF-EDITOR-PATCH-LANDING.md` (its step 6, `accepted-types.patch`, and `HOST-SUITES/LANDING.md`, which includes package A). All seven apply cleanly on copies after all landing patches (the layout seed script of `HOST-SUITES` step 11 was not part of the replay). `git apply` from the repository root, in this order:

| # | Patch | What | Needs |
| --- | --- | --- | --- |
| 7 | `command-reply-fault.patch` | command-bar notice | 6 (position only) |
| 8 | `media-intake-react.patch` | framework drop, paste, held file, clipboard marker | 6 |
| 9 | `media-intake-pdf.patch` | PDF declaration | 1, 6 |
| 10 | `wgpu-original-media-browser.patch` | Insert image in the wgpu browser build | 2, 5 |
| 11 | `wgpu-media-drop.patch` | wgpu drop at a point | 8, 9, 10 |
| 12 | `wgpu-browser-progress.patch` | progress and cancel in the wgpu browser build | 11 |
| 13 | `wgpu-native-media.patch` | native image paste, drop indicator and announcement, declared size limit | 12 |
| 14 | `repo dependencies lock` | see below | 11, 13 |

Refusal during a document import comes from `IMPORT-SAFETY/import-safety.patch`.

### What the lock step changes

Two manifests gain a dependency on a crate that is already a workspace member; only the `dependencies` lists of these two packages in the root `Cargo.lock` change. No new external crate, no new version.

| Manifest | Adds | Why |
| --- | --- | --- |
| `🎯️targets/🧊️wgpu/🖐️shell-pointer/📦️packages/🦀️rust/Cargo.toml` (patch 11) | `semio-renderer-wgpu-canvas2d-host` | the shell asks the painted canvases where a dropped or pasted file goes |
| `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🧭️hosting/📦️packages/🦀️rust/Cargo.toml` (patch 13) | `semio-framework-pixels`, Windows only | a clipboard bitmap (`CF_DIB`) is encoded as PNG by the repository's encoder |

## Design

No WIT, frame, effect or version change; nothing for `INTERFACE-BATCH.md`.

- A scene declares `mediaIntake` in a `meta` layer (accepted types; per region rectangle, action, file request, point map). Schema, labels and the fixture both hosts run: `…/🧱️elements/🛬️media-intake/`. `IMAGE_ACCEPT` is the only list.
- The host runs `insert-image` (natural size, centred on the point). The guest raises its usual `RequestFileOpen`; the held file goes where the dialog's file would. Types, limits, refusals, notices and undo step are the picker's.
- **Completion (read from the path, no timer).** The guest acknowledges the transfer's `complete` frame only once the Store publication has a result (`RawMediaPicker::poll`, `format_result`): accepted means published, refused means not. `pickOriginalMedia` therefore returns exactly when the file is in the document, and the next file follows at once. The mounted job's completion carries a new operation id, not the loan's, so it is not used.
- A refused or failed file never stops the next one. A refused action is known from the dispatch outcome. A 10 s bound remains only for an applied action that raises no file request.
- Surfaces dispatch with origin `gesture`, whose refusals are never shown; a drop dispatches with origin `user`.

## Clipboard

A copy writes `text/plain` (the object's text, else the fragment's label) and `text/html` carrying `data-semio-clipboard="<copy id>"` and `data-semio-document`. Custom `web …` formats exist only in Chromium, so they are not used; the paste event reads HTML in every browser without permission.

| State at paste | Result |
| --- | --- |
| marker is this tab's latest copy | the object |
| other or no marker, bitmap or image file | the image |
| other or no marker, text (also the same words, or another tab's copy) | the text |
| publishing was refused (no permission), or no paste event | the object |
| browser could only write plain text | the object while that text is still there, else what is there |

Limits: after a refused write, something copied elsewhere later still loses to the object. A second tab gets the text, not the object. For a shape or image the PDF's label is just `PDF`.

## Command-bar fault

Confirmed by reading: on a hub document `onCommand` passed the reply's `outcome` to a receipt and dropped `reason`. It is not forwarded either (`operationFaultRouteV1` answers `reply`), so the new notice is the only one. The local-plugin branch only logged faults missing from the app's catalog.

## wgpu

- **Browser build.** Insert image fails there today (read, not run): `originalMedia` is routed only off wasm, so the file is read as text and `import-local-image` gets no `page`. Patch 10 sends the bytes through the page's plugin bridge with the sender and exchange React uses. Patch 12 runs the transfer beside the shell's turns: task-manager row with accepted bytes and Cancel, "Import of … cancelled" afterwards, as in React.
- **Native drop.** winit 0.30 reports no position, so AppKit (`mouseLocationOutsideOfEventStream`) and user32 (`GetCursorPos`) are asked, also while dragging: outline and label over the page under the pointer, and a polite status node "Files inserted: n" afterwards. **Linux** reports no position: the outline marks the middle of the visible page part and the drop lands there; any dropped image goes to the last painted page view, other files open as before.
- **Native paste (macOS, Windows).** Ctrl/Cmd+V on an app whose canvas declares a size limit starts this executable once as a clipboard helper (`--native-clipboard-media <limit>`), collected on its own thread, 10 s at most. macOS: copied image files, `public.png`, `public.jpeg`, `public.tiff` converted by AppKit. Windows: copied files (`CF_HDROP`), `PNG`, `CF_DIBV5`/`CF_DIB`. An image goes to the paste target; too large or unreadable gives one notice in English or German; no image falls back to the ordinary paste. A copy replaces the whole clipboard, so an image found there is newer than the copied object.
- **Copies** of objects without text now publish the fragment's label in wgpu too, instead of an empty string.
- **Linux image paste is not done.** The existing reader is an X11 state machine that requests only `UTF8_STRING`, validates UTF-8 and feeds the text clipboard job (`🐧️linux-read`); Wayland has no reader. Smallest change: give `X11Transfer` a target (`image/png`) that skips the UTF-8 check, raise its limit for that target, and hand the bytes to `media_call` as the other systems do.

## Files

`media-intake-react`: new `🛬️media-intake/`, `📐️Canvas2dHost/🛬️media-drop/`; canvas host and scene, natural file drop, keyboard paste, clipboard activation, file-request effect, host effects, program dispatch. `command-reply-fault`: command bar and `🧾️reply-fault/`. `media-intake-pdf`: `admission.rs`, `picker-work.rs`, page `windows`, content-operations test. wgpu 10 to 13: `🐚️plugin-bridge`, program bridge entry, doc-open, docs, shell pointer, window actions, view panels, canvas paint and host, intake twin, winit app, native entrypoint, runtime apply, browser host; new `🏃️host/🖼️clipboard-media/`.

Crate limits after all patches (bytes of 262144, files of 32, active lines of 4000): shell-pointer 257443, 22, 3249 (**4.7 KB left**); shell-window-actions 229308, 21, 2796; ui hosting 206502, 23, 3403; shell-doc-open 201313, 23, 3011; program-bridge 187546, 15, 2417; canvas2d-host 37994, 3, 655; page panels 142488 of 524288.

## Test commands, smallest first

1. vitest or `bun test`: `🔎️command-bar/🔸️command/🧾️reply-fault/🧪️tests/🟦️.ts`
2. `bun test`: `🛬️media-intake/🧪️tests/🟦️.ts`; `🐚️plugin-bridge/🎞️original-media/🧪️tests/🟦️.ts`
3. vitest: `🛬️media-intake/🧪️tests/📋️paste/🟦️.ts`, `🧪️tests/🛬️natural-file-drop/🟦️.ts`
4. existing `🧪️tests/🪪️window-action-panel`, input funnel, Canvas2dHost, signed original-media suites
5. `sh T/gate-run.sh ts-typecheck-host sh T/HOST-SUITES/typecheck-host.sh`
6. Rust: `the_page_window_declares_every_shown_page_as_a_place_for_images` (`semio-s-artifact-stdio-pdf-page-editor-tests`); the media-intake tests (`semio-renderer-wgpu-canvas2d-host`, same fixture as React); `clipboard_media` tests (`semio-ui-wgpu-hosting`); `wgpu-chrome-parity-constants`; then native (macOS, Windows, Linux) and wasm builds of the wgpu renderer; then `semio-s-artifact-stdio-pdf-pdf17-registered-edit-tests`

Check that the framework's test config picks up the new test files.

Run here, on copies, with all seven patches: 61 tests of items 1 to 3 pass (vitest 4.1.12, one worker). The 7 existing clipboard laws of window-action-panel, extracted, passed against the changed module in the first round (before the random-id line changed to `getRandomValues`). Seen failing first: the intake, reply, delivery, progress/cancel and size-limit tests. No Rust test has ever run.

## Platform-dependent and untested

- All Rust. Riskiest: the AppKit calls (`🍎️.rs`, drop position), the Win32 calls (`🪟️.rs`, never built here on any system), the shell wiring.
- macOS: that winit delivers `HoveredFile` and runs `about_to_wait` during a drag; TIFF conversion of screenshots.
- Windows: `CF_DIB` variants beyond 24/32 bit uncompressed or standard masks are refused as unsupported.
- Linux: no image paste; no drop position. Wayland: to my knowledge winit 0.30 delivers no file drag and drop at all.
- Ctrl/Cmd+V is assumed to reach `dispatch_app_keybinding`; menu paste reads no images; with two page views the last painted one takes the paste.
- That a surface's `insert-image` dispatch raises the file request, in either host; the held file is matched by controller and file request, not by request id.
- Browsers: `data-semio-clipboard` surviving HTML sanitising, `clipboardData.files` for copied image files, `clipboard.write` after the guest round trip (Safari wants it inside the gesture).
- wgpu browser: that the frame transport passes `x`, `y` through; that no spawned job is needed before the `complete` acknowledgement; no drop indicator, no image paste (a pasted bitmap reaches only the ink editor).

## Seen on the way, not changed

The editor's declared image limit is `PNG_GRAPH_MAXIMUM_BYTES` = 512 KiB. Most screenshots are larger, so dropping or pasting one is refused as too large in every host, as the picker refuses it.

`import-notice.patch` compares a job fault's `operation` with the loan's `operationId`; the picker job runs under its own operation id, so the generic notice is likely never suppressed for it.

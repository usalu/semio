# Rich text editor paste portability

In the Note canvas rich-text editor, `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🗣️ink-editors/🟦️.tsx:170–175` intercepts every clipboard with a nonempty `text/html` flavor, prevents the browser paste and inserts only `text/plain`. This drops supported bold, italic and links when pasting formatted content from another application. If a clipboard has HTML but no plain-text flavor, it inserts an empty string and may replace the selection with nothing. The canvas-level import path has separate HTML handling (`📋️ink-transfer/🟦️.ts:193–209`); it is not the active contenteditable paste path. This is source-backed, not browser-observed.

A mounted regression should paste a neutral HTML/plain pair containing bold and a safe link into an active text editor, commit and assert the resulting paragraph runs preserve supported formatting and link; include HTML-only input and a selected range to ensure content is not silently erased, plus plain-only paste. A minimal fix needs an inert, bounded HTML-to-existing-paragraph conversion for only supported marks and validated links, inserted through the editor selection and existing commit/history path; it must retain text fallback and current size limits. Use an independent parser/oracle fixture for expected supported output. No product source, browser or build was changed.


## Implemented bounded rich paste

HTML paste is parsed in an inert template, bounded to 262,144 characters, 10,000 nodes and depth 64, and stripped of active/noncontent elements before conversion through the existing rich-text model and safe-link renderer. Consecutive top-level inline nodes share a paragraph. Only regenerated supported markup enters `insertHTML`, preserving the native editor command and selection path. HTML with no usable text does not replace a selection; an oversized or otherwise rejected HTML flavor falls back to nonempty plain text, while plain-only paste remains native.

The neutral ticket fixture, independent JSDOM DOMParser text/link oracle and AJV validation exercise bold and a safe link, script removal, HTML-only insertion, empty sanitized content without selection deletion, native plain-only handling, oversize fallback and unsafe-link removal. The original handler failed the corrected mounted test in `20261228T064201308Z-70431-k4zf17`; four focused tests passed in `20261228T064322462Z-77464-l38kt8`. The mounted test simulates `execCommand` selection insertion; real-browser clipboard, native undo and multi-paragraph normalization remain unverified. No browser, Rust build, release gate or Pages change was made.


## Source-backed Chromium clipboard probe

The ticket-only `🧪️rich-paste-browser.html`, `🧪️rich-paste-browser.tsx`, and `🧪️rich-paste-browser.mjs` start an isolated Vite server and import the actual editor. Chromium run `20261228T064451373Z-89127-o4htd5` demonstrated a trusted native clipboard paste into the selected middle character and a native undo returning to the original text, then exposed a multiline commit defect: browser DOM `aOne<br><strong>Two</strong>c<br>` became five paragraphs. A DOM-shaped mounted regression failed in `20261228T064513228Z-93431-8s9txp`. The converter now groups adjacent inline nodes and treats Chromium's trailing break as a placeholder; five focused tests passed in `20261228T064535053Z-98140-bifcgw`.

A fresh admitted Chromium run `20261228T064554384Z-2730-5tgf3n` passed selected-range splice, trusted paste event and actual keyboard undo, committed two paragraphs with the second's bold mark intact, and removed a JavaScript link target. It used isolated browser contexts and a loopback source fixture, not a rebuilt release or other browsers. A broad renderer check `20261228T064606714Z-5080-i3b3vx` passed 124 of 125 tests; its sole failure was a separately changing connector accessibility test. Reproduce with `SEMIO_LANGUAGE=en repo tools exec --light node -- <ticket>/🧪️rich-paste-browser.mjs`; the probe closes its own server and browser.


## Firefox and WebKit native clipboard

The source-backed probe now selects a single browser with `NOTE_PREVIEW_ENGINE=chromium|firefox|webkit` and uses the existing Firefox macOS isolated child-home handling. Chromium is explicitly granted clipboard permissions; Firefox and WebKit ran without explicit permission grants. All use the browser's real Clipboard API and keyboard shortcut; paste events were verified as trusted.

Firefox run `20261228T065045023Z-61536-faa18j` passed selected-range paste and native undo but exposed a second multiline commit defect: it nested the two inserted blocks inside the surrounding line, and the converter flattened them. A matching mounted regression failed in `20261228T065111776Z-67219-n22vo5`. The converter now preserves those nested paragraph boundaries; six focused cases passed in `20261228T065135993Z-72110-574mbn`. The existing rich-text marks and kinds round-trip case also passed in `20261228T065221119Z-81023-kl1clx` (other tests filtered).

Fresh sequential browser runs passed selected-range insertion, actual keyboard undo, two-paragraph commit with bold preserved, and unsafe-link removal: Firefox `20261228T065145119Z-73742-x0xf8q`, WebKit `20261228T065156551Z-76174-puii6x`, and Chromium `20261228T065211950Z-79253-jsk8zo`. These are source-backed component checks with shared WIP source, not a released build or a claim about all external clipboard formats.

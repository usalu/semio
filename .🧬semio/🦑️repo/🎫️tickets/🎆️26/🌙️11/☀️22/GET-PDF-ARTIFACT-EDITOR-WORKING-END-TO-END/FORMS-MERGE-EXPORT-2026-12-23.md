# Forms, annotations, merge/extract, protection, metadata, export (2026-12-23)

R = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base`, P = `R/✏️editor/🖼️page`.

## Status of verification
Passed (editor test run of ~04:50, `editor-tests-all.log`): carry_export form creation and fill, annotations with reply, Info→XMP, protected merge source.

Changed afterwards and **not run**:

| Failing test | Cause | Change |
|---|---|---|
| carry_export protection payload | the test read the payload as an array; it is an object | test fixed |
| carry_export text/SVG | the lopdf text helper needs an encrypted input | test encrypts a copy first |
| carry_export merge/extract | the test extracted page 3 where its expectation describes page 2 | test and fixture fixed |
| redaction keeps visible content | it looked for form XObject text in the page stream | form text is now looked for in the saved file |
| authoring annotations | fixture used `stamp` as the unknown kind; stamp is now supported | fixture uses `watermark`; zero-width rect still refused |
| authoring unicode fill | the oracle read UTF-16BE `/V` as UTF-8 | oracle decodes text strings |
| authoring inspector | new controls | fixture counts and en/de captions |
| registered_edit Info key rename | an empty PDF name is valid (ISO 32000-1 §7.3.5) and the corpus expects it | refusal removed in `R/🧬️schema/🧬️mutations` |

## 1 Forms
Create text, multiline, checkbox, radio, list, combo and push button fields with widget and appearance, placed by click or at the page centre; fill from the selected widget (checkbox/radio/list as ●/○ choice rows, not a toggle component; multiline as long text); appearances are regenerated.
Files: `P/✍️authoring`, `P/📄️document-edits`, `P/🔎️inspector`, `P/🔭️view`, `P/🧭️view-controls`.

## 2 Annotations
Highlight, underline, strike-out, squiggly with quads from the selected text object(s); note, free text, stamp by click; reply; comment text edit redraws free text and stamp; Comments window (`P/💬️comments`) with select and "Show page".

## 3 Merge and extract
`P/✍️authoring/🧳️carry`: outlines, named destinations (renamed on collision), page labels, attachments referenced by the pages (all listed ones when the whole source is inserted), optional content groups. A protected merge source takes the open-secret envelope and is otherwise refused with `natural-file.secret-rejected`.
In the browser shell a single picked file that the guest refuses as protected now raises the open-password prompt (masked, English and German, wrong-password message) and resends the open-secret envelope; the password is stored nowhere. The wgpu shell has no password prompt at all, so it cannot merge a protected file.
Limits: extract keeps XMP and info; optional content is carried whole whenever an imported page may use it; merged outlines are appended at the top level.

## 4 Protection
"Protect Document" dialog (algorithm, passwords, eight permissions) and "Remove protection"; passwords are swapped for a salted custody handle before the payload is built. Password fields are secret arguments: masked in React and wgpu (input, accessibility value, dumps, copy/cut blocked).
Trace: history rows keep no arguments, the input ledger keeps action names only. One leak was found and fixed: the React agent shell-state mirror published staged argument values.
Tests: `registered-edit` checks history, effects, events, snapshot, refusal and persisted pack for both passwords; `🛠️ShellHelpers/🧪️tests/🧪️secret-args` checks masking, mirror and retry envelope.

## 5 Info and XMP
Title, author, subject, keywords, creator, producer and both dates sync both ways, for the page actions and the Details pane through one function (`with_synchronized_metadata`). Limits: a packet without `</rdf:RDF>` is left unchanged; non-standard namespace prefixes are not recognised.

## 6 Export and print
Text, SVG and PNG (72, 150, 300 ppi) for one page, a page selection or the document (`P/📤️export`); buttons in the inspector section "Security and export". PNG comes from the page raster: text is drawn as word bars, gradients are averaged, dashes, blend modes and groups are ignored. PNG export runs in one step without progress or cancellation.
Print: `print-document` sends one SVG per page to the shell command `os.print-document`. The browser shell prints through a hidden frame (`🏛️ShellHost/🖨️print`); the wgpu shell refuses with a visible notice in English and German. Not tried in a real browser. SVG radial gradients are unverified.
SVG draws text as glyph outlines on purpose, so the drawing is exact without embedding fonts; an invisible `<text>` per text object lies over them so the words stay selectable, searchable and readable aloud. A test rasterises every printed page with resvg and compares the ink box with the one CoreGraphics paints for the same PDF page (`export-ink-oracle.py` in this folder, run once on macOS: One [20,91,41,99], Three [20,91,50,99] pt).

## Tests
`P/🧪️tests/🔬️unit/🧳️carry-export` (JSON fixture, checked with the lopdf oracle and the `png` reader).

## Not verifiable
`repo test-file`, `typecheck` and `exec` fail with "exact declared managed workspace generation path required" (blocker g1-m12-1258): no TypeScript in this work was run or type-checked.

## Run status, 2026-12-23 09:36 (supersedes the table at the top)

- Page editor suite, sources of 07:55: 159 passed, 3 failed. Two failures were wrong expectations in `carry-export` (ink measured in CSS px instead of points; SVG starts with the XML declaration), one is `navigation::search_and_listing_skip_what_the_view_hides` (not this work).
- The corrected `carry-export` tests have **not** run: `r2-pdf17-registered-edit-tests` holds the cargo gate and loops on "parent capacity grant is not in the ledger" (blocker g1-m12-1260).
- Authoring and registered-edit tests (`forms-gaps-final`), including the password-leak test: **not run**.
- TypeScript: neither run nor type-checked (blocker g1-m12-1258).

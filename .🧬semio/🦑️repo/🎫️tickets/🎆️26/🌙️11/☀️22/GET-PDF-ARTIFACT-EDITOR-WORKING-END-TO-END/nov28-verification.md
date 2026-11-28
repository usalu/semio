# PDF editor verification, November 28

## Verification status

| Path | Latest evidence |
| --- | --- |
| Local browser editor, November 27 component | English and German create, edit, save and reopen passed. Eight downloaded files passed strict pypdf parsing and MuPDF rendering. |
| Native descriptor | The current assembly matched both checked-in descriptor files byte for byte. |
| Native page editor | 79 tests passed before the latest font descriptor and page graphics changes. |
| Encrypted output | The registered editor opens protected files. Strict pypdf and MuPDF independently read and render current native exports under all four algorithms. Browser password journeys await the rebuilt guest. |
| Large-file edit | The rebuilt registered editor appended 1,055 bytes to the 65-page thesis. An independent reader passed 267 checks. MuPDF found the insertion at the requested point and all 64 untouched pages rendered identically. Current browser verification is pending. |
| WebAssembly | A viewer compiler process was terminated on the parallel build. A one-job retry is running with the warmed cache. |

## Verification record

The English browser session on the repaired local host saved a new 880-byte PDF. Poppler rendered “Hello World” near the top left of its first page. The German session saved a 902-byte PDF. Both sessions opened an existing two-page PDF and saved an incremental edit. The runs use the November 27 browser component.

The current-source descriptor build previously stopped while publishing shared snapshot edit notices. I qualified the error identifiers under `stdio.snapshot-edit` to satisfy the existing manifest schema, and updated producers, consumers, and shared fixtures together. The PDF page-editor test checks uniqueness, both languages and coverage of its own faults and the shared editing notice. The focused TypeScript edit, diagnostics and path cases passed 38/38, including the new Ajv manifest check. Two wider source-inspection tests still expect method signatures from an earlier version of the store preparation API.

The “Set Document Info” bulk edit now keeps omitted metadata and clears explicitly empty fields, including edits committed from an individual field. Its regression case sets title, author and subject, clears the author, and checks both neighbors.

The current source also uses the platform random source for AES file keys, salts and CBC initialization vectors. Generic exports encrypt an object stream as a unit, and the streaming writer retains the document identifier used during encryption in its trailer. The 24-test current native inferences suite passed, including authentication, metadata handling and randomized output. The export test read classic and compressed-object streams using each of the four algorithms.

The English and German browser baseline passed all 30 functional assertions. Four console checks failed in the first pass. A targeted rerun passed all 15 checks including those four. PyMuPDF and pypdf independently verified every one of the eight new browser outputs. See [the browser report](./🌐️pdf-browser-nov28.md).

The native descriptor subsequently found an orphaned cancellation proof for the PDF 1.7 subset editors' removed placeholder Insert Image action. Its generated command roster and proof roster now match those subsets' public actions. The general PDF editor retains its actual PNG picker.

The clipboard baseline reproduced a silent no-op on the old component. The current editor adds positioned text fragments and atomic page mutations for Cut and Paste. Browser and current-source registration verification remain in progress.

On a clean local browser data directory, the German content rail passed all 16 checks on the staged component. The run edited text, vectors, an image and fonts, undid and redid the edits, saved a PDF, checked it with independent readers, and reopened it.

A fresh browser run reproduced an unhandled GPU rejection from the text editor when switching to the viewer. The browser's adapter request returned null. The shared canvas now reports attachment failure to the text editor, which switches to its existing accessible text area. On the same headless Chromium, a subsequent run found the authored marker in that text area and observed zero unhandled rejections or page errors.

The freshly assembled descriptor contained 4,202,946 bytes of indented JSON. The catalog accepts up to 4,194,304 bytes per form. The native and browser descriptor emitters now use compact JSON if indentation would push an otherwise valid descriptor over the limit. The settled native pair is 1,809,753 JSON bytes and 901,641 packed bytes. The browser emitter produced an independently parsed equivalent value, and the committed inventory matched all 138 editor actions.

A stricter shell run waited for each role button to become active and the authored text to reappear. Mouse and keyboard role switching passed in both directions. The same run verified the Set Layout command and a live PDF actor in Tasks. All checks passed with zero unexpected console errors.

The current source renders selection outlines for all selected objects. The browser suite checks the outline pixels separately for both pieces of text, the rectangle, the line and the image. The November 27 guest failed the opened-document selection baseline, including a click on its labelled text-layer row. Its published canvas pointer command also lacks scene coordinates. Fresh-guest validation is tracked separately.

The general repository check expired at the infrastructure authorizers stage before reaching PDF. Targeted repository typechecks passed, including the latest five-file browser and descriptor check. The native codec and browser verification paths are recorded independently.

The current native encrypted-output interop test passed for all four algorithms with lopdf independently opening the output of the whole and streaming writers. All four browser descriptor contract tests passed, including a multibyte 4 MiB boundary test and comparison with JCO. Deterministically forcing GPU adapter acquisition to return null still displayed the authored document with zero unhandled rejections.

Additional baseline browser runs passed all six English and German Details title checks and all eleven German mesh-reference checks. The mesh run saved, reopened and saved again before independent inspection, then checked undo and redo in separate sessions. The notice recorder previously discarded repeat notifications for the same filename. It now records repeat openings and dismisses the prior notice before the chooser. German rotation, invalid inputs, rotated-page save/reopen, page dimensions, crop boxes and the undo PDF passed. The November 27 component still exported an incorrect transition direction and refused its own transition on reopen.

The English and German browser cancellation runs both passed. Each run identified the particular running Open task, cancelled it, saw its localized terminal notice, verified its task control disappeared, and confirmed the prior document title stayed intact. A second corrupt fixture with a Catalog pointing at a missing page tree exposed a prior-document replacement in the November 27 guest. The native importer now checks the reference during normal and bounded import. Fresh guest and native verification are in progress.

All eight baseline browser PDF downloads passed strict pypdf parsing, terminal startxref verification and page rendering in MuPDF. The draft-only set-page command is deliberately hidden from the Actions palette. Its acceptance assertion now checks the registered draft dispatch, stale-revision refusal, undo and redo through its native entry point.

Correction to the earlier mesh result: the original browser test submitted the fixture’s existing Decode values. Its green undo/redo checks did not demonstrate a change. The amended test changes four coordinates and asserts the full original and edited arrays independently. Its result is tracked separately.

Current-source native page-editor suite: **79 passed, zero failures**. It covers clipboard copy/cut/paste with positioned text, preservation of kerning on save/reopen, independent selection outlines and clearing the title without removing a neighboring metadata field. The test package directory was supplied for runtime fixture resolution.

The corrected mesh test passed **22/22** English and German checks, with changed Decode coordinates read independently after save and reopen and original coordinates verified after undo. An extended German annotation/form/resource sweep on the November 27 guest passed 85/101. The failed checks include stale widget values shadowing the parent field and missing font widths. The current source has a specific merged-widget regression. A new font reference scenario exposed a missing descriptor when assigning a real embedded program to an unembedded simple font. The editor now supplies that descriptor, taking metrics from the font program’s existing descriptor when available. The refreshed browser result is pending.

A second native assembly from current source passed the official committed descriptor test. Its 1,809,753-byte JSON and 901,641-byte packed descriptor were compared byte for byte with the checked-in pair.

The first new font-reference browser probe supplied the raw program digest. The admitted artifact identifier also hashes its kind and stream filters. That run cannot establish the positive font-reference behavior. The revised fixture uses an unfiltered TrueType stream and the matching artifact identifier. The missing descriptor was independently identified in the command and writer source.

Native fallback staging records the name, byte length and SHA-256 digest of every stripped WebAssembly component after executing its own descriptor. Source-tree and provenance fields in the host’s existing receipt originate from the managed build. The native fallback does not regenerate those two fields. Fresh-browser identification uses the measured component and browser-module digests.

The rerun of the German resource save showed how the missing widths arose. Supplying the complete numeric arguments allowed Execute and the saved PDF contained /FirstChar 32 and both 500-unit widths. The same run found the page-extra probe had reversed its key and value. The probe now submits Marker as the key and Yes as the value.

The 04:08 native binary opened, edited, saved and reopened the 65-page thesis. Its saved file contains the inserted Hello according to pypdf, but MuPDF traced the glyphs above the page at y=-14 despite the intended PDF point (72, 700). The browser large-file oracle now checks the actual cover geometry and pixels, plus identical content, text and rendering for every untouched page. A current-source insertion regression is under investigation.

The 21:13 registered native editor passed its draft and PNG picker regressions. The picker test checks stale and duplicate deliveries, undo and redo, and uses lopdf to read the exact RGB and soft mask samples from the exported PDF. The same registered binary passed both protected Open regressions, including paid incremental input.

The November 27 browser component refused the thesis nine seconds after Open. Its decoder applied the ordinary media limit of 8 MiB to the expanded snapshot. Current source routes both natural-file ingress paths through the dedicated natural-file output contract. The registered paged Open passed. The alternate media Open and rebuilt browser run are being checked separately.

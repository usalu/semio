# Editable Layout in a native PDF

The native Layout **Export PDF** command offers **Attach editable Layout JSON**. The option packages the whole Layout snapshot as `layout.layout.json`, including Tendering data carried through a Layout copy. The chosen PDF pages control the visible rendering. The editable file contains all pages. The PDF job uses the same typed JSON cursor as **Export JSON** and writes through retained output chunks before publishing the download.

The PDF uses its EmbeddedFiles name tree and an indirect length for the streamed JSON. The attachment limit is 2 MiB. A PDF with its attachment must fit Layout's 8 MiB import budget. Layouts with owned Drawing children use the existing Layout package path because a standalone JSON snapshot carries only the child references. The export option defaults off. The attachment, document and Drawing limits have English and German notices.

The page-export regression uses a shared fixture and the independent lopdf parser to open a one-page PDF, follow its attachment reference and compare the extracted document to the normal whole-document JSON export. It also checks that the default PDF exports page content without an attachment. The test target still needs to run. The downloaded PDF remains unverified in a mounted editor.

The registered Layout descriptor JSON and Pack were updated together and checked for canonical round-trip equivalence. The renderer's Open-with suite passed all 53 tests, including paged text admission and the existing binary path. The current Tender Pages checkout still contains the prior build. Both integrated release jobs remain pending.

Native Layout PDF import recognizes the exact attachment from this producer and restores the editable Layout if it passes normal snapshot checks. It reports the source and handles malformed or ambiguous attachments. Ordinary PDFs still use the existing page projection. Native **Export JSON** now produces the `.layout.json` suffix, which the Tender editor’s Layout transfer command accepts. [PDF import verification scope](layout-pdf-source.md)

The local Layout component and engine checks were terminated before the changed targets finished. Their focused PDF execution tests, a mounted editor check and an integrated Pages release remain pending. A workspace lock refresh added one pre-declared internal dependency and changed no package versions.

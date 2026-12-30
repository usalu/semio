# Tender supporting-file import

GAEB and ONLV use the existing media readers. A graphic follows a position when its published code identifies a unique imported item. A shared graphic receives one project-file entry per resolved item, with a portable suffix when another entry owns its name.

Layout uses the embedded graphic manifest and its verified item IDs. PDF takes only verified Supplement enclosures and resolves their exact encoded item positions against the recovered document. CRBX resolves stable IDs from verified position metadata. The archive's ordinary members keep their original bytes, with nested paths reduced to portable filenames. Case and Unicode-equivalent filename collisions receive distinct suffixes.

CRBX checks directory metadata before selective extraction. Position links require their companion data and linked files to pass integrity checks. Ordinary unlinked contents are read on demand. See the [inventory notes](attachment-inventory.md) for the name and size checks.

The neutral fixture covers shared XML graphics, exact position bindings, ordinary CRBX files and PDF Supplements. Tests compare payloads with fast-xml-parser, PDF.js and fflate and verify that a damaged link or a capacity breach fails.

## Import review

Open a bill and choose **Review files to save locally**. Preview the files and check individual entries or use **Select page**. Use **Clear all** to discard the entire selection across pages. The counter shows how many files will be saved. All choices start clear. The option to keep the original file in History is independent. Opening a new project or replacing the current bill commits its selected files and item IDs in the bill transaction. The selection stays local. In Export, choose the saved selection, review the target positions and include the desired files. Review each graphic for prices before issuing an invitation.

File validation runs only when requested, inside a cancellable worker. Closing the import, starting another import or cancelling validation discards the pending worker. Import controls stay unavailable until the check settles. Storage failure leaves the option to open the bill without retaining files. If a graphic is damaged, keep the original. The saved selection can contain up to 64 files, 16 MiB per file and 32 MiB combined. [Search and paging](file-library.md) support larger inventories within the source format limits. Unverifiable CRBX assignments disable this import option. A Tender PDF contributes its supplements, excluding the source and alternative bills.

## Evidence

- [XML attachment counts](xml-attachment-count.md) explain how the current XML reader reports candidate graphics. The browser test initially found no action to retain the supporting files with the imported bill.
- The [interactive regression](../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/import-selection.mjs) exercised a 375-pixel viewport, German controls and the asset preview. It checked cancellation, default choices, selection reset, a WCAG axe scan, opening a separate project, reloading and selectively exporting. Layout to X82, X82 to ONLV, ONLV to Layout, CRBX to PDF and PDF to Layout preserved the exact PNG and position 01.02 and omitted the unselected JPEG. A damaged GAEB graphic left bill import available. When IndexedDB was unavailable, the original was still browsable and the bill could be opened in memory.
- The [two-stage fixture](../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/graphic-matrix.json) exercised 49 priced and 49 invitation pairs. Each transfer compared the reopened bill, file count, original PNG and JPEG bytes, stable item IDs and displayed codes. The new fixture initially reused the filename of the existing untracked graphic-transfer.json. The two suites now have separate names. The original fixture was reconstructed using its two source files, two distinct placements, two request profiles and two optional pricing profiles. All eleven existing tests passed. Exact previous fixture text was unavailable.
- The [system browser test](verify-selection-scope.mjs) turned the local server offline after the service worker took control. Firefox 162 and the macOS WebKit view both opened all four editors and retained a single X83 graphic from the two candidates. The saved selection reopened as Glazing-detail.png on 01.0010. Chrome 157 also loaded all editor routes under the offline subpath.

These checks cover the tested placements. They do not prove interchange of external references, proprietary metadata, arbitrary drawing types or documents above the limits.

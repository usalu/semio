# Project files and saved selections

## Keep and reuse graphics

Open an existing position, expand **Position graphics**, choose one or more PNG, JPEG or GIF files and select **Save graphics locally**. The files are associated with that saved item, independently of any unsaved form edits. Reopen the position to browse its saved selections and preview a file. Saving a selection creates no bill revision. Deleting the position does not erase the earlier file selection.

For multiple positions or other supporting documents, choose **Project files and ZIP** under Export or Settings. The same selection controls appear in exports that accept supporting files. Add files directly, browse a retained source or [match graphic positions](graphic-matching.md). Choose **Save selection locally** to retain the selected files in this browser profile. Multiple selections can be saved at the same bill revision.

To reuse files, choose a saved selection and **Review files**. The review shows previous and current position labels when they differ. Linked images follow stable item IDs through reordering or renumbering. A new item with the same code and a different ID does not inherit the assignment. **Select available** skips missing positions and unsupported files. A missing position can be handled explicitly by selecting the file and assigning it again in the export panel. PDF and CRBX also accept unassigned attachments. Only files added to the current selection are included. Switching export formats clears that working selection. Opening **Project files and ZIP** directly from the export panel carries the current selection forward.

## Privacy and recovery

Saved selections are local to the project in this browser. Ordinary Tendering JSON and peer review carry the bill alone. Earlier selections remain available for explicit review after a restore or project update. **Delete selection** asks for confirmation, releases the saved payload and keeps the bill, its retained source documents and any files already copied to the current export. A second tab receives notice when saved selections change. It must review the new list before adding files.

For a portable copy, choose **Project files and ZIP**, add the files and optionally select a retained original. This download contains the full bill including prices. Review file contents and confirm before downloading. The ZIP does not carry the full event history, saved bids, private reviews or other selections. On import, preview the files and explicitly opt in to retaining them locally. Retaining the original is a separate choice. If storage is unavailable, keep the ZIP. A retained original or embedded document may contain commercially sensitive data beyond the visible bill.

## Verification

- The [storage checks](file-set-storage.md) cover IndexedDB upgrade, metadata-only listing, atomic imports, conflicting changes, project switches and deletion. The [archive checks](project-package.md) cover original-only, selection-only and combined packages, with independent ZIP, JSON Schema and content-integrity comparisons. The [initial audit](file-set-audit.md) records the risks reviewed before implementation.
- The item-binding fixture verifies reordered items, changed codes, missing targets and invalid assignments. Ajv independently validates the language-neutral selection schema.
- The [mobile browser test](test-files-mobile.mjs) saved a graphic and a text file, downloaded the project, retained its selection in a new project and used only the graphic in Layout. The four tested dialogs each measured 356 CSS pixels across in a 390 by 844 touch viewport in Chrome on macOS.
- The portable package and selection manager are browser features. The native Tendering JSON model remains bill-only. Browser storage can be removed by local site-data cleanup. Download a portable project for retention outside this profile.
- Chrome, Firefox, WebKit and the Chrome-to-Firefox suite finished successfully on the staged assets. The tests saved a position image and a document, downloaded a package, reloaded, previewed the graphic from the position editor, changed its position code from 01.02 to 01.07 and verified the new code on Layout export. They reopened the ZIP as a separate project, checked that local retention was initially off, verified the explicit selection, and tested a second tab adding a position image and deleting its saved selection during review. These were local browser tests on macOS.

# Save before starting a new drawing

Packed Pages run `20261228T101752880Z-28203-z6ljg4` confirmed that Escape from the focused replacement dialog preserved the layers and every pixel. Save and continue yielded no download. Pointer replay `20261228T102138340Z-36172-pae7a9` captured a trusted save click. The keyboard replay `20261228T102259027Z-39271-74mskn` captured the dialog closing and an unhandled `ReferenceError: DOCUMENT_ARCHIVE_MAXIMUM_BYTES is not defined`; the original drawing stayed visible. The frozen frontend was missing the archive-size import that is present in live source.

The next frontend brings that import into the frozen build. The replacement gate also handles both synchronous throws and rejected promises from its history and save ports. A history failure presents the replacement question. A save failure presents the question again with the failure message. Two neutral cases failed before the change (`20261228T102442731Z-42243-blnyyy`); all ten gate tests passed after it (`20261228T102459005Z-42806-tndev9`). The browser case requires the actual archive download, an empty new canvas, and reimport with exact pixel equality through Sharp.

The current staged Pages build still contains the original defect. The corrected frontend is being rebuilt and must pass the complete browser and publication gate.

The corrected minified candidate built in `20261228T102455896Z-42690-e1sy23`. Its packed gate `20261228T102635578Z-45959-j2gyc6` passed Escape preservation, the native archive download, replacement with an empty document, and reimport with exact pixel equality. That scenario completed in 18.613 s including browser close checks. Further release acceptance and staging were still running when recorded.

A source review found that the live shell no longer rendered its existing supersede gate, even though the frozen Pages shell did. The live shell mount was restored at the document-close prompt. The R12 proof already uses a production mount and its tested save behavior is unaffected by this source reconciliation.

The full R12 gate finished successfully, and the exact fixed build containing this browser result is staged in the Pages checkout. The independent 210-file comparison passed in `20261228T104727673Z-89251-epvrpv`.

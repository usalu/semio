# Original fallback warning after export

The export operation already emitted a localized loss report with its successful download. Layout sent that report only to Blueprint. Both Blueprint and Preview now receive the existing report through their exact registered window transient owners. Each paints the warning at a fixed viewport position and exposes the same message as its canvas accessibility description. The report remains visible after the download status closes. A later clean export clears it. Unrelated windows are outside the projection.

The English text begins “Original unavailable, exported from the preview” and the German text begins “Original nicht verfügbar, aus der Vorschau exportiert”. The browser renders the description behind `[data-ui-surface-shell][role="application"][aria-describedby]`. Follow that attribute to its description element. The rendered canvas continues to use its original accessible name and displays the actual placement identifier in the warning. This path does not create an assertive live region.

The shell’s single toast replaces a previous warning when the download completes. The signed actor’s existing effect-byte projection also omits mounted effect identity. Keeping the status on Layout’s mounted windows avoids changing the generic shell or widening the signed transport. The actual download effect, original-read refusal, source admission, names, formats, and permissions are unchanged. This work touched only live sources.

The shared fixture covers two Blueprint windows, the active Preview, an unrelated window, the bilingual Original fallback, and resetting after a clean export. The focused Rust probe compiles the production report routing and localization with a minimal window host and checks addressed state preservation (`20261227T121807169Z-12291-0ie2fs`). React and JSDOM checked 12 warning and clearing cases using the production surface wrapper and accessibility projection (`20261227T121730991Z-9953-1j24cg`). The probes deliberately use a small host fixture and do not claim a mounted guest pass. The nine changed Rust files parsed with the pinned compiler and `git diff --check` passed (`20261227T121823797Z-13268-p39k53`, `20261227T121823797Z-13269-ty08er`). The authored editor and editor-commands mounted tests await the next native integration build.

```sh
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-editor --features testkit export_reports_address_blueprints_and_previews_in_both_languages
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-editor-commands the_original_fallback_is_an_anchored_notice_in_both_canvas_modes
repo tools exec --light --language=en python3 -- "$TICKET/original-export-report-probe.py" "$LAYOUT_EDITOR" "$TICKET/🗑️generated/original-export-report"
repo tools exec --light --language=en bun -- "$TICKET/original-export-report-dom.ts" "$SEMIO_REACT_INTERPRETER" "$LAYOUT_EDITOR" "$TICKET/🗑️generated/original-export-report"
```

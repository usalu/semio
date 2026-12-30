# Supersede dialog focus

The Supersede question used a plain `Surface` with `aria-modal` but no focus confinement or background isolation. It now uses the shared `Dialog` and `DialogContent` modal primitives, registers an Escape keeper so the shared Dialog owns topmost dismissal, keeps the safe save action first, and prevents pointer-outside dismissal. The primitive restores the opener and isolates the background while open.

The mounted `🙋️question/🟦️.tsx` test uses language-neutral fixture rows and `@testing-library/user-event` for forward/reverse wrapping, pointer focus outside, background inert restoration and the existing Escape/opener behavior. A lower-priority registered Escape surface is not invoked. The scoped jsdom run `20261228T103043496Z-54456-h0thtg` passed 9/9. This does not substitute for a real browser check of inert and overlay hit testing. The queued duplicate scoped run was cancelled before it started; no frozen B/P files or gate logic were changed.

The production shell mount was missing in live source, although the frozen Pages source still mounted the dialog. The live shell now imports the dialog, takes the existing gate from core state, and renders it next to the document-close prompt. Bun parsed the actual shell and dialog in `20261228T103647064Z-66903-3ws4cv`. Mounted modal behavior was verified separately above. A new packed browser run is needed for the modal primitive and Escape changes.

The stacked-modal regression failed before the keeper change (`20261228T103800280Z-69315-5ndsq0`): one Escape removed both the top modal and Supersede. With the keeper, the complete mounted suite passed 10/10 (`20261228T103841833Z-70810-ob1eyy`); the neutral fixture checks two separate Escapes, and the lower-priority surface becomes responsive after Supersede unmounts. No browser was launched.

The compatible source-only modal overlay and its fixture were prepared in the frozen frontend after the R12 bundle was built. The existing frozen Dialog has the same topmost modal and keyboard trapping contract. All ten tests passed against the actual frozen dependency tree in `20261228T104253333Z-79860-eychhp`. The first invocation used the live working directory and found no frozen module. Running with the frozen working directory corrected it. The R12 proof and Pages checkout were untouched by that overlay.

The successor packed replacement case now also requires Shift+Tab to wrap from Save to Cancel and Tab to return to Save before the actual archive round trip. It will run against the new minified frontend after admission. The staged R12 uses the preceding dialog rendering.

The mounted dialog now describes the optional archive as a file copy in English and German. The earlier wording claimed the drawing became unreachable after reload, which the packed Recent Documents replay disproved. The actual dialog description assertion reproduced the obsolete wording in `20261228T110640478Z-39553-2svlf7`; all ten mounted cases passed after the text update in `20261228T110705283Z-40111-3yi9ls`. This wording update is in live source and was held out of the frozen candidate already queued for compilation.

Before compilation started, the localized wording was also mirrored into the frozen successor source. The staged Pages bytes still contain the prior wording.

Frozen successor verification `20261228T112306098Z-75851-4z49cb` passed 22 tests across the pending decode ownership/size/window suites and mounted localized replacement dialog. The first run omitted the new neutral ownership fixture from the private test tree and produced 18 passed tests plus one unresolved fixture import. Including the same checked-in JSON fixture corrected the test setup.

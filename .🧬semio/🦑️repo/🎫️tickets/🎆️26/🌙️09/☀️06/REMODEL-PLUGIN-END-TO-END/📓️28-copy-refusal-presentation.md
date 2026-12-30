# Copy refusal presentation

The picked archive import calls `copyAppDocumentArchive` on a newly created instance before publishing it. The original host session remains selected when this call is refused; the failed instance is destroyed and the imported archive is not published. The 8 MiB command admission rejects a tag 52 command at `createShardCommandIngressPages` with the exact page-limit error before any command page is sent. The archive payload bound is a separate, larger check.

The authored scope now identifies that exact admission error only when it came from the Copy call. Its English and German notices say the copy is too large, that the current document is unchanged, and to save it as a file for a backup. Cancellation and other errors keep their previous notices and cleanup. The input file is never rewritten. No native limit or ownership rule changed.

The browser lost-writer Open as a copy is a distinct path: `DocumentLibrary/🪝️shell/🟦️.tsx` stores a new entry and calls `loadAppDocumentArchive`, not tag 52. On load failure its fresh program is discarded, but its callback only logs the error; some failures show the generic stalled-document recovery cover. It cannot safely be redirected to the native import path without handling lost-writer checkpoint custody and the new copy identity. This remains open and is not covered by the new notice.

## Verification

A red/green scope regression generated a real over-limit tag 52 ingress error with the production page admission function and exercised the actual archive import scope. It checks refusal notice, failed instance destruction, no focus and unchanged source session. A neutral JSON fixture checks both localized strings; existing generic copy failure coverage remains. The focused run passed 5 tests. The broader natural-scope run passed 40 of 58 and failed 18 unrelated save/retirement cases because its worker stub lacks `addEventListener` for the newer folder archive-capture protocol; it also emitted one unhandled rejection. No browser run or native build was performed, and the large Copy release gate remains pending.

## Natural-scope capture fixture repair

The former natural-scope worker stub supplied only `postMessage`, and the tests waited for the retired observer-based save protocol. It now implements message listeners and exchanges the actual encoded folder capture prepare, submit, terminal and cancel messages. The test controls terminal acknowledgement, checks the exact submitted archive and request permit, and does not settle a cancellation while a submitted archive is held. Tests now check refusal of a blocked acknowledgement, an unrelated reply, and stale folder readback; exact matching readback permits delivery. Oversized archive cases assert prepare followed by cancel without a submission.

The same focused Vitest configuration now passes all 61 tests in both files. This is a controlled worker fixture, not a browser or native storage integration run; existing production custody tests remain separate. No production source changed in this repair.

## Browser copy notice review

The new Open as a copy route selects `copyKept` after custody is committed and `copyFailed` before that point. Both have English and German wording. The shell adapter forwards them to the normal transient notice with code `document.open-copy` and informational severity. The notice renders as a polite status at z-50, outside the canvas where the lost-writer cover uses z-40; it auto-dismisses after four seconds unless hovered or focused. A neutral fixture and actual `TransientNotice` DOM test passed all four locale/outcome combinations, including the named close control. This is component evidence, not a browser stacking measurement.

A separate keyboard integration problem remains: `FrozenDocumentV1` invokes `useEditorCoverV1`, whose window-capture handler prevents Enter and Space for targets outside the canvas cover. The lost-writer recovery controls, including Save as file and Open as a copy, sit in the navbar outside that cover, so the handler intercepts their keyboard activation. Any fix should exempt the actual recovery controls while continuing to block editor input. This review did not modify Library, Shell, or the cover hook.

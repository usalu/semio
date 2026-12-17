# Transformed Paint Browser Acceptance

The ticket-only workflow adds an opt-in `RASTER_CHECK_TRANSFORMED_PAINT=1` check after the existing wheel camera probe. It independently decodes the imported 32×32 PNG with Sharp, projects an unchanged interior source pixel using the observed post-wheel camera, paints via the normal editor pointer, compares the target, distant control and changed-pixel bounds, and checks exact undo and redo. Archive export is also exercised.

Headed run `20261213T045243681Z-36179-y493xl` against 6167 passed source decoding, the existing archive reopen and wheel camera law, but stopped before transformed painting because the initial test mistakenly indexed the 32-pixel source with the 512-pixel composite stride. That assertion was corrected and the probe now selects a source-colored interior pixel; a rerun is pending. This failure does not establish a product defect.

Headed run `20261213T045543431Z-38578-xuhp46` passed the same preliminary checks but found no untouched interior candidate after the workflow’s earlier strokes. The test now runs immediately after the independently verified fresh import and restores the original pixels afterward. This was a fixture precondition failure, not a product defect. A rerun remains pending.

Run `20261213T045955502Z-41851-jl5phq` passed the fresh Sharp import comparison but stopped before wheel input because the action pane obscured the selected editor point. The fixture now closes the command pane before the wheel; no transformed stroke was attempted.

Run `20261213T050053263Z-42592-otini4` again failed the pre-wheel editor hit precondition with the command pane closed, disproving the pane hypothesis. The earlier workflow activated Brush before wheel input; the isolated fixture now does the same. No stroke was attempted.

## Passing headed run

Run `20261213T050150882Z-43487-59tyrp` exited 0 on 6167. Brush activation enabled the editor hit. The wheel changed zoom from 1 to 1.1 at local (576, 496), with the world anchor preserved. The fresh imported source pixel at composite (246, 246), world (-9.5, -9.5), was projected to local (565.55, 485.55). The real pointer stroke changed that pixel; the opposite source corner remained exact, and changed bounds were x=240–263 and y=240–263. Sharp-decoded exported pixels matched exactly on undo and redo and after archive export/reopen. The fixture then restored the original source. No product files were changed.

This covers wheel zoom and subsequent painting. It does not establish painting after a separate pan gesture; the archived reopened result is verified but the transformed stroke is not repeated after pan.

## Pan follow-up

Run `20261213T050510448Z-45727-nsu0zc` was interrupted after a ticket-only instrumentation precondition failed before application boot. The Vite response contains transpiled JSX, so the pan-camera probe was updated to match the served form.

Headed run `20261213T050714502Z-47341-9pek0j` exited 0 on 6167. After wheel zoom 1→1.1, a real middle-button drag moved the pointer by (+18, -12) screen pixels. The instrumented live editor camera changed from (0, 0, 1.1) to (-16.363636363636363, 10.909090909090908, 1.1), agreeing with the pointer delta and zoom. The independent PNG remained exact after pan. The known source pixel at composite (246, 246), world (-9.5, -9.5), projected to viewport (583.55, 473.55) and changed under the real stroke; the opposite corner was unchanged and changed bounds were x=240–263 and y=240–263. Exact undo, redo, archive export and reopen all passed using Sharp-decoded pixels. The initial PNG SHA-256 was `09eccc0527e5d7cb16b31b54f0b593fd06908e9eecc65f249f4c6e0ab5bfe6ce`; the painted PNG SHA-256 was `35fe542a0c7996d4283995516ea3c5b99f76f7fb8500b9d283b84eb19d4f0eb2`. No product files were changed.

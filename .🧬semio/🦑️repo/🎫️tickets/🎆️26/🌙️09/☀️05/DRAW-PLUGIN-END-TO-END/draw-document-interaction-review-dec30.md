# Draw document interaction review

The Draw nudge commands use the shell held-command lane, which tracks all held keys and commits after the last release. The generic canvas layers nudge implementation is not published by the Draw canvas and is not evidence of a Draw defect. The text overlay uses Intl.Segmenter for word selection, including UTF-16 offsets.

The text overlay commits on an outside pointerdown while IME composition may be active. A resulting data loss depends on the real browser event ordering and final composition value; this review did not establish that ordering or reproduce a loss. Deferring the commit without that evidence risks leaving a session open. No product code was changed, and no browser or test run was performed.

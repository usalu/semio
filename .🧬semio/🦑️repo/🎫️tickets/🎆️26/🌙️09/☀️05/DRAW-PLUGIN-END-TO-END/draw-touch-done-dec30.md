# Draw touch Done command

Draw declares canvasCommitDraft for finishing a draft. The touch bar previously chose whichever action was currently bound to Enter; if the shortcut was remapped, Done could disappear or invoke a different action. Draw-shaped neutral and mounted tests reproduced the wrong action before the fix.

The bar now prefers the declared canvas draft completion action, falling back to the Enter binding for other apps. Dispatch retains the selected completion binding and its arguments even when Enter is remapped.

Validation: gesture-bar and Canvas2d gesture-bar mounted suites passed 20/20. The neutral fixtures cover a reassigned Enter and completion arguments; SQLite independently checks the selected action. These tests exercise the mounted control and dispatch selection; a live device/browser Draw gesture was not run.

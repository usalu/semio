# Draw touch Back command

Draw declares canvasDraftBackspace as its Backspace action for removing the last draft anchor. The touch gesture bar previously looked only for gestureBack, so it omitted Back while a Draw draft was running. The Draw-shaped neutral fixture and mounted toolbar test both failed before the fix.

The bar now selects a declared gesture-back action, including the canvas draft action, and otherwise resolves an admitted Backspace binding. Shell dispatch retains the specific chosen binding and its arguments. The canvas draft action remains available to touch when the keyboard shortcut is remapped.

Validation: the gesture-bar and Canvas2d gesture-bar mounted suites passed 17/17. The neutral fixtures cover the Draw actions, remapping, and multiple bindings to one action; SQLite independently checks the selected binding arguments. This verifies mounted control and dispatch selection; a device/browser Draw gesture was not run.

# Mobile Search clearance

Mobile windows with a Search pane now reserve a chip-height row above their content. The content has a positioned wrapper so absolutely positioned drawing surfaces honor the reserved row. Desktop windows and windows without Search retain their previous layout. Search remains an operable pane.

The language-neutral fixture covers landscape, portrait, desktop and a mobile window without Search. UI component suite `20261229T115623266Z-47679-72qz9w` passed all 48 tests. This is a jsdom component test; a fresh actual mobile browser release still needs visual and touch verification.

Journey 18 in `site-journey.mjs` checks the real touch UI in both 812×375 landscape and 390×844 portrait: Search and drawing bounds must not overlap, the drawing center must remain hittable, and tapping Search opens and closes its pane. The script passed Node syntax checking (`20261229T115910410Z-62648-0svyxt`); it has not yet been run in a browser. Against a separately served candidate, run `repo tools exec --light bun -- <ticket>/site-journey.mjs http://127.0.0.1:<port>/ <absolute-candidate-folder> 18`.

The first candidate failed the real Chromium journey in both orientations (`20261229T125118881Z-25006-jka65w`). Its 44px content reserve was displaced by the dock's negative 52.781px `--window-frame-top-clearance` margin. The live fix now includes that existing clearance in the reserved row; the Window component suite again passed 48/48 (`20261229T125211345Z-26962-icmwxi`). The corrected source still requires a new candidate and real Chromium rerun; the previous candidate's failure is not a pass.

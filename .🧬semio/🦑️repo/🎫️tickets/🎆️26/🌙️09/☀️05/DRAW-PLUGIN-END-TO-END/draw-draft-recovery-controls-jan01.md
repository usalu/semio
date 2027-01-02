# Draw retained draft recovery

A retained draft now always offers Discard and is reachable in the normal keyboard sequence. Escape from the recovery controls dismisses the draft and returns focus to the canvas or active editor. Focusing a retained draft to edit it does not authorize a newly published text editor to adopt it. Explicit Retry still authorizes a fresh handoff.

Chromium reproduced the absent Discard control in `20270101T105009942Z-86077-k1v9cw`. All 10 cases passed on the updated browser harness in three runs, including `20270101T105518919Z-22551-lin57q` and `20270101T105526317Z-22549-q6yyso`. A prior run timed out during the existing byte-limit composition case. The harness now waits for either an observable handoff result or the Continue control, with the input trace captured if neither appears.

WebKit independently passed five non-CDP scenarios in `20270101T105413469Z-15303-0vsquh`. It tabbed into the retained draft, typed into it, and checked Escape from the Retry button using explicit focus because the tested WebKit keyboard preference skips buttons on Tab. Chromium exercised Tab from the draft into Retry. Both engines independently verified pointer Discard and that a late editor does not acquire an edited draft. Five existing production-import JSDOM composition cases passed.

[Ordered release cutover](ordered-frontend-jan01.md) is live. The build remains in native capacity admission and the previous Pages preview is still present. [Mixed SVG span whitespace](svg-unpositioned-span-space.md) now passes 126 importer tests with four independent Chromium pixel comparisons. The native SVG test remains unrun. [Cross-root Boolean duplication](duplicate-boolean-jan01.md) still needs its canonical event and native host implementation.

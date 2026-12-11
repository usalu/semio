# React Table Mobile Cell Review

The shared Table's mobile branch is qualitatively different from its desktop cell path. It runs only when both `isMobile` and `renderMobileRow` are supplied and calls that renderer with the row, index, current selected state, click callback and double-click callback. It never calls column accessors, so `immutableAccessor` has no mobile cell to wrap. TableHost currently supplies neither mobile prop; the shared table's default remains its desktop/table branch regardless of viewport width unless another owner explicitly selects the mobile branch.

A focused Testing Library/jsdom test at a 375-pixel reported viewport explicitly selects the actual mobile branch. It checks click dispatch, current selected state and callback after rerender, mutable custom-row text, and that the opted-in column accessor is never called. Together with the existing generic mutable-accessor and desktop tests, all six tests passed. The test is DOM evidence, not physical touch, browser layout, scroll or assistive-technology validation.

No mobile production change was made. Memoizing `renderMobileRow` under the desktop accessor contract would be unsound: the mobile renderer has different inputs and may read mutable external state. A separate explicitly invalidated mobile-row contract would be needed if its consumers require reuse.

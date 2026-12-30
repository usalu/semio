# Guide control retirement

A changed `documentJson` already retires an active drag after publication: a mounted fixture reversing guide order confirmed that a late release dispatches nothing. The paint surface is also keyed by window, surface, controller and view mode. That key is not itself a document identity, so identical-content document replacement is not established by this witness.

A separate concrete tool-switch defect remained: starting a guide drag, switching away from layer selection and back, then releasing on the replacement guide control dispatched `moveGuide` for the old gesture. The mounted red run `20261228T161824590Z-75317-q5mmly` observed that call. `📏️view-aids/🟦️.tsx` now retires a held existing-guide drag when guide grabbing or guide visibility disappears, and retires a held new-guide drag if its ruler or guides disappear. A ruler drag survives a change in guide grabbing while the ruler itself remains available.

The existing language-neutral guide fixture and React Testing Library mounted tests cover document reordering, tool and visibility replacement, ruler retirement, and the still-valid ruler path. All 10 guide cases pass (`20261228T161936115Z-76920-c3nbjd`); these are JSDOM results, not a browser. Only live source and tests changed; frozen B remains untouched.

The isolated successor mounted rerun passed all 10 cases (`20261228T162153221Z-80011-t84ohz`).

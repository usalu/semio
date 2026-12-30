# Keyboard selection merge

The canvas already maps Alt, Control or Meta to subtract and Shift plus those modifiers to intersect for selection gestures, but its keyboard handler rejected modified Enter before reaching that mapping. A mounted red run `20261228T165406183Z-33888-nqwqvo` reproduced 12 failed rectangle and ellipse cases. Modifier activation is now accepted for selection tools, and the localized canvas instructions describe the Alt and Shift combinations.

A held pointer retains its gesture instead of submitting a concurrent keyboard selection. Red run `20261228T165517050Z-36189-r5rg4q` reproduced the conflicting command with the activation fix alone. The focused JSDOM run `20261228T165641837Z-38803-aksuiv` passed 22 cases, including rectangle, ellipse and lasso modifier combinations, owner protection, shell shortcut propagation and existing selection receipt tests (128 other cases skipped). The neutral fixture and gl-matrix oracle validate the selected bounds. An initial broader run used a missing JSDOM environment and matched a cache copy; its configuration was corrected before the passing run.

Production: `✍️editing/🟦️.tsx`; tests: `✍️editing/🧪️tests/⌨️selection-merge/{🔣️.json,🟦️.tsx}`; config: `selection-merge.vitest.config.ts`. Frozen B and Pages were untouched.


## Frozen B mirror

The B keyboard handler matched the original live neighborhood, so the exact modifier activation/held-pointer guard and English/German instructions were spliced without replacing surrounding source. The existing eyedropper `pick` body still matches live, and B pointer event handlers were untouched. The neutral fixture was mirrored; B focused run `20261228T170838054Z-58337-496w8l` passed 22 tests, with 128 skipped. Config: `selection-merge-b.vitest.config.ts`. No browser or bundle build was run.

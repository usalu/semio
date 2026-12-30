# Clipboard cut lock regression

Cut previously retained locked entities only when at least one selected entity was unlocked. An entirely locked selection therefore reached erase unchanged. The clipboard now always removes locked entities from the cut set and returns the existing locked-layer fault if the set is empty. A mixed selection still cuts its unlocked members.

The regression test covers locked-only refusal and verifies that a mixed cut retains the locked object while deleting the unlocked object. This is a correction to existing behavior, not a new feature. The focused repository Rust test was started; its result must be checked before claiming verification.

Verification: `repo test-rust` was started for the regression. Its prerequisites completed and Cargo is waiting for a capacity reservation; no test result is available yet.

## Layout paste coordinates

The view caches scenes by layout handle, but clipboard placement encoded the layout block-record handle. Scene instances for those keys can retain different origins after reanchoring, so dropped content can be offset. Placement and copy bounds now use the same normalized model/layout space key as the canvas; the paste resolves the layout to its block through the edit API. Tests cover the space key and positioned layout paste. The existing placement API carries the handle in a floating-point coordinate, so exact handles above 2^53 still require a typed framework placement field.

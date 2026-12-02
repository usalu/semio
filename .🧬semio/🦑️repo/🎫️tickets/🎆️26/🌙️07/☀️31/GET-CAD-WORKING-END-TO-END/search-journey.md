# Building Search journey

The a75ed7b6c6a2 editing run timed out looking for a `window` containing the Building `tabpanel`. The dock renders the tabpanel around its window, so that locator cannot match. The failure screenshot `🗑️generated/journey/journey-editing-en-5.png` shows the Building Search expanded and the Suggestions control visible. This proves a journey selector defect, not a Search registration failure or the separate gumball pointer interception. English Catalogue Wall added an object in the same run.

The journey now scopes the Search chip and input to the window inside the localized Building tabpanel, opens Suggestions, verifies that the exact Place Wall action has the translated label, and retains the existing checks for active session and object-count increase after two canvas clicks. The Search step was coordinated with the gumball helper owner.

A Bun bundle syntax check passed. A browser rerun was not started while the shared browser suite was active, so successful suggestion selection and commit remain unverified in either locale.

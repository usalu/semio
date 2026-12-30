# Language selection focus

For the landing route, choosing the first language changes the route focus key from null to the overview route, and useRouteFocus focuses the new h1. Existing React site test “moves focus into #/ after the user chooses the first language” verifies the destination. The heading explicitly has outline-none and no alternate focus styling. Installed build 3cc17e5e00d20a16 contains that class, and its CSS sets outline-style: none. Therefore keyboard focus is deliberately moved from the visible language radio to a heading without a visible focus marker; the next Tab can continue to the language selector, so this is not a keyboard trap. The same issue is independent of viewport width, including 320px. Actual focus rendering has not been measured in a browser in this audit.

The managed browser harness checks unavailable-status text bounds at 320px but does not check focus indication after the fresh language chooser. A narrow candidate repair is a visible focus style on the programmatically focused heading, followed by a fresh-language keyboard selection and computed/visible focus indicator check at 320px. No product edits, browser launches or builds were performed.

## Source fix and pending browser proof

The same heading remains the route-focus target and now has an explicit focus outline, two pixels in the theme primary color. The language-neutral fixture and React Testing Library check its style contract along with the actual focused element. Full site test failed on the missing style before the fix (20261228T132758327Z-38589-jy5u1v) and passed 39/39 afterward (20261228T132829163Z-39404-qfzazk).

For the next built package, run the managed run-preview-browser.ts using its staged root, /poc/, shared root and --self-contained --fresh-english --focus-indicator. This distinct proof uses keyboard Space to select English at 320px, requires heading focus and a computed solid outline at least 2px wide within the viewport, then exercises English controls and reset. No build or browser proof of this source change has run yet.

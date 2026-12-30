# Browser alignment witness

The React Demo journey uses the selected, unrotated rectangle carried forward from the transform-and-undo step. It opens Align Selection in the command palette and verifies Left and Page Margins through the visible comboboxes and their selected listbox options. It submits the command with Enter, observes the frame X at the authored Demo left margin of 0, and checks that one undo restores the starting X.

The route uses the existing command key, argument and execute IDs and the same `aria-controls`, `data-value`, and `aria-selected` convention as the existing frame-kind selector. Demo’s zero margins make the visible target verification necessary. The independent geometry fixture covers asymmetric margins.

Node syntax and the scoped diff check passed. The browser journey is pending execution with the release host.

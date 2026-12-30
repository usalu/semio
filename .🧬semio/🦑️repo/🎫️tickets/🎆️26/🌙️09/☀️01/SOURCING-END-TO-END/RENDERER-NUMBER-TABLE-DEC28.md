# Renderer number and table checks

The number input rejected an empty blur-committed draft before dispatch. Empty blur-committed numeric fields now dispatch the empty text; continuous numeric controls retain their existing empty-draft refusal, and explicit numeric-text transport retains its existing behavior. The shared clearable-number fixture covers valid, empty and out-of-range values.

The selected-cell test changes the row coordinate from the fixture's row 12 to row 902 in the same window and table. That is a different valid cell, so expecting the previous row's scroll position was incorrect. The test now verifies the precise revealed row-902 scroll offset, unchanged horizontal offset, focus and lack of an additional selection intent.

The focused two failures reproduced before the change. The full repo-managed light Vitest configuration passed all 338 tests across three files after the correction.

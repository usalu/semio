# CAD Actions keyboard and Search qualification

The production `action-inventory` gate already checked that the packed Shape window listed required catalogue actions, assigned distinct row IDs and explained disabled entries. It now also checks the actual Shape window's two input surfaces in that same browser session.

The gate opens ordinary Search and queries for Set Locale as a positive control. It then searches for Line and checks the controlled suggestions popup excludes the exact catalogue label. In Actions, it filters for Line, follows the tree's keyboard focus with ArrowDown and requires Enter to expose the authored Line start prompt. The normal Search pane must relinquish the surface while Line is active and return after Escape. The test compares document objects across cancellation to verify the interaction did not commit.

The JSON fixture covers the positive command, catalogue leakage, ordinary text that merely contains the word Line and results that append an ellipsis. The focused DOM check runs against jsdom and verifies visible option extraction independently with Testing Library. Node syntax verification passed for the inventory runner and qualifier. Exact packed-site Chromium execution remains pending.

Production qualification opts into this witness explicitly. The direct list and action-effect diagnostics keep their original invocation and inventory output.

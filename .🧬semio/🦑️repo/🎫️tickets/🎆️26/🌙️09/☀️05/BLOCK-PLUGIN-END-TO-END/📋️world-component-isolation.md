# World component test isolation

The full registered World component suite initially had three idle Escape failures and an unselected Focus menu assertion failure. The earlier pending-selection context-menu test left its mounted view and Object Menu portal open. The active popup correctly owned Escape, and the stale menu contaminated the later global query. The HTTP refusal test was not involved: the failures reproduced with that test excluded.

The pending-selection test now unmounts its view in a finally block. No product interaction behavior changed. The isolated affected cases passed in run `20261229T153324401Z-46877-mdjwkc` (11 tests). The full World component suite passed in run `20261229T153532694Z-44903-a88oc3` (84 tests), including the HTTP refusal regression.

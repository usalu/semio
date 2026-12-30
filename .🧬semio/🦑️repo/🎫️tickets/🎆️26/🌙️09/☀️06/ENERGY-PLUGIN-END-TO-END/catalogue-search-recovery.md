# Catalogue search recovery

The renderer search conversion now accepts the explicit `catalogue` scope. In an idle catalogue it retains command rows while suppressing engagement input callbacks and tool rows; during an active interaction it retains the ordered engagement callbacks and marks the input as `interaction`. Calls without that scope keep their prior behavior. The language-neutral fixture covers both states and the existing component test checks submit dispatch through the gesture lane.

`SearchSpec.surface` already supports `interaction`. No explicit catalogue classification was established on the live window kind or aggregate route, so the production window caller does not yet pass this scope. Connecting it requires an authored typed scope, not inference from labels or identifiers.

The focused `repo test-file` request and its dry-run did not return after more than two minutes and were cancelled; blocker `g1-m15-653` records the test infrastructure issue. No passing test is claimed.

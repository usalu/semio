# Fleet Checkout Forwarding

The fleet operation and checkout test callers now pass their resolved checkout separately from the memo directory to the offload session. Environment workspace settings retain precedence; endpoint resolution still does not consult the current directory.

A focused regression first failed with no fleet checkout known, then passed with fleet facts in the checkout and a distinct memo directory. It exercises both callers and explicit environment precedence. Existing endpoint and checkout target platform suites passed (5 tests). No remote scheduler was contacted.

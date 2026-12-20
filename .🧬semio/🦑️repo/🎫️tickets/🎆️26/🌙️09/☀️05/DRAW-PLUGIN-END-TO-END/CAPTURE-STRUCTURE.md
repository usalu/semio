# Authorizer Capture Structure

Fresh captures retain their current directory identities and filesystem observations, including held captures. Full and partial memo replays retain the directory identities and observations they verified. If directory identities cannot be collected, structure remains unavailable and promotion fails closed.

The focused capture-structure test covers warm memo replay, held capture after a directory change, subsequent drift, and refusal of a missing unproven source; its SQLite JSON query independently checks the observation. The repository test-file runner and local typecheck did not return after extended waits and were cancelled; no passing result is established.

The memo owner now provides directory coordinates rather than a directory collection function. Capture collects the corresponding identities through its ancestry ledger and verifies the ledger before retaining the structure; memo writing uses those same identities. The focused capture-structure fixture passed (2 tests, 15 assertions), and the live repo tool loaded.

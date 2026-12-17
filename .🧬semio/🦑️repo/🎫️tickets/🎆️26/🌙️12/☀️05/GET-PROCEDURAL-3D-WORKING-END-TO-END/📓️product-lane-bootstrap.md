# Product Lane Bootstrap Dispatch

The graph-independent selector now admits the authored `repo-cache-reset:cache-retire-product-lane` target and invokes the existing guarded lane owner with the issued caller control. The same owner validates the checkout, the environment lane identifier, empty arguments, and the existing holder and retention rules. This operation is explicitly excluded from the image disk recovery exemption. No retirement was invoked.

The language-neutral route and identifier vectors are checked against AJV and SQLite. Pre-change snapshot `37106a13e2f3` failed the first positive selector case in repo test-file run `20261216T011746356Z-3058-bqxgpv`; its captured schema and selector lack the target. Post-change snapshot `83432710486e` passed both tests with 41 assertions in run `20261216T012021919Z-9262-k3bqks`, and the runner confirmed all files it used were unchanged.

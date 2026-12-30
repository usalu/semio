# NodeGraph hover fixture contract

The async pointer fixture provided target prefixes but did not declare the optional node, edge and handle granularities. The interaction-domain contract permits each granularity to be absent, and the graph publication owner intentionally omits that target in this case. The fixture now declares the three granularities required by its expected node, edge and handle targets, including the scoped namespace. A separate regression asserts that an undeclared granularity emits no target. Native pick, write, read and stale-owner sequencing were not changed.

The requested narrow repo tools exec --light Vitest/jsdom run passed 10 tests in one file (receipt 20261228T041543183Z-41825-mgucqe). This exercises the mocked asynchronous native session, not a native renderer or full suite.

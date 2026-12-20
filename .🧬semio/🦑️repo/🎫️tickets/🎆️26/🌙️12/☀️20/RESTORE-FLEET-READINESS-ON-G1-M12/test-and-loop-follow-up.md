# Test and Readiness Follow-up

The pre-change trampoline test run finished with 24 passing and three failing tests, including the new busy-retry regression. A second run against the modified tree is active; during its promotion it reported the checkout-snapshot volume policy as a torn spot and held the disk-watermark importer at proven bytes. It also reported the missing `roleClosureV1` export in resilience. A separate local file-existence read was still waiting for machine capacity at the last observation.

The current worker view reported `loop-failed`: the readiness role exited because disk-watermark could not import the checkout-snapshot volume policy and the supervisor intended to retry in 15 seconds. The path is in the Git index, but that is not proof of the current file's contents or of the store's intended version. Blocker `g1-m12-1038` records the failure. No file was restored over the live or remote tree.

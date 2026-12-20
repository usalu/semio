# Cargo Boot Lock Scope

The standalone Process playground reached boot-component preparation and failed while refreshing the separate stdio document test-oracle workspace, which has no lock and depends on `lopdf`. Its known path dependents are note and stdio document test oracles. The pre-admission traversal selected extra workspace owners and refreshed their independent locks; Cargo resolves path dependencies using the invocation workspace lock instead.

Normal pre-admission refresh now refreshes only the invocation workspace. Membership healing likewise refreshes only that workspace during this invocation; explicit dependency-edit refresh continues to refresh all affected owners. Existing fixture cases cover a named invocation without an explicit manifest and a selected nested package with a path dependency. A Cargo metadata oracle confirms that the invocation creates its own lock without creating a lock in the dependency workspace. The membership schema validates the findings array, so tests now validate the findings within the separate report envelope.

Before the fix, the narrowed lock fixture failed with extra standalone owners. Afterward, the lock-refresh and membership suites pass together: 20 tests and 135 assertions. No registry fetching, crate pin changes, or oracle fixture removal were needed. The standalone end-to-end rerun remains with the coordinating session.
